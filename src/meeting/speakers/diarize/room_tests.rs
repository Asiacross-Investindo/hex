//! Separating the people one microphone heard.

use std::fs;
use std::path::Path;

use super::super::Speakers;
use super::super::names::Named;
use super::tests::{
    AudioSpan, VOICE_1, VOICE_2, VOICE_3, span, sys, temp_folder, write_synthetic_onnx,
    write_system_wav,
};
use super::{FinalPass, diarize_room};
use crate::meeting::{MeetingSource, TranscriptEntry};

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
