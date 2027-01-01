//! Meetings in one room (`Labs › In-person speakers`): one microphone heard
//! everyone, so it is the microphone whose voices are separated.

use std::path::Path;

use super::diarize::{self, FinalPass};
use crate::meeting::entry::WordTiming;
use crate::meeting::{MeetingManifest, MeetingSource, TranscriptEntry};

/// The most of a room's speech the computer may have played, in percent, so
/// that a short video or a notification doesn't make it a call.
const MAX_SYSTEM_PERCENT: u64 = 5;

/// Whether everyone in the recording was around its microphone: Hex recorded
/// it, outside any call app, and the computer played next to no speech.
pub(super) fn in_one_room(manifest: &MeetingManifest, entries: &[TranscriptEntry]) -> bool {
    let heard_on = |source: MeetingSource| -> u64 {
        entries
            .iter()
            .filter(|entry| entry.source == source && !entry.text.trim().is_empty())
            .map(|entry| entry.end_ms.saturating_sub(entry.start_ms))
            .sum()
    };
    let (microphone, system) = (
        heard_on(MeetingSource::Microphone),
        heard_on(MeetingSource::System),
    );
    !manifest.imported
        && manifest.app.is_none()
        && microphone > 0
        && system * 100 <= (microphone + system) * MAX_SYSTEM_PERCENT
}

/// Numbers the people of a meeting in one room, and records in the manifest
/// whether it was one. `None`, for the lines to be named as a call's, when
/// `lab_on` is unset, the recording isn't such a meeting, or fewer than two
/// voices could be told apart.
pub(super) fn separate(
    directory: &Path,
    manifest: &mut MeetingManifest,
    entries: &[TranscriptEntry],
    entry_words: &[Vec<WordTiming>],
    lab_on: bool,
    model_override: Option<&Path>,
) -> Option<Vec<TranscriptEntry>> {
    manifest.in_person = false;
    if !lab_on || !in_one_room(manifest, entries) {
        return None;
    }
    let (named, pass) = diarize::diarize_room(
        directory,
        &manifest.id,
        entries.to_vec(),
        entry_words,
        model_override,
    );
    if pass == FinalPass::CutShort {
        manifest.warnings.push(diarize::CUT_SHORT_WARNING.into());
    }
    if named.speakers.is_empty() {
        return None;
    }
    manifest.in_person = true;
    manifest.speakers = named.speakers;
    manifest.diarizer_version = Some(diarize::DIARIZER_VERSION);
    Some(named.entries)
}
