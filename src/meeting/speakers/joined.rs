//! A meeting's speakers as a reader meets them: one person per name.
//!
//! Voices can be split, and a person can join a call twice. Giving two
//! speakers the same name says they are one, so a reader sees one speaker
//! and their neighboring lines as one turn. Only the view joins them: both
//! rows stay in the table, and changing one name separates them again.

use std::borrow::Cow;
use std::collections::HashMap;

use super::{Labels, SpeakerId, Speakers};
use crate::meeting::TranscriptEntry;

/// The table and lines every output is written from. They are the saved ones
/// unless a typed name joined two speakers.
pub(in crate::meeting) struct ReaderView<'a> {
    pub speakers: Cow<'a, Speakers>,
    pub entries: Cow<'a, [TranscriptEntry]>,
}

impl<'a> ReaderView<'a> {
    pub fn of(speakers: &'a Speakers, entries: &'a [TranscriptEntry]) -> Self {
        let joined = speakers.joined();
        if joined.is_empty() {
            return Self {
                speakers: Cow::Borrowed(speakers),
                entries: Cow::Borrowed(entries),
            };
        }
        let mut speakers = speakers.clone();
        speakers.0.retain(|row| !joined.contains_key(&row.id));
        let mut entries = entries.to_vec();
        for entry in &mut entries {
            if let Some(id) = entry.speaker.as_ref().and_then(|id| joined.get(id)) {
                entry.speaker = Some(id.clone());
            }
        }
        Self {
            speakers: Cow::Owned(speakers),
            entries: Cow::Owned(entries),
        }
    }

    pub fn labels(&self, imported: bool) -> Labels<'_> {
        Labels::of_recording(&self.speakers, imported)
    }
}

impl Speakers {
    /// Each row that is someone else's too, and the row that stands for them:
    /// the first whose name was typed. Rows share a person when their names
    /// match, ignoring case, and at least one was typed. Two people a call app
    /// shows under one name are two people.
    fn joined(&self) -> HashMap<SpeakerId, SpeakerId> {
        let mut people = HashMap::new();
        for row in &self.0 {
            if let Some(name) = row.typed_name() {
                people
                    .entry(name.as_str().to_lowercase())
                    .or_insert(&row.id);
            }
        }
        if people.is_empty() {
            return HashMap::new();
        }
        self.0
            .iter()
            .filter_map(|row| {
                let person = *people.get(&row.name.as_ref()?.as_str().to_lowercase())?;
                (*person != row.id).then(|| (row.id.clone(), person.clone()))
            })
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::super::{NameSource, SpeakerName, VoiceCluster};
    use super::*;
    use crate::meeting::{MeetingSource, coalesce_transcript};

    fn name(shown: &str) -> Option<SpeakerName> {
        SpeakerName::parse(shown)
    }

    /// Voices 1 and 2, then two people the call app shows as `Alex`, each
    /// saying one line right after the other.
    fn call() -> (Speakers, [SpeakerId; 4], Vec<TranscriptEntry>) {
        let mut speakers = Speakers::default();
        let ids = [
            speakers.add_voice(VoiceCluster::numbered(1).unwrap()),
            speakers.add_voice(VoiceCluster::numbered(2).unwrap()),
            speakers.add(name("Alex").unwrap(), NameSource::CallApp),
            speakers.add(name("Alex").unwrap(), NameSource::CallApp),
        ];
        let lines = (0..).step_by(1_000).zip(&ids).map(|(start, id)| {
            let mut line = TranscriptEntry::new(MeetingSource::System, start, start + 900, "Hi.");
            line.speaker = Some(id.clone());
            line
        });
        let lines = lines.collect();
        (speakers, ids, lines)
    }

    /// Everyone listed, and who said each turn.
    fn read(speakers: &Speakers, entries: &[TranscriptEntry]) -> (Vec<String>, Vec<String>) {
        let view = ReaderView::of(speakers, entries);
        let labels = view.labels(false);
        let turns = coalesce_transcript(view.entries.iter().cloned());
        (
            labels.everyone().skip(2).map(str::to_owned).collect(),
            turns
                .iter()
                .map(|turn| labels.of(turn).to_string())
                .collect(),
        )
    }

    #[test]
    fn one_name_is_one_speaker_and_one_turn_until_a_name_changes() {
        let (mut speakers, [one, two, ..], lines) = call();
        speakers.rename(&one, name("Ana"));
        speakers.rename(&two, name("ANA"));
        let joined = ["Ana", "Alex", "Alex"].map(str::to_owned).to_vec();
        assert_eq!(read(&speakers, &lines), (joined.clone(), joined));

        // A view of a view is the same view.
        let view = ReaderView::of(&speakers, &lines);
        let again = ReaderView::of(&view.speakers, &view.entries);
        assert!(matches!(again.speakers, Cow::Borrowed(_)));

        speakers.rename(&two, name("Ben"));
        let apart = ["Ana", "Ben", "Alex", "Alex"].map(str::to_owned).to_vec();
        assert_eq!(read(&speakers, &lines), (apart.clone(), apart));
    }

    #[test]
    fn people_a_call_app_shows_under_one_name_stay_separate_until_it_is_typed() {
        let (mut speakers, [one, _, alex, _], lines) = call();
        let view = ReaderView::of(&speakers, &lines);
        assert!(matches!(view.entries, Cow::Borrowed(_)));
        // Confirming the name one of them already has isn't typing it.
        speakers.rename(&alex, name("Alex"));
        assert!(speakers.joined().is_empty());

        // Typed for a voice, it is everyone with that name.
        speakers.rename(&one, name("alex"));
        let (listed, turns) = read(&speakers, &lines);
        assert_eq!(listed, ["alex", "Speaker 2"]);
        assert_eq!(turns, ["alex", "Speaker 2", "alex"]);
    }
}
