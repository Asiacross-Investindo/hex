//! Naming the speakers of a finished meeting.
//!
//! The speaker table is the authority: a save changes it, then refreshes the
//! files written from it. The transcript's own lines are never rewritten.
//! The save path and its refusals follow Joseph Lozano's branch for #4426.

use std::hash::{DefaultHasher, Hash, Hasher};
use std::path::Path;

use color_eyre::eyre::eyre;

use super::speakers::Speaker;
use super::write::MeetingWrite;
use super::write::markdown::{RewriteOutcome, RewritePolicy, rewrite};
use super::{
    FINAL_PENDING_FILE, Label, Labels, MeetingManifest, MeetingSource, MeetingStatus, SpeakerName,
    Speakers, Tracks, TranscriptEntry, final_transcript_exists, meeting_is_active, write_manifest,
};

/// A speaker the user can name.
#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) struct Nameable {
    who: Who,
    /// The name the user typed earlier.
    pub typed: Option<SpeakerName>,
    /// Something they said, to tell who it is.
    pub sample: Sample,
}

/// Whom a name is for.
#[derive(Clone, Debug, Eq, PartialEq)]
enum Who {
    /// A speaker in the table, as they are without a typed name.
    Speaker(Speaker),
    /// Everyone on a track: `You` or `Them`.
    Track(MeetingSource),
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) struct Sample {
    pub start_ms: u64,
    pub text: String,
}

/// The speakers of one published transcript. A save is refused once the
/// transcript or its names are no longer these, because an id or a number
/// can mean someone else in another transcription. The fingerprint lives
/// only in memory.
#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) struct Snapshot {
    pub speakers: Vec<Nameable>,
    revision: u64,
}

/// Why names were not saved. Nothing was written to the speaker table.
#[derive(Debug)]
pub(crate) enum NotSaved {
    /// The meeting is recording, transcribing, or having its notes, title or
    /// lines written.
    Busy,
    /// The transcript or its names changed since the snapshot.
    Changed,
    Failed(color_eyre::Report),
}

/// What became of the exported Markdown when names were saved.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum Export {
    /// It shows the names, or the meeting never had one.
    Current,
    /// The user edited or removed it, so Hex left it alone.
    LeftAlone,
    /// It could not be written; the manifest says why.
    Failed,
}

impl Snapshot {
    /// The speakers of `manifest`'s meeting, whose saved table and lines are
    /// these.
    pub fn of(
        manifest: &MeetingManifest,
        table: &Speakers,
        entries: &[TranscriptEntry],
    ) -> Option<Self> {
        let online = manifest.tracks() == Tracks::Call
            && (manifest.app.is_some()
                || entries
                    .iter()
                    .any(|entry| entry.source == MeetingSource::System));
        Self::new(table, entries, online)
    }

    /// The speakers heard in `entries`, in the table's order, then the tracks
    /// that stand for one person: in an `online` meeting `You`, and `Them`
    /// while no remote speaker was separated. A leftover `Them` means nobody
    /// knows who. Online, the microphone is nobody else whatever a line
    /// claims. `None` when there is nobody to name.
    pub fn new(table: &Speakers, entries: &[TranscriptEntry], online: bool) -> Option<Self> {
        let mut speakers = table
            .0
            .iter()
            .filter_map(|speaker| {
                let said = entries.iter().filter(|entry| {
                    (entry.source == MeetingSource::System || !online)
                        && entry.speaker.as_ref() == Some(&speaker.id)
                });
                Some(Nameable {
                    who: Who::Speaker(speaker.untyped()),
                    typed: speaker.typed_name().cloned(),
                    sample: Sample::of(said)?,
                })
            })
            .collect::<Vec<_>>();
        let tracks = [
            (MeetingSource::System, online && !table.separated()),
            (MeetingSource::Microphone, online),
        ];
        for (track, _) in tracks.into_iter().filter(|(_, one_person)| *one_person) {
            let said = entries.iter().filter(|entry| entry.source == track);
            speakers.extend(Sample::of(said).map(|sample| Nameable {
                who: Who::Track(track),
                typed: table.track_name(track).cloned(),
                sample,
            }));
        }
        if speakers.is_empty() {
            return None;
        }
        let mut hasher = DefaultHasher::new();
        for entry in entries {
            if !entry.text.trim().is_empty() {
                entry.hash(&mut hasher);
            }
        }
        Some(Self {
            speakers,
            revision: hasher.finish(),
        })
    }

    /// Calls each speaker what `names` says, in this snapshot's order, or
    /// with `None` what they were called before anyone typed a name.
    pub fn save(&self, id: &str, names: &[Option<SpeakerName>]) -> Result<Export, NotSaved> {
        if !crate::labs::name_speakers() {
            return Err(NotSaved::Failed(eyre!("Labs › Name speakers is off")));
        }
        if !super::delete::plausible_id(id) {
            return Err(NotSaved::Changed);
        }
        let root = super::root().map_err(NotSaved::Failed)?;
        self.save_in(&root.join(id), names)
    }

    fn save_in(&self, directory: &Path, names: &[Option<SpeakerName>]) -> Result<Export, NotSaved> {
        let mut writer = MeetingWrite::claim(directory).map_err(|_| NotSaved::Busy)?;
        let mut refused = None;
        let saved = writer.update(|manifest| {
            let entries = match self.entries(directory, manifest) {
                Ok(entries) if names.len() == self.speakers.len() => entries,
                refusal => {
                    refused = Some(refusal.err().unwrap_or(NotSaved::Changed));
                    return Err(eyre!("the names were not saved"));
                }
            };
            for (speaker, name) in self.speakers.iter().zip(names) {
                match &speaker.who {
                    Who::Speaker(row) => {
                        manifest.speakers.rename(&row.id, name.clone());
                    }
                    Who::Track(track) => {
                        manifest.speakers.name_track(*track, name.clone(), &entries)
                    }
                }
            }
            if let Some(notes) = &mut manifest.notes {
                notes.names_changed = true;
            }
            super::markdown::write_folder_transcript(directory, manifest, &entries)?;
            // The names are saved before the export changes, so a crash here
            // never leaves an export ahead of its meeting.
            write_manifest(directory, manifest)?;
            Ok(refresh_export(manifest, &entries))
        });
        match (saved, refused) {
            (Ok((_, export)), _) => Ok(export),
            (Err(_), Some(refused)) => Err(refused),
            (Err(error), None) => Err(NotSaved::Failed(error)),
        }
    }

    /// The published lines, when they and the names are still this
    /// snapshot's and nothing else is at work on the meeting.
    fn entries(
        &self,
        directory: &Path,
        manifest: &MeetingManifest,
    ) -> Result<Vec<TranscriptEntry>, NotSaved> {
        if manifest.status.is_active()
            || meeting_is_active(directory) != Some(false)
            || directory.join(FINAL_PENDING_FILE).exists()
        {
            return Err(NotSaved::Busy);
        }
        if manifest.status != MeetingStatus::Complete || !final_transcript_exists(directory) {
            return Err(NotSaved::Changed);
        }
        let entries = super::notes::summary_entries(directory).map_err(NotSaved::Failed)?;
        if Self::of(manifest, &manifest.speakers, &entries).as_ref() != Some(self) {
            return Err(NotSaved::Changed);
        }
        Ok(entries)
    }
}

/// Writes meeting `id`'s summary again after its names were saved, with the
/// writer the user chose. Without one, or if it fails, the old summary stays
/// and stays marked. Asks whether the writer is there: call it off the UI
/// thread.
pub(crate) fn refresh_summary(id: &str) {
    let outdated = super::root()
        .and_then(|root| super::read_manifest(&root.join(id)))
        .is_ok_and(|manifest| manifest.notes.is_some_and(|notes| notes.names_changed));
    if outdated && super::notes_wanted() {
        super::spawn_summary(id.to_owned(), |_| {});
    }
}

impl Nameable {
    /// What the speaker is called without a typed name.
    pub fn label(&self) -> Label<'_> {
        match &self.who {
            Who::Speaker(row) => row.label(),
            Who::Track(track) => Labels::default().track(*track),
        }
    }
}

impl Sample {
    /// The longest of the lines: the one most likely to give its speaker away.
    fn of<'a>(said: impl Iterator<Item = &'a TranscriptEntry>) -> Option<Self> {
        said.filter(|entry| !entry.text.trim().is_empty())
            .min_by_key(|entry| {
                (
                    std::cmp::Reverse(entry.text.chars().count()),
                    entry.start_ms,
                )
            })
            .map(|entry| Self {
                start_ms: entry.start_ms,
                text: entry.text.trim().to_owned(),
            })
    }
}

/// Shows the names in the exported Markdown while it is still as Hex wrote
/// it. A failure is recorded in the manifest: the names are saved without it.
fn refresh_export(manifest: &mut MeetingManifest, entries: &[TranscriptEntry]) -> Export {
    let Some(path) = manifest.export_path.clone() else {
        return Export::Current;
    };
    let mut written = manifest.export_sha256.clone();
    let section = super::markdown::transcript_section(manifest, entries);
    let outcome = rewrite(
        &path,
        &mut written,
        RewritePolicy::ExistingFileIfOwned,
        |document| super::markdown::replace_transcript_section(document, &section),
    );
    match outcome {
        Ok(RewriteOutcome::NotOwned) => Export::LeftAlone,
        Ok(RewriteOutcome::Written | RewriteOutcome::Unchanged) => {
            manifest.export_sha256 = written;
            manifest.export_error = None;
            Export::Current
        }
        Err(error) => {
            tracing::warn!(%error, meeting = manifest.id, "could not update meeting Markdown");
            manifest.export_error = Some(error.to_string());
            Export::Failed
        }
    }
}

#[cfg(test)]
pub(crate) mod tests;
