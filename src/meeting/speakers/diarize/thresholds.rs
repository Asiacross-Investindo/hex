//! How alike voices must sound before the diarizer says who spoke.

/// The limits that differ between a call and a room. The rest are shared.
#[derive(Clone, Copy)]
pub(super) struct Thresholds {
    /// Least similarity between the halves of a window that may seed a voice.
    pub(super) half_cosine: f32,
    /// Two groups may be one voice when they are less than this many times as
    /// far apart as their own members are.
    pub(super) ambiguous_spread: f32,
    /// How far the best voice must lead for a line under 1.2 s.
    pub(super) medium_lead: Lead,
    /// How far it must lead for a longer line.
    pub(super) long_lead: Lead,
}

/// Least lead of the best voice over the next one.
#[derive(Clone, Copy)]
pub(super) struct Lead {
    /// Once what every voice in the recording shares is taken out.
    pub(super) debiased: f32,
    pub(super) raw: f32,
}

impl Thresholds {
    /// A call's remote track: clean speech, each voice from its own microphone.
    pub(super) const CALL: Self = Self {
        half_cosine: 0.60,
        ambiguous_spread: 2.0,
        medium_lead: Lead {
            debiased: 0.06,
            raw: 0.05,
        },
        long_lead: Lead {
            debiased: 0.04,
            raw: 0.04,
        },
    };

    /// One microphone across a room. Distance makes one person sound less like
    /// themselves from moment to moment, so fewer windows pass as one voice
    /// and groups sit closer together, while a line needs a clearer lead to be
    /// anyone's. Chosen on two public meetings; what they score is in
    /// `docs/specs/meeting-speakers.md` (Stage 0).
    pub(super) const ROOM: Self = Self {
        half_cosine: 0.40,
        ambiguous_spread: 1.5,
        medium_lead: Lead {
            debiased: 0.16,
            raw: 0.16,
        },
        long_lead: Lead {
            debiased: 0.16,
            raw: 0.16,
        },
    };
}

impl Default for Thresholds {
    fn default() -> Self {
        Self::CALL
    }
}
