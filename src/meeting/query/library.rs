//! Library discovery and cache ownership; disk reads never hold the cache lock.
use std::borrow::Cow;

use super::*;
use crate::meeting::speaker_names::Snapshot;
use crate::meeting::speakers::ReaderView;

impl Meeting {
    /// The speakers Labs › Name speakers can name: only a finished meeting's
    /// published transcript has any, and each saved one counts, joined or not.
    pub(crate) fn nameable(&self) -> Option<Snapshot> {
        if self.status != MeetingStatus::Complete || self.source != TranscriptSource::Final {
            return None;
        }
        let (speakers, entries) = match &self.saved {
            Some((speakers, entries)) => (speakers, entries),
            None => (&self.manifest.speakers, &self.entries),
        };
        Snapshot::of(&self.manifest, speakers, entries)
    }
}

impl Library {
    pub fn new(root: impl Into<PathBuf>) -> Self {
        Self {
            root: root.into(),
            cache: Mutex::default(),
        }
    }

    pub fn root(&self) -> &Path {
        &self.root
    }

    /// Every readable meeting, newest first.
    pub fn scan(&self) -> Result<Scan> {
        self.scan_where(|_| true)
    }

    /// Readable meetings whose folder name passes `wanted`, newest first.
    /// Every folder still counts as present, so other cached meetings stay
    /// warm and only deleted folders leave the cache.
    fn scan_where(&self, wanted: impl Fn(&str) -> bool) -> Result<Scan> {
        let mut meetings = Vec::new();
        let mut skipped = Vec::new();
        let entries = match fs::read_dir(&self.root) {
            Ok(entries) => entries,
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
                return Ok(Scan { meetings, skipped });
            }
            Err(error) => {
                return Err(eyre!(
                    "could not read the meetings folder {}: {error}",
                    self.root.display()
                ));
            }
        };
        let mut seen = HashSet::new();
        for entry in entries.flatten() {
            let directory = entry.path();
            let Some(id) = entry.file_name().to_str().map(str::to_owned) else {
                continue;
            };
            if id.starts_with('.') || !directory.is_dir() {
                continue;
            }
            seen.insert(id.clone());
            if !wanted(id.as_str()) {
                continue;
            }
            let fingerprint = fingerprint(&directory);
            let cached = self
                .cache
                .lock()
                .unwrap_or_else(|error| error.into_inner())
                .get(&id)
                .cloned();
            if let Some((cached, meeting)) = cached
                && cached == fingerprint
            {
                meetings.push(meeting.clone());
                continue;
            }
            match load(&directory, &id, fingerprint.in_progress) {
                Ok(meeting) => {
                    let meeting = Arc::new(meeting);
                    self.cache
                        .lock()
                        .unwrap_or_else(|error| error.into_inner())
                        .insert(id, (fingerprint, meeting.clone()));
                    meetings.push(meeting);
                }
                Err(error) => {
                    self.cache
                        .lock()
                        .unwrap_or_else(|error| error.into_inner())
                        .remove(&id);
                    skipped.push(Skipped {
                        id,
                        reason: error.to_string(),
                    });
                }
            }
        }
        self.cache
            .lock()
            .unwrap_or_else(|error| error.into_inner())
            .retain(|id, _| seen.contains(id));
        // A meeting past its retention is gone even before expiry moves it.
        let retention = crate::app_settings::meeting_retention();
        let now_ms = crate::desktop::events::now_ms();
        let can_recover = crate::meeting::recovery::can_recover();
        meetings.retain(|meeting| {
            let directory = self.root.join(&meeting.id);
            crate::meeting::retention::readable(
                &meeting.manifest,
                meeting.status,
                directory.join(crate::meeting::FINAL_PENDING_FILE).exists()
                    || (can_recover
                        && crate::meeting::recovery::wants_recovery(&directory, &meeting.manifest)),
                retention,
                now_ms,
            )
        });
        meetings.sort_by_key(|meeting| std::cmp::Reverse(meeting.start_ms()));
        skipped.sort_by(|left, right| left.id.cmp(&right.id));
        Ok(Scan { meetings, skipped })
    }

    /// A meeting by exact id, or by a unique prefix of at least six characters.
    pub fn meeting(&self, id: &str) -> Result<Arc<Meeting>> {
        let id = id.trim();
        // A meeting's id is its folder name, so only candidate folders load.
        let prefix_allowed = id.len() >= 6;
        let matches = self
            .scan_where(|name| name == id || (prefix_allowed && name.starts_with(id)))?
            .meetings;
        if let Some(meeting) = matches.iter().find(|meeting| meeting.id == id) {
            return Ok(meeting.clone());
        }
        match matches.as_slice() {
            [meeting] => Ok(meeting.clone()),
            [] => Err(eyre!(
                "No meeting with id {id:?}. Use list_meetings to find meeting ids."
            )),
            _ => Err(eyre!(
                "The id prefix {id:?} matches {} meetings; use the full id.",
                matches.len()
            )),
        }
    }
}

fn fingerprint(directory: &Path) -> Fingerprint {
    Fingerprint {
        files: FINGERPRINT_FILES
            .iter()
            .map(|name| {
                fs::metadata(directory.join(name))
                    .ok()
                    .map(|metadata| (metadata.len(), metadata.modified().ok()))
            })
            .collect(),
        in_progress: recorder_holds_lock(directory),
    }
}

/// Whether a recorder holds `active.lock`. Opens it read-only and tries a
/// shared lock, so a stale lock file left by a finished recording reads as
/// not in progress and nothing is created or written.
fn recorder_holds_lock(directory: &Path) -> bool {
    let Ok(file) = File::open(directory.join("active.lock")) else {
        return false;
    };
    match fs2::FileExt::try_lock_shared(&file) {
        Ok(()) => {
            let _ = fs2::FileExt::unlock(&file);
            false
        }
        Err(error) => crate::durable::lock_contended(&error),
    }
}

fn load(directory: &Path, id: &str, in_progress: bool) -> Result<Meeting> {
    let manifest_path = directory.join("manifest.json");
    let data = fs::read(&manifest_path).map_err(|error| match error.kind() {
        std::io::ErrorKind::NotFound => eyre!("no manifest.json"),
        _ => eyre!("could not read manifest.json: {error}"),
    })?;
    let mut manifest: MeetingManifest = serde_json::from_slice(&data)
        .map_err(|error| eyre!("could not decode manifest.json: {error}"))?;
    manifest.live_transcription_error =
        fs::read_to_string(directory.join(crate::meeting::transcript::ERROR_FILE))
            .ok()
            .map(|error| error.trim().to_string());
    let final_path = directory.join("transcript.ndjson");
    // Read-only readers never repair the second publication rename. Until
    // both files exist, every reader uses the retained rolling transcript.
    let final_ready = crate::meeting::final_transcript_exists(directory);
    let status = if in_progress {
        manifest.status
    } else {
        recovered_status(manifest.status, false, final_ready)
    };
    let mut warnings = manifest.warnings.clone();
    let (source, mut entries) = if final_ready {
        (
            TranscriptSource::Final,
            read_lines::<TranscriptEntry>(&final_path, &mut warnings),
        )
    } else {
        let rolling: RollingView = read_lines::<RollingLine>(
            &directory.join(crate::meeting::transcript::ROLLING_FILE),
            &mut warnings,
        )
        .into_iter()
        .collect();
        let source = if rolling.entries.is_empty() {
            TranscriptSource::Missing
        } else {
            TranscriptSource::Rolling
        };
        (source, rolling.entries)
    };
    entries.retain(|entry| !entry.text.trim().is_empty());
    entries.sort_by_key(|entry| entry.start_ms);
    let view = ReaderView::of(&manifest.speakers, &entries);
    let joined = match (view.speakers, view.entries) {
        (Cow::Owned(speakers), Cow::Owned(entries)) => Some((speakers, entries)),
        _ => None,
    };
    let saved = joined.map(|(speakers, lines)| {
        (
            std::mem::replace(&mut manifest.speakers, speakers),
            std::mem::replace(&mut entries, lines),
        )
    });
    Ok(Meeting {
        id: id.into(),
        manifest,
        status,
        in_progress,
        source,
        entries,
        warnings,
        saved,
        passages: OnceLock::new(),
    })
}
