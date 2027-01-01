//! A meeting's speakers as a reader meets them: one person per name.
//!
//! Voices can be split, and a person can join a call twice. Giving two
//! speakers the same name says they are one, so a reader sees one speaker
//! and their neighboring lines as one turn. Only the view joins them: both
//! rows stay in the table, and changing one name separates them again.
//!
//! A name typed for a whole track, `You` or `Them`, is a row no line points
//! at. The view points that track's unnamed lines at it.

use std::borrow::Cow;
use std::collections::HashMap;

use super::{Labels, SpeakerId, Speakers, Tracks};
use crate::meeting::TranscriptEntry;

/// The table and lines every output is written from. They are the saved ones
/// unless a typed name joined two speakers or named a track.
pub(in crate::meeting) struct ReaderView<'a> {
    pub speakers: Cow<'a, Speakers>,
    pub entries: Cow<'a, [TranscriptEntry]>,
}

impl<'a> ReaderView<'a> {
    pub fn of(speakers: &'a Speakers, entries: &'a [TranscriptEntry]) -> Self {
        let joined = speakers.joined();
        if joined.is_empty() && speakers.0.iter().all(|row| row.track.is_none()) {
            return Self {
                speakers: Cow::Borrowed(speakers),
                entries: Cow::Borrowed(entries),
            };
        }
        let said = Labels::by_track(speakers);
        let mut entries = entries.to_vec();
        for entry in &mut entries {
            if said.speaker(entry).is_none()
                && let Some(row) = speakers.track_row(entry.source)
            {
                entry.speaker = Some(row.id.clone());
            }
            if let Some(id) = entry.speaker.as_ref().and_then(|id| joined.get(id)) {
                entry.speaker = Some(id.clone());
            }
        }
        let mut people = speakers.clone();
        people.0.retain(|row| !joined.contains_key(&row.id));
        for row in speakers.0.iter().filter(|row| row.track.is_some()) {
            // Whoever stands for them has the track's lines too.
            let person = joined.get(&row.id);
            if let Some(person) = people.0.iter_mut().find(|p| Some(&p.id) == person) {
                person.track = person.track.or(row.track);
            }
        }
        Self {
            speakers: Cow::Owned(people),
            entries: Cow::Owned(entries),
        }
    }

    pub fn labels(&self, tracks: Tracks) -> Labels<'_> {
        Labels::new(&self.speakers, tracks)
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
        let labels = view.labels(Tracks::Call);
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
    fn a_tracks_name_is_on_its_unnamed_lines_and_takes_its_labels_place() {
        use MeetingSource::{Microphone, System};
        let line = |source, start| TranscriptEntry::new(source, start, start + 900, "Hi.");
        let lines = [line(Microphone, 0), line(System, 1_000)];
        let mut speakers = Speakers::default();
        speakers.name_track(Microphone, name("Ana"), &lines);
        let view = ReaderView::of(&speakers, &lines);
        let labels = view.labels(Tracks::Call);
        assert_eq!(labels.everyone().collect::<Vec<_>>(), ["Them", "Ana"]);
        assert_eq!(labels.of(&view.entries[0]).as_str(), "Ana");
        assert_eq!(labels.of(&view.entries[1]).as_str(), "Them");
        speakers.name_track(System, name("Ben"), &lines);
        let view = ReaderView::of(&speakers, &lines);
        let labels = view.labels(Tracks::Call);
        assert_eq!(labels.everyone().collect::<Vec<_>>(), ["Ana", "Ben"]);
        assert_eq!(labels.of(&view.entries[1]).as_str(), "Ben");
    }

    #[test]
    fn a_track_and_a_voice_with_one_name_are_one_person_and_named_lines_keep_theirs() {
        let (mut speakers, [one, ..], mut lines) = call();
        lines.push(TranscriptEntry::new(
            MeetingSource::Microphone,
            9_000,
            9_900,
            "Hi.",
        ));
        speakers.rename(&one, name("Ana"));
        speakers.name_track(MeetingSource::Microphone, name("Ana"), &lines);
        let view = ReaderView::of(&speakers, &lines);
        let labels = view.labels(Tracks::Call);
        let everyone = labels.everyone().collect::<Vec<_>>();
        assert_eq!(everyone, ["Them", "Ana", "Speaker 2", "Alex", "Alex"]);
        let said = view.entries.iter().map(|line| labels.of(line).to_string());
        assert_eq!(
            said.collect::<Vec<_>>(),
            ["Ana", "Speaker 2", "Alex", "Alex", "Ana"]
        );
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
