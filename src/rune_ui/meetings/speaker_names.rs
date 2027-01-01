//! Labs › Name speakers in a meeting's detail: the ⋯ menu's Name speakers…,
//! the editor that takes the detail's place, and what a save left undone.
//! The editor's layout follows Joseph Lozano's branch for #4426.

use std::sync::{Arc, mpsc};

use super::*;
use crate::meeting::speaker_names::{Export, NotSaved, Snapshot};
use crate::meeting::{NameProblem, SpeakerName};
use crate::rune_ui::controls::button_enabled;

/// Long enough to recognize someone, short enough to keep every speaker in
/// view.
const SAMPLE_CHARS: usize = 160;

#[derive(Default)]
pub(in crate::rune_ui) struct Names {
    pub(super) editor: Option<Editor>,
    /// The meeting whose export the last save left alone.
    left_alone: Option<String>,
}

/// Names being typed for meeting `id`. Nothing is written until Save.
pub(in crate::rune_ui) struct Editor {
    id: String,
    snapshot: Arc<Snapshot>,
    fields: Vec<TextEdit>,
    saving: Option<mpsc::Receiver<Result<Export, NotSaved>>>,
    error: Option<&'static str>,
}

/// What a field holds: a name, or nothing for the earlier label.
fn typed(field: &TextEdit) -> Result<Option<SpeakerName>, NameProblem> {
    if field.text.trim().is_empty() {
        return Ok(None);
    }
    SpeakerName::check(&field.text).map(Some)
}

impl Editor {
    /// Every field's name, in the snapshot's order, once all are usable and
    /// at least one is new.
    fn to_save(&self) -> Option<Vec<Option<SpeakerName>>> {
        let names = self.fields.iter().map(typed).collect::<Result<Vec<_>, _>>();
        names.ok().filter(|names| {
            let before = self.snapshot.speakers.iter().map(|speaker| &speaker.typed);
            self.saving.is_none() && names.iter().ne(before)
        })
    }
}

/// Whether `meeting`'s menu has Name speakers….
pub(super) fn offered(ui: &Ui, meeting: &Meeting) -> bool {
    crate::labs::Feature::NameSpeakers.on(&ui.settings)
        && meeting.names.is_some()
        && !meeting.notes_running
        && !matches!(
            meeting.again,
            Some(crate::meeting::retranscribe::Progress::Running { .. })
        )
}

pub(super) fn open(ui: &mut Ui, tx: &mut Tx, id: &str) {
    ui.open = None;
    if start(ui, id) {
        tx.focus("names-field-0", false);
    }
}

fn start(ui: &mut Ui, id: &str) -> bool {
    let snapshot = ui.meetings.meeting(id).and_then(|m| m.names.clone());
    let Some(snapshot) = snapshot else {
        return false;
    };
    ui.meetings.renaming = None;
    ui.meetings.tagging = None;
    ui.meetings.again = None;
    ui.meetings.selection.stop();
    ui.meetings.names = Names {
        editor: Some(Editor {
            id: id.to_owned(),
            fields: snapshot
                .speakers
                .iter()
                .map(|speaker| {
                    TextEdit::new(speaker.typed.as_ref().map_or("", SpeakerName::as_str))
                })
                .collect(),
            snapshot,
            saving: None,
            error: None,
        }),
        left_alone: None,
    };
    true
}

/// Closes the editor without saving. A save under way finishes first. False
/// when no editor is open.
pub(super) fn close(ui: &mut Ui) -> bool {
    let Some(editor) = &ui.meetings.names.editor else {
        return false;
    };
    if editor.saving.is_none() {
        ui.meetings.names.editor = None;
    }
    true
}

fn save(ui: &mut Ui) {
    let fixture = ui.host.is_fixture();
    let wake = ui.modes.waker.clone();
    let Some(editor) = &mut ui.meetings.names.editor else {
        return;
    };
    let Some(names) = editor.to_save() else {
        return;
    };
    if fixture {
        ui.meetings.names.editor = None;
        return;
    }
    let (sender, receiver) = mpsc::sync_channel(1);
    let (snapshot, id) = (Arc::clone(&editor.snapshot), editor.id.clone());
    let started = std::thread::Builder::new()
        .name("meeting-speaker-names".into())
        .spawn(move || {
            let saved = snapshot.save(&id, &names);
            let renamed = saved.is_ok();
            let _ = sender.send(saved);
            if let Some(wake) = wake {
                wake();
            }
            if renamed {
                crate::meeting::speaker_names::refresh_summary(&id);
            }
        });
    editor.error = None;
    match started {
        Ok(_) => editor.saving = Some(receiver),
        Err(_) => editor.error = Some(tr("Meeting could not be updated.")),
    }
}

/// Takes a finished save's answer. True when it changed what the pane shows.
pub(super) fn poll(ui: &mut Ui) -> bool {
    let names = &mut ui.meetings.names;
    let Some(editor) = &mut names.editor else {
        return false;
    };
    let Some(saving) = &editor.saving else {
        return false;
    };
    let answer = match saving.try_recv() {
        Ok(answer) => answer,
        Err(mpsc::TryRecvError::Empty) => return false,
        Err(mpsc::TryRecvError::Disconnected) => Err(NotSaved::Busy),
    };
    finish(names, answer);
    true
}

fn finish(names: &mut Names, answer: Result<Export, NotSaved>) {
    match answer {
        Ok(export) => {
            let editor = names.editor.take();
            // A failed export says so itself, under "Markdown not saved."
            names.left_alone = editor
                .filter(|_| export == Export::LeftAlone)
                .map(|editor| editor.id);
        }
        Err(refused) => {
            if let Some(editor) = &mut names.editor {
                editor.saving = None;
                editor.error = Some(match refused {
                    NotSaved::Busy => tr("Hex is still working on this meeting. Try again soon."),
                    NotSaved::Changed => {
                        tr("The transcript or its names changed. Cancel and open this again.")
                    }
                    NotSaved::Failed(error) => {
                        tracing::warn!(%error, "could not save speaker names");
                        tr("Meeting could not be updated.")
                    }
                });
            }
        }
    }
}

/// What the last save left undone, above the transcript it renamed.
pub(super) fn notice(ui: &Ui, p: Paint, meeting: &Meeting) -> Option<El> {
    (ui.meetings.names.left_alone.as_ref() == Some(&meeting.id)).then(|| {
        error_panel(
            p,
            "names-export-left-alone",
            tr("Names saved"),
            tr("The exported Markdown was edited or removed, so Hex left it alone."),
            Tone::Warning,
        )
    })
}

/// Under a summary older than the names: that it is, and a way to write it
/// again.
pub(super) fn outdated_summary(ui: &Ui, p: Paint, meeting: &Meeting) -> Option<El> {
    if !meeting.names_changed || meeting.notes_running {
        return None;
    }
    let id = meeting.id.clone();
    let again = notes_available(ui).then(|| {
        button(
            p,
            "summary-again",
            tr("Regenerate summary"),
            ButtonKind::Secondary,
            move |ui: &mut Ui, _| {
                ask(ui, MeetingRequest::Summarize(id.clone()));
            },
        )
    });
    Some(
        row()
            .key("summary-outdated")
            .gap(8.0)
            .center_y()
            .child(
                text(tr("Written before the names changed."))
                    .key("label")
                    .font(DESCRIPTION)
                    .color(p.muted())
                    .wrap(),
            )
            .children(again),
    )
}

/// The editor, in place of the detail while it is open for `meeting`.
pub(super) fn panel(ui: &Ui, p: Paint, meeting: &Meeting) -> Option<El> {
    let editor = ui.meetings.names.editor.as_ref()?;
    if editor.id != meeting.id {
        return None;
    }
    let mut rows = col().key("names-rows").gap(16.0);
    for (index, (speaker, field)) in editor
        .snapshot
        .speakers
        .iter()
        .zip(&editor.fields)
        .enumerate()
    {
        let label = label_text(speaker.label()).into_owned();
        let input = TextInput::new(field)
            .label(&label)
            .width(Some(220.0))
            .height(24.0)
            .disabled(editor.saving.is_some())
            .on_edit_opt(move |ui: &mut Ui| {
                ui.meetings.names.editor.as_mut()?.fields.get_mut(index)
            })
            .on_submit(|ui: &mut Ui, _| save(ui))
            .build(p.k)
            .shrink()
            .min_w(0.0)
            .key(format!("names-field-{index}"));
        let mut group = col()
            .key(format!("names-row-{index}"))
            .gap(4.0)
            .child(
                row()
                    .key("name")
                    .gap(8.0)
                    .center_y()
                    .child(
                        text(label)
                            .key("label")
                            .font(p.k.ty.body_medium)
                            .color(p.text())
                            .w(METRICS.fact_label_w)
                            .wrap(),
                    )
                    .child(input),
            )
            .child(
                text(format!(
                    "{} · {}",
                    crate::meeting::format_duration(speaker.sample.start_ms),
                    shortened(&speaker.sample.text)
                ))
                .key("sample")
                .font(DESCRIPTION)
                .color(p.muted())
                .wrap(),
            );
        if let Err(problem) = typed(field) {
            group = group.child(
                text(match problem {
                    NameProblem::Reserved => tr("Hex uses this label itself. Type another name."),
                    NameProblem::Nothing => tr("Nothing in this name would show. Type another."),
                })
                .key(format!("names-problem-{index}"))
                .font(DESCRIPTION)
                .color(p.danger())
                .wrap(),
            );
        }
        rows = rows.child(group);
    }
    let body = col()
        .key("names-body")
        .gap(16.0)
        .pt(4.0)
        .pb(16.0)
        .child(ld::card_heading(p, shown_title(meeting)))
        .children(editor.error.map(|error| {
            text(error)
                .key("names-error")
                .font(DESCRIPTION)
                .color(p.danger())
                .wrap()
        }))
        .child(
            text(tr(
                "Clear a name to bring back the label beside it. Two speakers with the same name become one.",
            ))
            .key("names-hint")
            .font(DESCRIPTION)
            .color(p.muted())
            .wrap(),
        )
        .child(rows);
    let actions = vec![
        button_enabled(
            p,
            "names-cancel",
            tr("Cancel"),
            ButtonKind::Secondary,
            editor.saving.is_none(),
            |ui: &mut Ui, _| {
                close(ui);
            },
        ),
        button_enabled(
            p,
            "names-save",
            tr("Save"),
            ButtonKind::Primary,
            editor.to_save().is_some(),
            |ui: &mut Ui, _| save(ui),
        )
        .ml(6.0),
    ];
    Some(
        col()
            .key("meeting-detail")
            .grow(1.0)
            .shrink()
            .child(ld::utility_bar(
                vec![body_heading(p, "names-heading", tr("Speaker names"))],
                actions,
            ))
            .child(ld::card_scroll(p, "names-scroll", body)),
    )
}

fn shortened(sample: &str) -> String {
    match sample.char_indices().nth(SAMPLE_CHARS) {
        Some((end, _)) => format!("{}…", sample[..end].trim_end()),
        None => sample.to_owned(),
    }
}

/// The editor on the meeting with notes, whose call had two voices and a
/// name from the call app: one named, one not, and one name Hex can't use.
pub(in crate::rune_ui) fn scene(ui: &mut Ui) {
    *ui = crate::rune_ui::scenes::mac_fixture();
    ui.pane = crate::rune_ui::Pane::Meetings;
    ui.settings.labs.name_speakers = true;
    ui.meetings.name_fixture_speakers();
    start(ui, "preview-notes");
    if let Some(editor) = &mut ui.meetings.names.editor {
        editor.fields[0] = TextEdit::new("Dax");
        editor.fields[2] = TextEdit::new("You");
    }
}

#[cfg(test)]
mod tests;
