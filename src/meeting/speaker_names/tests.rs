use std::fs;
use std::path::PathBuf;

use super::*;
use crate::meeting::query::Library;
use crate::meeting::speakers::SpeakerId;
use crate::meeting::{
    self, ActiveMeeting, NameSource, VoiceCluster, file_sha256, markdown, notes, read_manifest,
};

fn name(shown: &str) -> Option<SpeakerName> {
    SpeakerName::parse(shown)
}

/// A finished call in its own folder: voice 1, voice 2 and a call-app name.
pub(crate) struct Call {
    /// The application folder, holding `meetings/`.
    pub(crate) root: PathBuf,
    /// The meetings folder.
    pub(crate) base: PathBuf,
    directory: PathBuf,
    export: PathBuf,
}

impl Drop for Call {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.root);
    }
}

fn online(manifest: &mut MeetingManifest) -> Vec<TranscriptEntry> {
    let table = &mut manifest.speakers;
    let one = table.add_voice(VoiceCluster::numbered(1).unwrap());
    let two = table.add_voice(VoiceCluster::numbered(2).unwrap());
    let shown = table.add(name("Priya's iPhone").unwrap(), NameSource::CallApp);
    let said = |speaker: Option<&SpeakerId>, second: u64, text: &str| {
        let source = match speaker {
            Some(_) => MeetingSource::System,
            None => MeetingSource::Microphone,
        };
        let mut line = TranscriptEntry::new(source, second * 1_000, second * 1_000 + 900, text);
        line.speaker = speaker.cloned();
        line
    };
    vec![
        said(None, 1, "Shall we start?"),
        said(Some(&one), 5, "Yes."),
        said(Some(&one), 9, "I finished the migration on Friday."),
        said(Some(&two), 20, "Great."),
        said(Some(&shown), 22, "Hello."),
    ]
}

fn in_person(manifest: &mut MeetingManifest) -> Vec<TranscriptEntry> {
    (manifest.app, manifest.in_person) = (None, true);
    let table = &mut manifest.speakers;
    let one = table.add_voice(VoiceCluster::numbered(1).unwrap());
    let two = table.add_voice(VoiceCluster::numbered(2).unwrap());
    let said = |source, speaker: Option<&SpeakerId>, second: u64, text: &str| {
        let mut line = TranscriptEntry::new(source, second * 1_000, second * 1_000 + 900, text);
        line.speaker = speaker.cloned();
        line
    };
    vec![
        said(MeetingSource::Microphone, Some(&one), 1, "Shall we start?"),
        said(
            MeetingSource::Microphone,
            Some(&two),
            5,
            "The budget is ready.",
        ),
        said(MeetingSource::Microphone, None, 9, "Agreed."),
        said(MeetingSource::System, None, 20, "Ding."),
    ]
}

impl Call {
    fn new(test: &str) -> Self {
        Self::of(test, online)
    }

    /// Two voices around one microphone, a line from neither, and a sound the
    /// computer played.
    pub(crate) fn in_person(test: &str) -> Self {
        Self::of(test, in_person)
    }

    /// A finished meeting of the lines `heard` gives, which sets its table.
    fn of(test: &str, heard: fn(&mut MeetingManifest) -> Vec<TranscriptEntry>) -> Self {
        let id = format!("names-{test}-{}", std::process::id());
        let root = std::env::temp_dir().join(format!("hex-{id}"));
        let base = root.join("meetings");
        let directory = base.join(&id);
        fs::create_dir_all(&directory).unwrap();
        let mut manifest: MeetingManifest = serde_json::from_str(include_str!(
            "../../../tests/fixtures/meetings/1790000000000-1001/manifest.json"
        ))
        .unwrap();
        manifest.id = id;
        let entries = heard(&mut manifest);
        meeting::publish_transcript_files(&directory, &manifest, &entries).unwrap();
        let export = base.join("Meeting.md");
        let document = notes::apply_notes(
            &markdown::render_document(&manifest, &entries),
            "",
            "",
            &notes::render_notes_block(manifest.notes.as_ref().unwrap()),
        );
        fs::write(
            &export,
            meeting::tags::apply_frontmatter(&document, &["Plan".into()]),
        )
        .unwrap();
        manifest.export_path = Some(export.clone());
        manifest.export_sha256 = file_sha256(&export);
        write_manifest(&directory, &manifest).unwrap();
        Self {
            root,
            base,
            directory,
            export,
        }
    }

    /// The call once `You` is Ben, voice 1 is Ana, and both voice 2 and the
    /// call app's name are Priya: every output must read it the same way.
    pub(crate) fn named(test: &str) -> Self {
        let call = Self::new(test);
        let names = ["Ana Ruiz", "Priya", "priya", "Ben"].map(name);
        call.snapshot().save_in(&call.directory, &names).unwrap();
        call
    }

    pub(crate) fn id(&self) -> String {
        self.manifest().id
    }

    pub(crate) fn files(&self) -> [String; 2] {
        [self.read("transcript.md"), self.exported()]
    }

    fn manifest(&self) -> MeetingManifest {
        read_manifest(&self.directory).unwrap()
    }

    fn snapshot(&self) -> Snapshot {
        let entries = notes::summary_entries(&self.directory).unwrap();
        let manifest = self.manifest();
        Snapshot::of(&manifest, &manifest.speakers, &entries).unwrap()
    }

    /// Names the three speakers, and leaves `You`.
    fn save(&self, names: [Option<&str>; 3]) -> Result<Export, NotSaved> {
        let [one, two, shown] = names.map(|shown| shown.and_then(name));
        self.snapshot()
            .save_in(&self.directory, &[one, two, shown, None])
    }

    fn read(&self, file: &str) -> String {
        fs::read_to_string(self.directory.join(file)).unwrap()
    }

    fn exported(&self) -> String {
        fs::read_to_string(&self.export).unwrap()
    }
}

#[test]
fn a_snapshot_lists_who_spoke_with_their_label_typed_name_and_longest_line() {
    let call = Call::new("lists");
    let listed = |call: &Call| {
        call.snapshot()
            .speakers
            .into_iter()
            .map(|who| {
                let label = who.label().as_str().to_owned();
                (label, who.typed, who.sample.start_ms, who.sample.text)
            })
            .collect::<Vec<_>>()
    };
    let migration = "I finished the migration on Friday.";
    let mut expected = vec![
        ("Speaker 1".to_owned(), None, 9_000, migration.to_owned()),
        ("Speaker 2".to_owned(), None, 20_000, "Great.".to_owned()),
        (
            "Priya's iPhone".to_owned(),
            None,
            22_000,
            "Hello.".to_owned(),
        ),
        ("You".to_owned(), None, 1_000, "Shall we start?".to_owned()),
    ];
    assert_eq!(listed(&call), expected);
    call.save([Some("Ana"), None, Some("Priya")]).unwrap();
    expected[0].1 = name("Ana");
    expected[2].1 = name("Priya");
    assert_eq!(listed(&call), expected);

    // Someone in the table whose lines were all deleted isn't offered.
    let mut entries = notes::summary_entries(&call.directory).unwrap();
    entries.retain(|entry| entry.start_ms != 20_000);
    let heard = Snapshot::new(&call.manifest().speakers, &entries, true).unwrap();
    assert_eq!(heard.speakers.len(), 3);
    entries.clear();
    let table = call.manifest().speakers;
    assert_eq!(Snapshot::new(&table, &entries, true), None);
}

#[test]
fn saving_changes_the_table_the_folders_transcript_and_the_export_but_no_lines() {
    let call = Call::new("saves");
    let (lines, exported) = (call.read("transcript.ndjson"), call.exported());
    let before = call.manifest();
    assert_eq!(
        call.save([Some("Ana"), None, Some("Priya")]).unwrap(),
        Export::Current
    );

    assert_eq!(call.read("transcript.ndjson"), lines);
    let folder = call.read("transcript.md");
    assert!(folder.contains("**00:05 Ana**  Yes."), "{folder}");
    assert!(folder.contains("**00:20 Speaker 2**  Great."), "{folder}");
    // Everything but the labels stays: title, tags, details and summary.
    assert!(exported.starts_with("---\ntags:\n  - \"Plan\"\n---\n"));
    assert!(exported.contains(notes::NOTES_START));
    assert_eq!(
        call.exported(),
        exported
            .replace("Speaker 1", "Ana")
            .replace("Priya's iPhone", "Priya")
    );
    let saved = call.manifest();
    assert_eq!(saved.export_sha256, file_sha256(&call.export));
    // The summary stays, marked as older than the names.
    let (old, kept) = (before.notes.unwrap(), saved.notes.unwrap());
    assert!(!old.names_changed && kept.names_changed);
    assert_eq!(kept.summary, old.summary);

    // Clearing every name brings back the files as they were.
    assert_eq!(call.save([None; 3]).unwrap(), Export::Current);
    assert_eq!(call.exported(), exported);
    assert_eq!(call.manifest().speakers, before.speakers);
}

#[test]
fn an_export_the_user_edited_or_removed_is_left_alone_and_said_so() {
    let call = Call::new("export");
    fs::write(&call.export, "My own notes").unwrap();
    assert_eq!(
        call.save([Some("Ana"), None, None]).unwrap(),
        Export::LeftAlone
    );
    assert_eq!(call.exported(), "My own notes");
    fs::remove_file(&call.export).unwrap();
    assert_eq!(
        call.save([Some("Ben"), None, None]).unwrap(),
        Export::LeftAlone
    );
    assert!(!call.export.exists());
    // The names are saved either way.
    assert!(call.read("transcript.md").contains("Ben"));
    assert_eq!(call.manifest().export_error, None);
}

#[test]
fn saving_is_refused_while_the_meeting_is_busy() {
    let call = Call::new("busy");
    let untouched = call.read("manifest.json");
    let refused = || {
        assert!(matches!(
            call.save([Some("Ana"), None, None]),
            Err(NotSaved::Busy)
        ));
    };
    // Notes, a rename, a line deletion or a new transcription holds this.
    let claim = MeetingWrite::claim(&call.directory).unwrap();
    refused();
    drop(claim);
    let recording = ActiveMeeting::acquire(&call.directory).unwrap();
    refused();
    drop(recording);
    let pending = call.directory.join(FINAL_PENDING_FILE);
    fs::write(&pending, "").unwrap();
    refused();
    fs::remove_file(&pending).unwrap();
    assert_eq!(call.read("manifest.json"), untouched);
    call.save([Some("Ana"), None, None]).unwrap();
}

#[test]
fn saving_is_refused_once_the_transcript_or_its_names_changed() {
    let call = Call::new("changed");
    let stale = call.snapshot();
    let refused = |snapshot: &Snapshot| {
        matches!(
            snapshot.save_in(&call.directory, &[None, None, None, None]),
            Err(NotSaved::Changed)
        )
    };
    call.save([Some("Ana"), None, None]).unwrap();
    assert!(refused(&stale), "renamed elsewhere");

    let stale = call.snapshot();
    let mut entries = notes::summary_entries(&call.directory).unwrap();
    entries[0].text = "Shall we begin?".into();
    meeting::publish_transcript_files(&call.directory, &call.manifest(), &entries).unwrap();
    let untouched = call.read("manifest.json");
    assert!(refused(&stale), "another transcript");
    assert_eq!(call.read("manifest.json"), untouched);
}

#[test]
fn one_name_for_two_speakers_reads_as_one_everywhere_and_both_can_still_be_named() {
    let call = Call::new("joined");
    let read = || {
        Library::new(&call.base)
            .meeting(&call.manifest().id)
            .unwrap()
    };
    call.save([Some("Priya"), None, Some("priya")]).unwrap();

    for text in [call.read("transcript.md"), call.exported()] {
        assert!(text.contains("Priya") && !text.contains("priya"), "{text}");
    }
    let meeting = read();
    let everyone = meeting.manifest.labels().everyone().collect::<Vec<_>>();
    assert_eq!(everyone, ["You", "Them", "Priya", "Speaker 2"]);
    assert_eq!(meeting.entries[1].speaker, meeting.entries[4].speaker);

    // Each is still its own row to name, and the pane's snapshot still saves.
    let names = meeting.nameable().unwrap();
    assert_eq!(names, call.snapshot());
    assert_eq!(names.speakers.len(), 4);
    names
        .save_in(&call.directory, &[name("Priya"), None, name("Ben"), None])
        .unwrap();
    let everyone = read();
    let everyone = everyone.manifest.labels().everyone().collect::<Vec<_>>();
    assert_eq!(everyone, ["You", "Them", "Priya", "Speaker 2", "Ben"]);
}

#[test]
fn you_can_be_named_and_them_only_while_nobody_was_separated() {
    let call = Call::new("tracks");
    let labels = |manifest: &MeetingManifest, entries: &[TranscriptEntry]| {
        let names = Snapshot::of(manifest, &manifest.speakers, entries);
        let speakers = names.map_or(Vec::new(), |names| names.speakers);
        let labels = speakers.iter().map(|who| who.label().as_str().to_owned());
        labels.collect::<Vec<_>>()
    };
    let mut manifest = call.manifest();
    let entries = notes::summary_entries(&call.directory).unwrap();
    manifest.speakers = Speakers::default();
    assert_eq!(labels(&manifest, &entries), ["Them", "You"]);
    manifest.imported = true;
    assert!(labels(&manifest, &entries).is_empty(), "one track, Speaker");
    // Only a microphone and no call app: a room, perhaps of several people.
    (manifest.imported, manifest.app) = (false, None);
    assert!(labels(&manifest, &entries[..1]).is_empty());

    manifest = call.manifest();
    manifest.speakers = Speakers::default();
    write_manifest(&call.directory, &manifest).unwrap();
    let (folder, exported) = (call.read("transcript.md"), call.exported());
    let save = |names: [_; 2]| call.snapshot().save_in(&call.directory, &names).unwrap();
    save([name("Ben"), name("Ana")]);
    assert!(
        call.read("transcript.md")
            .contains("**00:01 Ana**  Shall we start?")
    );
    assert!(call.read("transcript.md").contains("**00:22 Ben**  Hello."));
    assert!(call.exported().contains("**Ana** · 00:01"));
    let meeting = Library::new(&call.base).meeting(&manifest.id).unwrap();
    assert_eq!(meeting.nameable().unwrap(), call.snapshot());

    save([None, None]);
    assert_eq!(call.manifest().speakers, Speakers::default());
    assert!(folder.contains("You") && call.read("transcript.md").contains("**00:01 You**"));
    assert!(exported.contains("**You**") && call.exported().contains("**You** · 00:01"));
}

#[test]
fn a_summary_written_after_the_names_clears_its_mark_and_keeps_a_typed_title() {
    let call = Call::new("summary");
    let id = call.manifest().id;
    meeting::write::rename(&call.directory, "My title", false).unwrap();
    call.save([Some("Ana"), None, None]).unwrap();
    let again = notes::MeetingNotes {
        title: "Ana's migration".into(),
        summary: "Ana finished the migration.".into(),
        ..Default::default()
    };
    let claim = notes::InProgress::claim(&id).unwrap();
    notes::publish_notes(&call.directory, claim, again, false, false).unwrap();
    let manifest = call.manifest();
    assert!(!manifest.notes.as_ref().unwrap().names_changed);
    assert_eq!(meeting::display_title(&manifest), "My title");
    assert!(call.exported().contains("# My title\n"));
    assert!(call.exported().contains("Ana finished the migration."));
}

#[test]
fn a_meeting_without_a_summary_gets_none_from_its_names() {
    let call = Call::new("no-summary");
    let mut manifest = call.manifest();
    manifest.notes = None;
    write_manifest(&call.directory, &manifest).unwrap();
    call.save([Some("Ana"), None, None]).unwrap();
    assert_eq!(call.manifest().notes, None);
}

#[test]
fn everyone_in_a_room_can_be_named_but_a_line_from_nobody_known_cannot() {
    let call = Call::in_person("room");
    let snapshot = call.snapshot();
    let labels = snapshot.speakers.iter().map(|who| who.label().as_str());
    assert_eq!(labels.collect::<Vec<_>>(), ["Speaker 1", "Speaker 2"]);
    snapshot
        .save_in(&call.directory, &[name("Ana"), None])
        .unwrap();
    let folder = call.read("transcript.md");
    assert!(
        folder.contains("**00:01 Ana**  Shall we start?"),
        "{folder}"
    );
    assert!(folder.contains("**00:05 Speaker 2**"), "{folder}");
    assert!(folder.contains("**00:09 Speaker**  Agreed."), "{folder}");
}
