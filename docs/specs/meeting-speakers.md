# Spec: In-person speakers and speaker names — V1

**Status:** Approved 2027-01-01. Stage 1 is built, behind Labs › Name speakers. Stage 2 is
built, behind Labs › In-person speakers, with its accuracy gate waived (see Stage 0). It has
not been tried on a real in-person meeting.

**Related issues:** #1137 (several people on one microphone), #4426 (name numbered
speakers), #4330 (merge two speakers), #4332 (rename from the command line).

## Objective

Someone records a meeting in a room with one microphone. When the recording ends,
Hex separates the voices into `Speaker 1`, `Speaker 2`, …. The person gives each one
a real name, and those names appear everywhere the meeting does, so the transcript
can be turned into minutes that say who said what.

Today every line from the microphone is `You`, and no speaker can be renamed.

Two capabilities share one speaker table and ship separately:

| Stage | Capability | Depends on |
|---|---|---|
| 0 | `accuracy-spike`: measure the existing voice model on room recordings | none |
| 1 | `speaker-names`: name and join speakers in any finished meeting | none |
| 2 | `in-person-speakers`: separate voices on the microphone track | 0 passing, 1 |

Stage 1 is useful without Stage 2. If Stage 0 fails, Stage 1 still ships and Stage 2
stops for a new decision.

### User stories

1. I record an in-person meeting and, when it finishes, see numbered speakers instead
   of `You` on every line. I am one of the numbers.
2. I open **Name speakers…**, type names, and save once.
3. One person was split in two. I give both the same name and they become one speaker.
4. My exported Markdown, copied transcript and summary use the names.
5. I name the other person in an online call the same way.

## Current behavior

- Labs › Speaker diarization separates voices on `system.wav` only. Each place that
  selects lines filters on `MeetingSource::System`
  (`src/meeting/speakers/diarize/{seeds,resegment,multiturn,fuse}.rs`).
- `Label::of_speaker` (`src/meeting/speakers.rs`) always calls the microphone `You`,
  "whatever a line claims".
- With fewer than two voices the diarizer abstains and leaves labels unchanged.
- A voice needs at least 8 s of speech to get a number (`MIN_CLUSTER_SPEECH_MS`), and
  a meeting has at most 12 (`MAX_CLUSTERS`).
- `NameSource::User` exists, but nothing writes it.
- An in-person recording has a digitally silent system track. Nine microphone-only
  Linux recordings were checked: each had a system peak of zero, no system lines, and
  no `app`.

## Requirements

### Stage 0: accuracy spike

- **S0.1** An ignored developer test runs the existing diarizer over a recording's
  microphone track and prints counts only. It ships no product behavior.
- **S0.2** Test data: at least two consented room recordings with 3 or more people, each
  10 minutes or longer, in the languages the meetings are really held in, plus a
  public far-field corpus whose license allows it. Recordings and ground truth stay
  out of the repository.
- **S0.3** Measured by speech time, before any joining:

  | Measure | Pass |
  |---|---|
  | Credited to the right person | at least 80% |
  | Credited to the wrong person | at most 5% |
  | Left unknown | the rest |
  | Extra or missing speakers, counting people with 8 s or more of speech | at most 1 |

- **S0.4** Thresholds may be tuned for the microphone track, but online results must not
  change. If tuning can't pass, stop and report. Another model is a new decision.

**Measured 2027-01-01, on public recordings only.** The gate is still open: it needs the
consented room recordings. Three AMI meetings (CC BY 4.0) of four people, one channel of
a table microphone array, transcribed with Whisper Large v3 Turbo:

  | As shipped | Right | Wrong | Unknown | Voices |
  |---|---|---|---|---|
  | ES2004a | 54.9% | 11.0% | 34.0% | 3 for 4 (1 extra, 2 missing) |
  | IS1009a | 16.2% | 2.2% | 81.6% | 2 for 4 (0 extra, 2 missing) |
  | TS3003a | 0.0% | 0.0% | 100.0% | 0 for 4 (0 extra, 4 missing) |

  | Microphone thresholds | Right | Wrong | Unknown | Voices |
  |---|---|---|---|---|
  | ES2004a | 69.4% | 7.0% | 23.6% | 5 for 4 (1 extra, 0 missing) |
  | IS1009a | 76.4% | 4.2% | 19.4% | 5 for 4 (1 extra, 0 missing) |
  | TS3003a | 64.7% | 10.3% | 25.0% | 3 for 4 (1 extra, 2 missing) |

- None passes. The thresholds were chosen on the first two meetings; the third was held
  out and does worst.
- They are: half-window similarity 0.40 (was 0.60), score margins 0.16 (was 0.04 to
  0.06), and "ambiguous" merges below 1.5 times the spread (was 2.0). Calls keep the
  old ones (`src/meeting/speakers/diarize/thresholds.rs`).
- The purity check is what fails first: 0.60 rejects most single-person room speech.
- The voice model alone, given windows of one person and told who the others were, picked
  the right person for 92%, 94% and 72% of them. TS3003a may be beyond this model.
- The speech model matters as much. Parakeet Unified put only 50 to 64% of the speech in
  any line, so 80% was out of reach whatever the diarizer did. Whisper put 95% in lines,
  where perfect labels would score about 93%.
- "Right" counts naming any one of the people talking at once.

To repeat it, see `src/meeting/speakers/diarize/room_replay_tests.rs`.

**Gate waived 2027-01-01.** Stage 2 goes ahead as an experimental lab, off by default, with
the microphone thresholds above, although no recording passed S0.3 and no consented room
recording has been measured. Expect about a quarter to a third of the speech to be unknown
or credited to the wrong person. Success criterion 1 stays unmet until S0.3 passes.

### Stage 1: speaker names

- **N1** A finished meeting's menu has **Name speakers…**, behind a new lab, *Name
  speakers*, off by default, on macOS, Windows and Linux.
- **N2** The editor has one row per speaker: the current label, a name field, and a
  sample line with its time so the person can tell who it is. Save applies every name at
  once; Cancel changes nothing.
- **N3** A label can be named when it stands for one person:
  - numbered voices and names from a call app;
  - `You` in an online meeting;
  - `Them` in a meeting where no remote speakers were separated, such as a one-to-one
    call.

  Once speakers are separated, a leftover `Them` or `Speaker` line means "not sure
  who", so it can't be named.
- **N4** Names go through `SpeakerName::parse`. A rejected name (`You`, `Speaker 3`, or one
  with nothing visible) shows why, and Save stays disabled.
- **N5** Two rows are one speaker when their cleaned names match, ignoring case, and the
  person typed at least one of them. Two call-app participants who happen to share a
  name stay separate. Joining is worked out when the table is read: both rows stay on
  disk, so changing one name separates them again.
- **N6** Clearing a name restores the earlier label: the number, the call app's name,
  `You` or `Them`.
- **N7** Saved names appear in the Meetings pane, copied text, search, exported Markdown,
  the folder's `transcript.md`, `hex meetings show` (Markdown, JSON, SRT, VTT) and MCP.
  A joined speaker is listed once, and their neighboring lines read as one turn.
- **N8** If a summary exists, Save regenerates it once with the new names, using the
  writer the person already chose. If no writer is available or it fails, the old
  summary stays, marked as written before the names changed, with **Regenerate
  summary** beside it. A title the person typed is never replaced.
- **N9** An exported file is rewritten only if Hex still owns it (`export_sha256`). If the
  person edited or deleted it, Hex leaves it alone and says so after Save.
- **N10** Transcribing a meeting again starts over without names, because numbers can land
  on different people. Restoring the previous transcript restores its names.
- **N11** Saving is refused while the meeting records, transcribes or writes notes, and if
  the transcript changed while the editor was open.

### Stage 2: in-person speakers

- **P1** New lab, *In-person speakers*, off by default, on every OS. It downloads the same
  model as Speaker diarization and works whether or not that lab is on.
- **P2** A recording is in-person when **all** of these hold at the final pass:
  - it isn't imported;
  - no call app was detected (`app` is empty);
  - system-track speech is at most 5% of all speech, so a short video or a
    notification doesn't disable it.
- **P3** Separation runs once, in the final pass. While recording, lines still say `You`.
- **P4** With two or more voices, the manifest records the meeting as in-person, and
  microphone lines take their voice's number. The local user gets a number like anyone
  else.
- **P5** In such a meeting, a line Hex isn't sure about is `Speaker`, never `You`. `You`
  would credit it to the person recording.
- **P6** With one voice, nothing changes: the lines stay `You`.
- **P7** Summary and title prompts for an in-person meeting don't describe `You` as the
  person recording or `Them` as everyone else.
- **P8** The pass keeps the existing time budget (a quarter of the recording, at most
  15 minutes), worked out from microphone speech, and the existing warning when it
  runs out.
- **P9** Turning the lab off never changes finished meetings.

## Design decisions

| Decision | Reason |
|---|---|
| The speaker table is the authority; lines are never rewritten to rename | One small atomic write, reversible, and the recorded transcript stays as it was. |
| Add a third kind of track labels for in-person meetings | `Labels` already owns this rule. Online meetings keep "the microphone is always `You`". |
| Give the diarizer a track parameter instead of copying it | One set of clustering rules to maintain and test. |
| Manifest additions are optional and omitted when unused | Older manifests load unchanged. |
| `entries[].source` stays `microphone` for in-person lines | It is true. Readers should use `speaker`; `docs/transcript-cli.md` says so. |
| Reuse the write path from #4426, leave out name suggestions | That branch already handles the claim, stale-transcript check, owned-export rewrite and editor. It needs rebasing, and lacks joining, `You`/`Them`, and summary refresh. Credit its author. |

Every caller of `Labels::by_track` for a saved meeting must move to
`MeetingManifest::labels()`, or in-person meetings will still say `You` there: the
folder's `transcript.md` and the debug `show` (`src/meeting.rs`), the summary prompt
(`src/meeting/notes.rs`) and subtitles (`src/control/transcript_cli.rs`). Imported
meetings currently say `Them` in those places, so confirm that change is wanted
before making it. `Label::heard_on` and the pane's `mine` flag also equate the
microphone with `You`.

## Tech stack

Rust, as pinned by the repository. Existing CAM++ ONNX model
(`src/meeting/speakers/model.rs`) and pure-Rust inference. Rune and `rune-kit` for
the editor. No new dependencies.

## Commands

```sh
scripts/check meeting::speakers         # diarizer, labels, names
scripts/check meeting                   # all meeting logic
scripts/check labs control::settings every_lab_card_string_has_every_language
HEX_UPDATE_LABS_JSON=1 scripts/check labs::web
scripts/check rune_ui                   # pane, goldens, accessibility
scripts/check                           # everything, before a PR
cargo clippy --locked --bin hex -- -D warnings
(cd site && bun test)                   # after lab changes
```

## Project structure

```text
src/meeting/speakers.rs            label rule, in-person tracks, joining
src/meeting/speakers/diarize/      track parameter; microphone thresholds if needed
src/meeting/speakers/naming.rs     decides in-person, runs the final pass
src/meeting/speaker_names.rs       new: editor snapshot and save
src/meeting/retranscribe.rs        carries the new manifest fields through restore
src/rune_ui/meetings/speaker_names.rs   new: editor
src/labs/, src/app_settings/labs.rs, src/control/settings/   two labs and their keys
src/desktop/i18n/                  strings in every language
docs/transcript-cli.md, skills/hex/SKILL.md, src/meeting/mcp.rs   reader-facing contract
```

`src/meeting/speakers.rs` is 688 lines against a limit of 800 non-test lines, so joining
may need its own module.

## Code style

Follow the surrounding modules: types that make bad states unrepresentable, doc
comments that state the rule, and test names that read as sentences.

```rust
/// A line nobody was matched to in an in-person meeting is `Speaker`, never
/// `You`: the microphone heard the whole room.
#[test]
fn an_unsure_line_in_the_room_is_never_credited_to_the_user() {
    let speakers = Speakers::default();
    let line = TranscriptEntry::new(MeetingSource::Microphone, 0, 900, "Agreed.");
    assert_eq!(Labels::in_person(&speakers).of(&line).as_str(), "Speaker");
}
```

## Testing strategy

- **Unit:** label rule for call, imported and in-person tracks; joining and separating;
  name rejection; each in-person condition at its boundary; old manifests load
  unchanged.
- **Diarizer:** existing synthetic-voice fixtures written to `microphone.wav`. All
  existing system-track tests pass without edits.
- **Save:** temporary meeting folders covering refusal states, a changed transcript, an
  edited export, a deleted export, and a failed summary.
- **Every reader:** one fixture meeting, renamed and joined, checked through each output
  in N7.
- **UI:** goldens for the editor in light and dark, AccessKit names on each control, and
  every string in every language.
- **Accuracy:** Stage 0's ignored test, run by hand and never in CI.

## Boundaries

**Always**
- Keep voice data in memory only, zeroized, and discarded after the pass.
- Keep names and transcript text out of logs; log counts.
- Write meeting files atomically, under the existing meeting claim.
- Update goldens, translations and `site/src/labs.json` in the same PR.

**Ask first**
- Another voice model, a new dependency, or a threshold change that affects online calls.
- Changing what existing imported meetings are called.
- A JSON change that isn't purely additive, which would need a version bump.
- Posting on the upstream issues or opening a PR.

**Never**
- Save voiceprints, or recognize a voice from another meeting.
- Show a guess as certain. Unsure lines stay unknown.
- Overwrite an export the person edited.
- Commit real recordings, transcripts or names.

## Success criteria

1. Stage 0 meets every number in S0.3 on each room recording.
2. With both labs on, a real in-person recording of 3 or more people finishes with
   numbered speakers, and no line says `You`.
3. Naming every speaker takes one Save, and each output in N7 shows the names.
4. Giving two speakers the same name leaves one speaker in every output; changing one
   name brings back two.
5. After Save, the summary doesn't mention `Speaker N` for anyone who was named, or is
   marked as older than the names.
6. In an online call, the microphone is still `You` unless the person renames it.
7. With both labs off, transcripts, exports and JSON are identical to today's.
8. `scripts/check` passes.

## Out of scope (deferred)

- **Moving one line to another speaker:** joining covers the most likely mistake.
- **Recognizing people across meetings (#3897):** needs saved voiceprints.
- **Suggesting names from the transcript (#4426):** typing names comes first.
- **Separating people who share a microphone in an online call:** the microphone stays
  `You`.
- **Live numbering while recording an in-person meeting:** the final pass is enough.
- **Renaming from the command line (#4332):** can reuse Stage 1's save path later.
- **Importing audio on Linux (#3965)** and **separating older recordings again.**
- **Full minutes inside Hex:** its summary is at most two sentences. Minutes are written
  from the named transcript.

## Decided at approval

- The accuracy bar is 80% right and at most 5% wrong.
- `You` and `Them` can be renamed in online meetings, within N3's limits.
- Naming and in-person separation are two labs.

## Open questions

1. **Test recordings:** who can provide two consented room recordings, and in which
   languages? Blocks Stage 0.
2. **Upstream or personal:** the issues are labelled `needs-design`. Is this meant as a
   PR to the project, or for a personal build first?
