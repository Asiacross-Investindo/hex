//! A meeting whose speakers the user named, two of them as one person, read
//! through every command and MCP tool an agent has.

use clap::Parser;

use super::*;
use crate::control::cli::ControlCli;
use crate::meeting::query::TranscriptQuery;
use crate::meeting::speaker_names::tests::Call;

const NOW: u64 = 1_792_700_000_000;

#[derive(Parser)]
struct Cli {
    #[command(subcommand)]
    command: Option<ControlCli>,
}

/// What `hex meetings …` prints for `call`.
fn hex(call: &Call, arguments: &[&str]) -> String {
    let arguments = ["hex", "meetings"].iter().chain(arguments);
    let Some(ControlCli::Meetings { command, .. }) =
        Cli::try_parse_from(arguments).unwrap().command
    else {
        panic!("a meetings command");
    };
    let mut out = Vec::new();
    meetings_to(&call.root, &command, NOW, false, &mut out).unwrap();
    String::from_utf8(out).unwrap()
}

#[test]
fn every_output_reads_the_typed_names_and_the_joined_speaker_once() {
    let call = Call::named("outputs");
    let id = call.id();
    let library = Library::new(&call.base);

    let markdown = hex(&call, &["show", &id]);
    let transcript = library
        .transcript(
            &TranscriptQuery {
                meeting_id: id.clone(),
                start: None,
                end: None,
                speaker: None,
                max_chars: 20_000,
                cursor: None,
            },
            NOW,
        )
        .unwrap();
    let srt = hex(&call, &["show", &id, "--srt"]);
    let vtt = hex(&call, &["show", &id, "--vtt"]);
    let [folder, exported] = call.files();
    for (output, said) in [
        (&markdown, "**Priya** · 00:20\nGreat. Hello."),
        (&markdown, "**Ben** · 00:01\nShall we start?"),
        (&exported, "**Priya** · 00:20\nGreat. Hello."),
        (&exported, "**Ana Ruiz** · 00:05\nYes."),
        (&transcript, "] Priya: Great. Hello."),
        (&transcript, "] Ben: Shall we start?"),
        (&folder, "**00:22 Priya**  Hello."),
        (&srt, "\nPriya: Hello.\n"),
        (&srt, "\nBen: Shall we start?\n"),
        (&vtt, "\n<v Priya>Hello.\n"),
        (&vtt, "\n<v Ana Ruiz>Yes.\n"),
    ] {
        assert!(output.contains(said), "{said}\n{output}");
    }
    for output in [&markdown, &exported, &transcript, &folder, &srt, &vtt] {
        for earlier in ["Speaker 1", "Speaker 2", "iPhone", "priya", "You"] {
            assert!(!output.contains(earlier), "{earlier}\n{output}");
        }
    }

    let found = hex(&call, &["search", "migration"]);
    assert!(found.contains("Ana Ruiz"), "{found}");
    let listed = hex(&call, &["list"]);
    let participants = "participants: Them, Ana Ruiz, Priya, Ben";
    assert!(listed.contains(participants), "{listed}");
}

#[test]
fn json_lists_a_joined_speaker_once_and_points_each_line_at_a_listed_one() {
    let call = Call::named("json");
    let json = |arguments: &[&str]| -> serde_json::Value {
        serde_json::from_str(&hex(&call, arguments)).unwrap()
    };
    let shown = json(&["show", &call.id(), "--json"]);
    assert_eq!(shown["version"], 1);
    assert_eq!(
        shown["meeting"]["speakers"],
        serde_json::json!([
            {"id": "s1", "name": "Ana Ruiz", "voice": 1, "from": "user"},
            {"id": "s2", "name": "Priya", "voice": 2, "from": "user"},
            {"id": "s4", "name": "Ben", "from": "user", "track": "microphone"},
        ])
    );
    let entries = shown["entries"].as_array().unwrap();
    let said = entries.iter().map(|entry| &entry["speaker"]);
    assert_eq!(said.collect::<Vec<_>>(), ["s4", "s1", "s1", "s2", "s2"]);
    let sources = entries.iter().map(|entry| &entry["source"]);
    assert_eq!(
        sources.collect::<Vec<_>>(),
        ["microphone", "system", "system", "system", "system"]
    );
    let found = json(&["search", "migration", "--json"]);
    assert_eq!(found["hits"][0]["speaker"], "Ana Ruiz");
}

#[test]
fn no_output_credits_a_line_in_the_room_to_the_user_or_to_someone_remote() {
    let call = Call::in_person("room-outputs");
    let id = call.id();
    let show = |format: &[&str]| hex(&call, &[&["show", &id], format].concat());
    let [folder, exported] = call.files();
    for (output, sure, unsure) in [
        (show(&[]), "**Speaker 2** · 00:05", "**Speaker** · 00:09"),
        (exported, "**Speaker 2** · 00:05", "**Speaker** · 00:09"),
        (folder, "**00:05 Speaker 2**", "**00:09 Speaker**"),
        (show(&["--srt"]), "\nSpeaker 2: The", "\nSpeaker: Agreed."),
        (show(&["--vtt"]), "<v Speaker 2>The", "<v Speaker>Agreed."),
    ] {
        assert!(output.contains(sure) && output.contains(unsure), "{output}");
        assert!(
            !output.contains("You") && !output.contains("Them"),
            "{output}"
        );
    }
    let listed = hex(&call, &["list"]);
    let participants = "participants: Speaker, Speaker 1, Speaker 2";
    assert!(listed.contains(participants), "{listed}");

    // A line with no `speaker` is someone in the room, which `source` alone
    // doesn't say.
    let json: serde_json::Value = serde_json::from_str(&show(&["--json"])).unwrap();
    assert_eq!(json["meeting"]["in_person"], true);
    assert_eq!(json["entries"][1]["speaker"], "s2");
    assert_eq!(json["entries"][1]["source"], "microphone");
    assert_eq!(json["entries"][2].get("speaker"), None);
    let online = Call::named("online-json");
    let online = hex(&online, &["show", &online.id(), "--json"]);
    assert!(!online.contains("in_person"), "{online}");
}
