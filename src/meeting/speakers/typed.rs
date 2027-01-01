//! Names the user typed for a meeting's speakers.
//!
//! A typed name goes in the speaker's row, never on the transcript's lines,
//! so taking it away brings back what the row was called before: its voice
//! number, or the name the call app showed.

use serde::{Deserialize, Serialize};

use super::{Label, NameSource, Speaker, SpeakerId, SpeakerName, Speakers, Tracks};
use crate::meeting::MeetingSource;

/// The name a speaker had before the user typed one. A voice cluster needs
/// none: its row keeps its number.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub(super) struct Earlier {
    name: SpeakerName,
    from: NameSource,
}

impl Earlier {
    /// Reads a row's saved `earlier`. One that could not have been an earlier
    /// name is dropped; the typed name stays.
    pub(super) fn saved(row: Option<serde_json::Value>, from: NameSource) -> Option<Self> {
        let earlier: Self = serde_json::from_value(row?).ok()?;
        (from == NameSource::User
            && matches!(earlier.from, NameSource::CallApp | NameSource::Calendar))
        .then_some(earlier)
    }
}

impl Speakers {
    /// Calls `id` what the user typed, or with `None` what it was called
    /// before. Typing the name it already had is not a typed name: two people
    /// a call app shows under one name are still two people. False when the
    /// table has no such speaker.
    pub(in crate::meeting) fn rename(
        &mut self,
        id: &SpeakerId,
        typed: Option<SpeakerName>,
    ) -> bool {
        let Some(speaker) = self.0.iter_mut().find(|speaker| speaker.id == *id) else {
            return false;
        };
        speaker.restore();
        if typed.is_some() && typed != speaker.name {
            if speaker.from != NameSource::User
                && let Some(name) = speaker.name.take()
            {
                speaker.earlier = Some(Earlier {
                    name,
                    from: speaker.from,
                });
            }
            speaker.name = typed;
            speaker.from = NameSource::User;
        }
        true
    }
}

impl Speaker {
    /// The name the user typed, if they did.
    pub(in crate::meeting) fn typed_name(&self) -> Option<&SpeakerName> {
        self.name.as_ref().filter(|_| self.from == NameSource::User)
    }

    /// The speaker as they were before anyone typed a name.
    pub(in crate::meeting) fn untyped(&self) -> Self {
        let mut speaker = self.clone();
        speaker.restore();
        speaker
    }

    /// What the speaker's lines are called.
    pub(in crate::meeting) fn label(&self) -> Label<'_> {
        Label::of_speaker(
            MeetingSource::System,
            self.name.as_ref(),
            self.voice.as_ref(),
            Tracks::Call,
        )
    }

    /// Takes a typed name away. A row with nothing under it keeps its name.
    fn restore(&mut self) {
        if self.from != NameSource::User {
            return;
        }
        if let Some(earlier) = self.earlier.take() {
            self.name = Some(earlier.name);
            self.from = earlier.from;
        } else if self.voice.is_some() {
            self.name = None;
            self.from = NameSource::Voice;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::super::{Labels, VoiceCluster};
    use super::*;
    use crate::meeting::TranscriptEntry;

    fn name(shown: &str) -> Option<SpeakerName> {
        SpeakerName::parse(shown)
    }

    fn call() -> (Speakers, SpeakerId, SpeakerId) {
        let mut speakers = Speakers::default();
        let voice = speakers.add_voice(VoiceCluster::numbered(4).unwrap());
        let shown = speakers.add(name("Priya's iPhone").unwrap(), NameSource::CallApp);
        (speakers, voice, shown)
    }

    fn reread(speakers: &Speakers) -> Speakers {
        serde_json::from_str(&serde_json::to_string(speakers).unwrap()).unwrap()
    }

    #[test]
    fn a_typed_name_is_what_the_line_says_and_clearing_it_brings_back_the_earlier_label() {
        let (mut speakers, voice, shown) = call();
        let untouched = speakers.clone();
        let said = |speakers: &Speakers, id: &SpeakerId| {
            let mut line = TranscriptEntry::new(MeetingSource::System, 0, 900, "Hi.");
            line.speaker = Some(id.clone());
            Labels::by_track(speakers).of(&line).as_str().to_owned()
        };
        for (id, earlier) in [(&voice, "Speaker 4"), (&shown, "Priya's iPhone")] {
            assert!(speakers.rename(id, name("Priya Nair")));
            assert_eq!(said(&reread(&speakers), id), "Priya Nair");
            // A second typed name does not become the earlier one.
            assert!(speakers.rename(id, name("Priya N.")));
            speakers = reread(&speakers);
            assert!(speakers.rename(id, None));
            assert_eq!(said(&speakers, id), earlier);
        }
        assert_eq!(speakers, untouched);
        assert!(!speakers.rename(&SpeakerId::numbered(9).unwrap(), name("Sam")));
    }

    #[test]
    fn a_typed_name_is_saved_beside_the_number_or_name_it_covers() {
        let (mut speakers, voice, shown) = call();
        speakers.rename(&voice, name("Ana"));
        speakers.rename(&shown, name("Priya Nair"));
        assert_eq!(
            serde_json::to_value(&speakers).unwrap(),
            serde_json::json!([
                {"id": "s1", "name": "Ana", "voice": 4, "from": "user"},
                {"id": "s2", "name": "Priya Nair", "from": "user",
                 "earlier": {"name": "Priya's iPhone", "from": "call_app"}},
            ])
        );
        assert_eq!(reread(&speakers), speakers);
    }

    #[test]
    fn typing_the_name_a_speaker_already_had_is_not_a_typed_name() {
        let (mut speakers, _, shown) = call();
        let untouched = speakers.clone();
        speakers.rename(&shown, name("Priya's iPhone"));
        assert_eq!(speakers, untouched);
        speakers.rename(&shown, name("Priya Nair"));
        speakers.rename(&shown, name("Priya's iPhone"));
        assert_eq!(speakers, untouched);
    }

    #[test]
    fn an_earlier_name_that_does_not_read_never_costs_the_typed_one() {
        for earlier in [
            serde_json::json!("Priya"),
            serde_json::json!({"name": "You", "from": "call_app"}),
            serde_json::json!({"name": "Priya", "from": "user"}),
            serde_json::json!({"name": "Priya"}),
        ] {
            let read: Speakers = serde_json::from_value(serde_json::json!([
                {"id": "s1", "name": "Ana", "from": "user", "earlier": earlier},
            ]))
            .unwrap();
            assert_eq!(read.0[0].name, name("Ana"));
            assert_eq!(read.0[0].earlier, None);
        }
        // Only a typed name covers another.
        let read: Speakers = serde_json::from_value(serde_json::json!([
            {"id": "s1", "name": "Ana", "from": "call_app",
             "earlier": {"name": "Priya", "from": "call_app"}},
        ]))
        .unwrap();
        assert_eq!(read.0[0].earlier, None);
    }
}
