// @dependency-start
// contract implementation
// responsibility Retains active and previous immutable snapshots and reports stale/update state.
// upstream implementation source.rs validates each resolved Git revision before activation
// downstream implementation server.rs pins calls and cursors to snapshot revisions
// @dependency-end

use std::{
    path::{Path, PathBuf},
    sync::{Arc, RwLock},
    time::{SystemTime, UNIX_EPOCH},
};

use crate::source::{load_snapshot, DistributionAllowlist, DistributionSnapshot};

pub const DEFAULT_POLL_SECONDS: u64 = 300;
pub const DEFAULT_MAX_STALE_SECONDS: u64 = 3_600;

#[derive(Clone, Debug)]
pub struct SourceStatus {
    pub active_revision: String,
    pub active_snapshot_revision: String,
    pub available: bool,
    pub stale: bool,
    pub max_stale_seconds: u64,
    pub last_error_code: Option<String>,
    pub last_checked_unix_seconds: u64,
    pub stale_since_unix_seconds: Option<u64>,
}

struct SnapshotSet {
    active: Arc<DistributionSnapshot>,
    previous: Option<Arc<DistributionSnapshot>>,
    allowlist: DistributionAllowlist,
    stale: bool,
    last_error_code: Option<String>,
    last_checked_unix_seconds: u64,
    stale_since_unix_seconds: Option<u64>,
}

pub struct SharedState {
    repository: PathBuf,
    source_ref: String,
    allowlist_path: PathBuf,
    max_stale_seconds: u64,
    snapshots: RwLock<SnapshotSet>,
}

impl SharedState {
    pub fn load(
        repository: impl AsRef<Path>,
        source_ref: impl Into<String>,
        allowlist_path: impl AsRef<Path>,
        max_stale_seconds: u64,
    ) -> Result<Self, String> {
        if max_stale_seconds == 0 {
            return Err("max_stale_seconds_must_be_positive".to_owned());
        }
        let repository = repository
            .as_ref()
            .canonicalize()
            .map_err(|error| format!("source_root_invalid:{error}"))?;
        let allowlist_path = allowlist_path
            .as_ref()
            .canonicalize()
            .map_err(|error| format!("allowlist_read_failed:{error}"))?;
        let allowlist = DistributionAllowlist::read(&allowlist_path)?;
        let source_ref = source_ref.into();
        let active = Arc::new(load_snapshot(&repository, &source_ref, &allowlist)?);
        Ok(Self {
            repository,
            source_ref,
            allowlist_path,
            max_stale_seconds,
            snapshots: RwLock::new(SnapshotSet {
                active,
                previous: None,
                allowlist,
                stale: false,
                last_error_code: None,
                last_checked_unix_seconds: now_unix_seconds(),
                stale_since_unix_seconds: None,
            }),
        })
    }

    pub fn snapshot(
        &self,
        source_revision: Option<&str>,
        snapshot_revision: Option<&str>,
    ) -> Result<Arc<DistributionSnapshot>, String> {
        let snapshots = self
            .snapshots
            .read()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        if snapshots.stale
            && stale_expired(
                snapshots.stale_since_unix_seconds,
                now_unix_seconds(),
                self.max_stale_seconds,
            )
        {
            return Err("stale_snapshot_expired:source update has not succeeded within the configured stale window".to_owned());
        }
        if let Some(snapshot_revision) = snapshot_revision.filter(|value| !value.is_empty()) {
            if snapshots.active.snapshot_revision == snapshot_revision {
                return Ok(snapshots.active.clone());
            }
            if let Some(previous) = snapshots
                .previous
                .as_ref()
                .filter(|snapshot| snapshot.snapshot_revision == snapshot_revision)
            {
                return Ok(previous.clone());
            }
            return Err(format!(
                "revision_expired:active_snapshot_revision={}",
                snapshots.active.snapshot_revision
            ));
        }
        let Some(source_revision) = source_revision.filter(|value| !value.is_empty()) else {
            return Ok(snapshots.active.clone());
        };
        if snapshots.active.revision == source_revision {
            return Ok(snapshots.active.clone());
        }
        if let Some(previous) = snapshots
            .previous
            .as_ref()
            .filter(|snapshot| snapshot.revision == source_revision)
        {
            return Ok(previous.clone());
        }
        Err(format!(
            "revision_expired:active_revision={}",
            snapshots.active.revision
        ))
    }

    pub fn status(&self) -> SourceStatus {
        let snapshots = self
            .snapshots
            .read()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        SourceStatus {
            active_revision: snapshots.active.revision.clone(),
            active_snapshot_revision: snapshots.active.snapshot_revision.clone(),
            available: !stale_expired(
                snapshots.stale_since_unix_seconds,
                now_unix_seconds(),
                self.max_stale_seconds,
            ),
            stale: snapshots.stale,
            max_stale_seconds: self.max_stale_seconds,
            last_error_code: snapshots.last_error_code.clone(),
            last_checked_unix_seconds: snapshots.last_checked_unix_seconds,
            stale_since_unix_seconds: snapshots.stale_since_unix_seconds,
        }
    }

    pub fn refresh(&self) -> Result<bool, String> {
        let updated = DistributionAllowlist::read(&self.allowlist_path).and_then(|allowlist| {
            load_snapshot(&self.repository, &self.source_ref, &allowlist)
                .map(|snapshot| (allowlist, snapshot))
        });
        match updated {
            Ok((allowlist, next)) => {
                let next = Arc::new(next);
                let mut snapshots = self
                    .snapshots
                    .write()
                    .unwrap_or_else(std::sync::PoisonError::into_inner);
                snapshots.last_checked_unix_seconds = now_unix_seconds();
                snapshots.stale = false;
                snapshots.last_error_code = None;
                snapshots.stale_since_unix_seconds = None;
                let allowlist_changed = snapshots.allowlist != allowlist;
                let revision_changed = snapshots.active.snapshot_revision != next.snapshot_revision;
                if !allowlist_changed && !revision_changed {
                    return Ok(false);
                }
                snapshots.previous = if allowlist_changed {
                    None
                } else {
                    Some(snapshots.active.clone())
                };
                snapshots.allowlist = allowlist;
                snapshots.active = next;
                Ok(true)
            }
            Err(error) => {
                let code = error
                    .split(':')
                    .next()
                    .filter(|value| !value.is_empty())
                    .unwrap_or("update_failed")
                    .to_owned();
                let mut snapshots = self
                    .snapshots
                    .write()
                    .unwrap_or_else(std::sync::PoisonError::into_inner);
                snapshots.last_checked_unix_seconds = now_unix_seconds();
                if snapshots.stale_since_unix_seconds.is_none() {
                    snapshots.stale_since_unix_seconds = Some(snapshots.last_checked_unix_seconds);
                }
                snapshots.stale = true;
                snapshots.last_error_code = Some(code);
                Err(error)
            }
        }
    }
}

fn now_unix_seconds() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|duration| duration.as_secs())
        .unwrap_or(0)
}

fn stale_expired(stale_since: Option<u64>, now: u64, max_stale_seconds: u64) -> bool {
    stale_since.is_some_and(|since| now.saturating_sub(since) >= max_stale_seconds)
}

#[cfg(test)]
mod tests {
    use super::stale_expired;

    #[test]
    fn last_known_good_expires_after_the_configured_stale_window() {
        assert!(!stale_expired(None, 100, 10));
        assert!(!stale_expired(Some(91), 100, 10));
        assert!(stale_expired(Some(90), 100, 10));
        assert!(!stale_expired(Some(110), 100, 10));
    }
}
