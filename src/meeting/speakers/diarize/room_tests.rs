//! Separating the people one microphone heard.

use std::fs;
use std::path::Path;

use super::super::Speakers;
use super::super::in_person::{self, in_one_room};
use super::super::names::Named;
use super::budget_tests::FORCED_BUDGET;
use super::tests::{
    AudioSpan, VOICE_1, VOICE_2, VOICE_3, base_manifest, span, sys, temp_folder,
    write_synthetic_onnx, write_system_wav,
};
use super::{CUT_SHORT_WARNING, DIARIZER_VERSION, FinalPass, diarize_room};
use crate::meeting::{MeetingManifest, MeetingSource, TranscriptEntry};

fn mic(start_ms: u64, end_ms: u64) -> TranscriptEntry {
    TranscriptEntry::new(
        MeetingSource::Microphone,
        start_ms,
        end_ms,
        "From the room.",
    )
}

/// `rounds` turns of 2.6 s from each of `voices`, one after another, and when
/// the last one ends.
fn turns(voices: &[u32], rounds: u64) -> (Vec<AudioSpan>, Vec<TranscriptEntry>, u64) {
    let (mut spans, mut entries, mut cursor) = (Vec::new(), Vec::new(), 1_000);
    for _ in 0..rounds {
        for &voice in voices {
            spans.push(span(cursor, cursor + 2_600, voice));
            entries.push(mic(cursor, cursor + 2_600));
            cursor += 3_400;
        }
    }
    (spans, entries, cursor)
}

fn separate(directory: &Path, entries: &[TranscriptEntry]) -> (Named, FinalPass) {
    let model = directory.join("model.onnx");
    write_synthetic_onnx(&model);
    diarize_room(directory, "room", entries.to_vec(), &[], Some(&model))
}

/// What each line is numbered, if at all.
fn voices(named: &Named) -> Vec<Option<u32>> {
    let number = |entry: &TranscriptEntry| {
        let row = named.speakers.find(entry.speaker.as_ref()?)?;
        Some(row.voice.as_ref()?.number())
    };
    named.entries.iter().map(number).collect()
}

#[test]
fn people_around_one_microphone_are_numbered_in_the_order_they_speak() {
    let dir = temp_folder("room");
    let (spans, entries, end) = turns(&[VOICE_2, VOICE_1, VOICE_3], 4);
    write_system_wav(&dir.join("microphone.wav"), end, &spans);
    let (named, pass) = separate(&dir, &entries);
    assert_eq!(pass, FinalPass::Finished);
    assert_eq!(voices(&named), [Some(1), Some(2), Some(3)].repeat(4));
    let tracks = named.entries.iter().map(|entry| entry.source);
    assert!(tracks.eq(entries.iter().map(|entry| entry.source)));
    fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn a_line_split_between_two_people_stays_on_the_microphone() {
    let dir = temp_folder("room-split");
    let (mut spans, mut entries, end) = turns(&[VOICE_1, VOICE_2], 4);
    spans.push(span(end, end + 2_500, VOICE_1));
    spans.push(span(end + 2_500, end + 5_000, VOICE_2));
    entries.push(TranscriptEntry::new(
        MeetingSource::Microphone,
        end,
        end + 5_000,
        "Shall we start with the budget? Yes, I have the numbers here.",
    ));
    write_system_wav(&dir.join("microphone.wav"), end + 6_000, &spans);
    let (named, _) = separate(&dir, &entries);
    assert_eq!(named.entries.len(), entries.len() + 1);
    assert_eq!(voices(&named)[8..], [Some(1), Some(2)]);
    let on_microphone = |entry: &TranscriptEntry| entry.source == MeetingSource::Microphone;
    assert!(named.entries.iter().all(on_microphone));
    fs::remove_dir_all(&dir).unwrap();
}

/// A video played aloud reaches the microphone too. Its voice is nobody in
/// the room, and its own lines keep their track.
#[test]
fn no_voice_is_learned_while_the_computer_plays_sound() {
    let dir = temp_folder("room-video");
    let (spans, mut entries, end) = turns(&[VOICE_1, VOICE_2], 4);
    write_system_wav(&dir.join("microphone.wav"), end, &spans);
    let second = entries.iter().skip(1).step_by(2);
    let video = second.map(|line| sys(line.start_ms, line.end_ms, "From a video."));
    entries.extend(video.collect::<Vec<_>>());
    entries.sort_by_key(|entry| entry.start_ms);
    let (named, _) = separate(&dir, &entries);
    assert!(named.speakers == Speakers::default());
    assert!(named.entries == entries);
    fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn one_voice_or_no_recording_leaves_the_lines_alone() {
    let dir = temp_folder("room-alone");
    let (spans, entries, end) = turns(&[VOICE_1], 8);
    let (named, pass) = separate(&dir, &entries);
    assert_eq!(pass, FinalPass::Unavailable);
    assert!(named.entries == entries);
    write_system_wav(&dir.join("microphone.wav"), end, &spans);
    let (named, pass) = separate(&dir, &entries);
    assert_eq!(pass, FinalPass::Finished);
    assert!(named.entries == entries && named.speakers.is_empty());
    fs::remove_dir_all(&dir).unwrap();
}

/// The final pass with the lab on or off, and what readers then see each of
/// its lines called.
fn finish(
    directory: &Path,
    manifest: &mut MeetingManifest,
    entries: &[TranscriptEntry],
    lab_on: bool,
) -> Option<Vec<String>> {
    let model = directory.join("model.onnx");
    write_synthetic_onnx(&model);
    let entries = in_person::separate(directory, manifest, entries, &[], lab_on, Some(&model))?;
    let labels = manifest.labels();
    Some(
        entries
            .iter()
            .map(|line| labels.of(line).to_string())
            .collect(),
    )
}

#[test]
fn a_meeting_in_one_room_is_recorded_as_one_and_numbers_everyone() {
    let dir = temp_folder("room-finish");
    let (spans, mut entries, end) = turns(&[VOICE_1, VOICE_2], 4);
    entries.push(mic(end, end + 400));
    write_system_wav(&dir.join("microphone.wav"), end + 1_000, &spans);
    let mut manifest = base_manifest(false);
    let labels = finish(&dir, &mut manifest, &entries, true).unwrap();
    assert_eq!(labels[..8], ["Speaker 1", "Speaker 2"].repeat(4));
    assert_eq!(labels[8], "Speaker", "unsure is never the person recording");
    assert!(manifest.in_person && manifest.warnings.is_empty());
    assert_eq!(manifest.diarizer_version, Some(DIARIZER_VERSION));
    fs::remove_dir_all(&dir).unwrap();
}

/// What a re-transcription starts from was in one room; the new transcript is
/// one only when it says so itself.
#[test]
fn one_voice_a_call_or_the_lab_off_is_no_meeting_in_one_room() {
    let dir = temp_folder("room-not");
    let (spans, entries, end) = turns(&[VOICE_1, VOICE_2], 4);
    let wav = dir.join("microphone.wav");
    write_system_wav(&wav, end, &spans);
    let room = MeetingManifest {
        in_person: true,
        ..base_manifest(false)
    };
    let unchanged = |mut manifest: MeetingManifest, entries: &[TranscriptEntry], lab_on| {
        assert!(finish(&dir, &mut manifest, entries, lab_on).is_none());
        assert!(!manifest.in_person && manifest.speakers.is_empty());
        assert!(manifest.diarizer_version.is_none() && manifest.warnings.is_empty());
    };
    unchanged(room.clone(), &entries, false);
    let call = MeetingManifest {
        app: Some("Zoom".into()),
        ..room.clone()
    };
    unchanged(call, &entries, true);
    let (spans, entries, end) = turns(&[VOICE_1], 8);
    write_system_wav(&wav, end, &spans);
    unchanged(room, &entries, true);
    fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn a_room_cut_short_warns_like_a_call() {
    let dir = temp_folder("room-budget");
    let (spans, entries, end) = turns(&[VOICE_1, VOICE_2], 4);
    write_system_wav(&dir.join("microphone.wav"), end, &spans);
    let mut manifest = base_manifest(false);
    FORCED_BUDGET.set(Some(std::time::Duration::ZERO));
    let labels = finish(&dir, &mut manifest, &entries, true);
    FORCED_BUDGET.set(None);
    assert!(labels.is_none());
    assert_eq!(manifest.warnings, [CUT_SHORT_WARNING]);
    fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn a_recording_is_in_one_room_without_a_call_app_or_much_from_the_computer() {
    let recorded = base_manifest(false);
    let with_system = |ms: u64| {
        let mut entries = vec![mic(0, 95_000)];
        entries.extend((ms > 0).then(|| sys(20_000, 20_000 + ms, "From a video.")));
        entries
    };
    assert!(in_one_room(&recorded, &with_system(0)));
    assert!(in_one_room(&recorded, &with_system(5_000)), "5% is allowed");
    assert!(!in_one_room(&recorded, &with_system(5_001)));
    let mut blank = with_system(0);
    blank.push(sys(0, 95_000, "  "));
    assert!(in_one_room(&recorded, &blank), "a blank line is no speech");

    assert!(!in_one_room(&base_manifest(true), &with_system(0)));
    let call = MeetingManifest {
        app: Some("Zoom".into()),
        ..recorded.clone()
    };
    assert!(!in_one_room(&call, &with_system(0)));
    assert!(!in_one_room(&recorded, &[]), "nobody spoke");
}
