//! Opt-in measurement of the final diarization pass on one room microphone.
//! Recordings and who spoke when are private and stay outside the repository:
//!
//! ```sh
//! HEX_APPLICATION_SUPPORT_DIR=<scratch folder whose `models` links to installed models> \
//!   HEX_ROOM_WAV=<meeting>/microphone.wav HEX_ROOM_TRUTH=<labels.txt> \
//!   HEX_ROOM_SELECTION='{"model":"whisper_large_v3_turbo","language":"auto"}' \
//!   cargo test --release --bin hex room_replay -- --ignored --nocapture
//! ```
//!
//! Use `--release`: the pass has a wall-clock budget, which a debug build
//! outlasts. `labels.txt` has one turn per line, `start end speaker` with times
//! in seconds from the start of that WAV, as Audacity exports a label track.
//!
//! A copy in a temporary folder is transcribed as the microphone, which raises
//! quiet speech as a meeting does, then handed to the diarizer as the system
//! track, the only one it reads. The recording's own folder is only ever read.
//! It prints counts and shares, never a name or any text.
//!
//! Shares are of the time anyone speaks. A line names one person, so while
//! people talk over each other, naming any of them is right.

use std::fs;
use std::path::{Path, PathBuf};
use std::time::Instant;

use super::super::model::CAMPPLUS;
use super::super::naming::name_transcript_with;
use super::CUT_SHORT_WARNING;
use super::resegment::MIN_CLUSTER_SPEECH_MS;
use super::tests::{base_manifest, temp_folder};
use crate::meeting::transcript::transcribe_timed;
use crate::meeting::{MeetingSource, TrackManifest, set_owner_only};
use crate::transcription::models::{TranscriptionSelection, models_dir};

const FRAME_MS: u64 = 10;
/// Speech of a second person that makes a line hold several people.
const SHARED_LINE_MS: u64 = 500;
/// People are bits of a mask, and every set of them is tried.
const MAX_PEOPLE: usize = 12;

struct Turn {
    start_ms: u64,
    end_ms: u64,
    person: usize,
}

struct Truth {
    turns: Vec<Turn>,
    people: usize,
}

impl Truth {
    /// Reads an Audacity label track. Errors give the line, never its text.
    fn parse(text: &str) -> Result<Self, String> {
        let mut names: Vec<String> = Vec::new();
        let mut turns = Vec::new();
        for (index, line) in text.lines().enumerate() {
            let line = line.trim();
            // Audacity writes a label's frequency range on a `\` line below it.
            if line.is_empty() || line.starts_with('\\') {
                continue;
            }
            let (start_ms, end_ms, name) =
                turn(line).ok_or_else(|| format!("line {} is not a turn", index + 1))?;
            let person = names
                .iter()
                .position(|known| known == name)
                .unwrap_or_else(|| {
                    names.push(name.to_owned());
                    names.len() - 1
                });
            turns.push(Turn {
                start_ms,
                end_ms,
                person,
            });
        }
        if names.is_empty() || names.len() > MAX_PEOPLE {
            return Err(format!("expected 1 to {MAX_PEOPLE} people"));
        }
        Ok(Self {
            turns,
            people: names.len(),
        })
    }
}

/// Splits `start end speaker`; a speaker's name may hold spaces.
fn turn(line: &str) -> Option<(u64, u64, &str)> {
    let (start, rest) = line.split_once(char::is_whitespace)?;
    let (end, name) = rest.trim_start().split_once(char::is_whitespace)?;
    let ms = |seconds: &str| {
        let seconds: f64 = seconds.parse().ok()?;
        (seconds.is_finite() && seconds >= 0.0).then_some((seconds * 1_000.0).round() as u64)
    };
    let (start, end, name) = (ms(start)?, ms(end)?, name.trim());
    (end >= start && !name.is_empty()).then_some((start, end, name))
}

/// A transcript line and the voice it was given, if any.
struct Line {
    start_ms: u64,
    end_ms: u64,
    voice: Option<usize>,
}

#[derive(Debug, Default, Eq, PartialEq)]
struct Score {
    speech_ms: u64,
    /// Two or more people at once.
    overlap_ms: u64,
    right_ms: u64,
    wrong_ms: u64,
    /// In a line without a voice.
    unsure_ms: u64,
    /// Outside every line, so the diarizer never saw it.
    unheard_ms: u64,
    /// Right if each of these lines had its main speaker: what no clustering
    /// can beat without cutting lines differently.
    ceiling_ms: u64,
    /// People with enough speech to get a number.
    people: usize,
    voices: usize,
    /// Voices that are nobody new: a second number for one person.
    extra: usize,
    /// Counted people no voice mainly stands for.
    missing: usize,
    lines: usize,
    shared_lines: usize,
}

impl Score {
    fn of(truth: &Truth, lines: &[Line], voices: usize) -> Self {
        let end_ms = truth
            .turns
            .iter()
            .map(|turn| turn.end_ms)
            .max()
            .unwrap_or(0);
        let mut talking = vec![0_u16; end_ms.div_ceil(FRAME_MS) as usize];
        for turn in &truth.turns {
            for frame in &mut talking[frames(turn.start_ms, turn.end_ms, end_ms)] {
                *frame |= 1 << turn.person;
            }
        }
        let mut line_at = vec![None; talking.len()];
        for (index, line) in lines.iter().enumerate() {
            line_at[frames(line.start_ms, line.end_ms, end_ms)].fill(Some(index));
        }

        let mut score = Self {
            voices,
            lines: lines.len(),
            ..Self::default()
        };
        let mut by_person = vec![0; truth.people];
        let mut by_line = vec![vec![0; truth.people]; lines.len()];
        let mut by_voice = vec![vec![0; truth.people]; voices];
        let mut voiced_ms = 0;
        for (&mask, &line) in talking.iter().zip(&line_at) {
            if mask == 0 {
                continue;
            }
            score.speech_ms += FRAME_MS;
            score.overlap_ms += FRAME_MS * u64::from(mask.count_ones() > 1);
            let voice = line.and_then(|line: usize| lines[line].voice);
            match (line, voice) {
                (None, _) => score.unheard_ms += FRAME_MS,
                (_, None) => score.unsure_ms += FRAME_MS,
                _ => voiced_ms += FRAME_MS,
            }
            for person in (0..truth.people).filter(|person| mask & (1 << person) != 0) {
                by_person[person] += FRAME_MS;
                if let Some(line) = line {
                    by_line[line][person] += FRAME_MS;
                }
                if let Some(voice) = voice {
                    by_voice[voice][person] += FRAME_MS;
                }
            }
        }

        let (right_ms, people_of) = best_match(&by_voice, truth.people);
        score.right_ms = right_ms;
        score.wrong_ms = voiced_ms - right_ms;
        for heard in &by_line {
            score.ceiling_ms += heard.iter().max().copied().unwrap_or(0);
            let several = heard.iter().filter(|&&ms| ms >= SHARED_LINE_MS).count() > 1;
            score.shared_lines += usize::from(several);
        }
        // A leftover voice can be matched on a stray moment, so it stands for
        // someone only if that is who it mostly heard.
        let stands_for: Vec<usize> = people_of
            .iter()
            .zip(&by_voice)
            .filter_map(|(person, heard)| {
                person.filter(|&person| {
                    heard[person] > 0 && heard.iter().max() == Some(&heard[person])
                })
            })
            .collect();
        let counted = |person: &usize| by_person[*person] >= MIN_CLUSTER_SPEECH_MS;
        score.people = (0..truth.people).filter(counted).count();
        score.extra = voices - stands_for.len();
        score.missing = (0..truth.people)
            .filter(counted)
            .filter(|person| !stands_for.contains(person))
            .count();
        score
    }

    fn share(&self, ms: u64) -> f64 {
        of(ms, self.speech_ms)
    }

    /// The accuracy bar in `docs/specs/meeting-speakers.md` (S0.3).
    fn passes(&self) -> bool {
        self.share(self.right_ms) >= 80.0
            && self.share(self.wrong_ms) <= 5.0
            && self.extra + self.missing <= 1
    }

    fn report(&self) -> String {
        format!(
            "{}: right {:.1}%, wrong {:.1}%, unknown {:.1}% ({:.1}% in unsure lines, {:.1}% in no line)\n\
             of the speech in lines: right {:.1}%, wrong {:.1}%\n\
             people {}, voices {}, extra {}, missing {}\n\
             lines {}, holding several people {}; best possible with these lines {:.1}%\n\
             speech {} s, {:.1}% of it overlapping",
            if self.passes() { "PASS" } else { "FAIL" },
            self.share(self.right_ms),
            self.share(self.wrong_ms),
            self.share(self.unsure_ms + self.unheard_ms),
            self.share(self.unsure_ms),
            self.share(self.unheard_ms),
            of(self.right_ms, self.speech_ms - self.unheard_ms),
            of(self.wrong_ms, self.speech_ms - self.unheard_ms),
            self.people,
            self.voices,
            self.extra,
            self.missing,
            self.lines,
            self.shared_lines,
            self.share(self.ceiling_ms),
            self.speech_ms / 1_000,
            self.share(self.overlap_ms),
        )
    }
}

fn of(part_ms: u64, whole_ms: u64) -> f64 {
    part_ms as f64 * 100.0 / whole_ms.max(1) as f64
}

fn frames(start_ms: u64, end_ms: u64, limit_ms: u64) -> std::ops::Range<usize> {
    let frame = |ms: u64| (ms.min(limit_ms) / FRAME_MS) as usize;
    frame(start_ms)..frame(end_ms).max(frame(start_ms))
}

/// Gives each voice at most one person, and each person at most one voice, so
/// the most time is right. `shared[voice][person]` is their time together.
fn best_match(shared: &[Vec<u64>], people: usize) -> (u64, Vec<Option<usize>>) {
    // The best total and choices for each set of people already taken.
    let mut best: Vec<Option<(u64, Vec<Option<usize>>)>> = vec![None; 1 << people];
    best[0] = Some((0, Vec::new()));
    for row in shared {
        let mut next = vec![None; best.len()];
        for (taken, state) in best.iter().enumerate() {
            let Some((total, choices)) = state else {
                continue;
            };
            let free = (0..people).filter(|person| taken & (1 << person) == 0);
            for person in free.map(Some).chain([None]) {
                let slot: &mut Option<(u64, Vec<Option<usize>>)> =
                    &mut next[person.map_or(taken, |person| taken | (1 << person))];
                let total = total + person.map_or(0, |person| row[person]);
                if slot.as_ref().is_none_or(|(known, _)| total > *known) {
                    let mut choices = choices.clone();
                    choices.push(person);
                    *slot = Some((total, choices));
                }
            }
        }
        best = next;
    }
    best.into_iter()
        .flatten()
        .max_by_key(|(total, _)| *total)
        .unwrap_or_default()
}

/// A private folder, removed even when the replay fails.
struct Scratch(PathBuf);

impl Scratch {
    fn new() -> Self {
        let scratch = Self(temp_folder("room-replay"));
        set_owner_only(&scratch.0, true).unwrap();
        scratch
    }
}

impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

/// Transcribes `wav` as a microphone and separates it as a call's system track,
/// returning its lines, the number of voices, and whether it ran out of time.
fn replay(wav: &Path, selection: &TranscriptionSelection) -> (Vec<Line>, usize, bool) {
    let scratch = Scratch::new();
    let track = |file: &str| scratch.0.join(file);
    fs::copy(wav, track("microphone.wav")).unwrap();
    let mut manifest = base_manifest(false);
    manifest.microphone.samples = hound::WavReader::open(wav).unwrap().duration().into();
    manifest.system = TrackManifest::default();
    let mut heard = transcribe_timed(&scratch.0, &manifest, selection, None).unwrap();
    fs::rename(track("microphone.wav"), track("system.wav")).unwrap();
    for entry in &mut heard.entries {
        entry.source = MeetingSource::System;
    }
    let model = CAMPPLUS.verified_path(&models_dir().unwrap().join("speakers"));
    assert!(model.is_file(), "the voice model is not installed");
    let entries = name_transcript_with(
        &scratch.0,
        &mut manifest,
        heard.entries,
        &heard.words,
        false,
        true,
        Some(&model),
        None,
    );
    let voices = &manifest.speakers.0;
    let lines = entries
        .iter()
        .map(|entry| Line {
            start_ms: entry.start_ms,
            end_ms: entry.end_ms,
            voice: entry
                .speaker
                .as_ref()
                .and_then(|id| voices.iter().position(|voice| voice.id == *id)),
        })
        .collect();
    let cut_short = manifest
        .warnings
        .iter()
        .any(|warning| warning == CUT_SHORT_WARNING);
    (lines, voices.len(), cut_short)
}

#[test]
#[ignore = "requires HEX_APPLICATION_SUPPORT_DIR, HEX_ROOM_WAV and HEX_ROOM_TRUTH"]
fn room_replay() {
    let env = |name: &str| std::env::var(name).unwrap_or_else(|_| panic!("{name} is required"));
    env("HEX_APPLICATION_SUPPORT_DIR");
    let truth = Truth::parse(&fs::read_to_string(env("HEX_ROOM_TRUTH")).unwrap()).unwrap();
    let selection = std::env::var("HEX_ROOM_SELECTION").map_or_else(
        |_| TranscriptionSelection::default(),
        |json| serde_json::from_str(&json).unwrap(),
    );
    let started = Instant::now();
    let (lines, voices, cut_short) = replay(Path::new(&env("HEX_ROOM_WAV")), &selection);
    println!("{}", Score::of(&truth, &lines, voices).report());
    println!(
        "took {} s{}",
        started.elapsed().as_secs(),
        if cut_short { ", RAN OUT OF TIME" } else { "" }
    );
}

fn truth(turns: &[(u64, u64, usize)]) -> Truth {
    Truth {
        people: turns.iter().map(|turn| turn.2 + 1).max().unwrap(),
        turns: turns
            .iter()
            .map(|&(start_ms, end_ms, person)| Turn {
                start_ms,
                end_ms,
                person,
            })
            .collect(),
    }
}

fn line(start_ms: u64, end_ms: u64, voice: Option<usize>) -> Line {
    Line {
        start_ms,
        end_ms,
        voice,
    }
}

#[test]
fn a_perfect_transcript_passes_whatever_the_voices_are_numbered() {
    let truth = truth(&[(0, 10_000, 0), (10_000, 20_000, 1), (20_000, 30_000, 2)]);
    let lines = [
        line(0, 10_000, Some(2)),
        line(10_000, 20_000, Some(0)),
        line(20_000, 30_000, Some(1)),
    ];
    let score = Score::of(&truth, &lines, 3);
    assert_eq!((score.right_ms, score.wrong_ms), (30_000, 0));
    assert_eq!((score.people, score.extra, score.missing), (3, 0, 0));
    assert!(score.passes());
}

#[test]
fn wrong_unsure_and_unheard_time_are_told_apart() {
    let truth = truth(&[(0, 60_000, 0), (60_000, 100_000, 1)]);
    let lines = [
        line(0, 50_000, Some(0)),
        line(50_000, 55_000, None),
        // 55 to 60 s is in no line, and this line starts with the next person.
        line(60_000, 90_000, Some(1)),
        line(90_000, 100_000, Some(0)),
    ];
    let score = Score::of(&truth, &lines, 2);
    assert_eq!(score.right_ms, 80_000);
    assert_eq!(score.wrong_ms, 10_000);
    assert_eq!((score.unsure_ms, score.unheard_ms), (5_000, 5_000));
    assert_eq!(score.ceiling_ms, 95_000);
    assert!(!score.passes(), "a tenth is credited to the wrong person");
}

#[test]
fn a_split_person_is_wrong_time_and_an_extra_voice() {
    let truth = truth(&[(0, 30_000, 0), (30_000, 50_000, 1)]);
    let lines = [
        line(0, 20_000, Some(0)),
        line(20_000, 30_000, Some(1)),
        line(30_000, 50_000, Some(2)),
    ];
    let score = Score::of(&truth, &lines, 3);
    assert_eq!((score.right_ms, score.wrong_ms), (40_000, 10_000));
    assert_eq!((score.extra, score.missing), (1, 0));
}

#[test]
fn a_split_person_never_hides_a_missing_one() {
    // Voice 1 is the first person again, but catches a moment of the third.
    let truth = truth(&[(0, 30_000, 0), (30_000, 50_000, 1), (50_000, 60_000, 2)]);
    let lines = [
        line(0, 20_000, Some(0)),
        line(20_000, 30_000, Some(1)),
        line(30_000, 59_000, Some(2)),
        line(59_000, 60_000, Some(1)),
    ];
    let score = Score::of(&truth, &lines, 3);
    assert_eq!((score.people, score.voices), (3, 3));
    assert_eq!((score.extra, score.missing), (1, 1));
}

#[test]
fn the_best_overall_match_beats_taking_the_largest_pair_first() {
    let shared = vec![vec![10, 9], vec![9, 0]];
    assert_eq!(best_match(&shared, 2), (18, vec![Some(1), Some(0)]));
    assert_eq!(best_match(&[], 2), (0, vec![]));
}

#[test]
fn naming_either_person_talking_at_once_is_right() {
    let truth = truth(&[(0, 20_000, 0), (10_000, 30_000, 1)]);
    let lines = [line(0, 20_000, Some(0)), line(20_000, 30_000, Some(1))];
    let score = Score::of(&truth, &lines, 2);
    assert_eq!((score.speech_ms, score.overlap_ms), (30_000, 10_000));
    assert_eq!((score.right_ms, score.wrong_ms), (30_000, 0));
    assert_eq!(score.shared_lines, 1);
}

#[test]
fn someone_who_barely_spoke_is_not_a_missing_speaker() {
    let truth = truth(&[(0, 20_000, 0), (20_000, 40_000, 1), (40_000, 47_990, 2)]);
    let lines = [line(0, 20_000, Some(0)), line(20_000, 40_000, Some(1))];
    let score = Score::of(&truth, &lines, 2);
    assert_eq!((score.people, score.missing), (2, 0));
}

#[test]
fn an_audacity_label_track_is_read_and_a_bad_line_is_named_by_number_only() {
    let truth =
        Truth::parse("0.000000\t1.500000\tAda L\n\\\t100.0\t200.0\n\n1.5 2.25 Grace\n3 4 Ada L\n")
            .unwrap();
    let turns: Vec<_> = truth
        .turns
        .iter()
        .map(|turn| (turn.start_ms, turn.end_ms, turn.person))
        .collect();
    assert_eq!(turns, [(0, 1_500, 0), (1_500, 2_250, 1), (3_000, 4_000, 0)]);
    assert_eq!(truth.people, 2);
    for bad in ["0 1 Ada\n5 4 Ada", "0 1 Ada\n1 2", "0 1 Ada\nx 2 Ada"] {
        let error = Truth::parse(bad).err().unwrap();
        assert_eq!(error, "line 2 is not a turn");
    }
    assert!(Truth::parse("").is_err());
}
