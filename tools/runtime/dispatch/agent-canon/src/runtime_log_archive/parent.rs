//! Verify the explicit Git parent of an already resolved archive path.
// @dependency-start
// contract implementation
// responsibility Binds the archive path to the selected Git checkout and live directory identities.
// upstream implementation ../path_resolution.rs resolves caller paths before the archive boundary
// downstream implementation ../runtime_log_archive.rs checks the selected archive and clone parent
// @dependency-end

use super::ArchiveError;
use cap_fs_ext::DirExt;
use cap_std::fs::{Dir, MetadataExt};
use std::env;
use std::fs;
use std::io;
use std::path::{Component, Path, PathBuf};
use std::process::Command;

fn invalid(detail: impl Into<String>) -> ArchiveError {
    ArchiveError::new("parent_root_invalid", detail)
}

fn rejected(detail: impl Into<String>) -> ArchiveError {
    ArchiveError::new("parent_root_path_rejected", detail)
}

// Keep the selected repositories independent of the invoking Git process.
fn git_path(root: &Path, option: &str) -> Result<PathBuf, ArchiveError> {
    let mut command = Command::new("git");
    command.arg("-C").arg(root).args(["rev-parse", option]);
    for name in [
        "GIT_DIR",
        "GIT_WORK_TREE",
        "GIT_COMMON_DIR",
        "GIT_INDEX_FILE",
        "GIT_OBJECT_DIRECTORY",
        "GIT_ALTERNATE_OBJECT_DIRECTORIES",
        "GIT_CEILING_DIRECTORIES",
        "GIT_DISCOVERY_ACROSS_FILESYSTEM",
        "GIT_PREFIX",
        "GIT_CONFIG_COUNT",
        "GIT_CONFIG_PARAMETERS",
    ] {
        command.env_remove(name);
    }
    let output = command
        .output()
        .map_err(|_| invalid("cannot query Git identity"))?;
    let text = std::str::from_utf8(&output.stdout)
        .map_err(|_| invalid("Git returned non-UTF-8 identity output"))?
        .trim();
    if !output.status.success() || text.is_empty() {
        return Err(invalid(format!(
            "Git identity unavailable at {}",
            root.display()
        )));
    }
    fs::canonicalize(root.join(text)).map_err(|e| invalid(e.to_string()))
}

struct Root<'a> {
    path: &'a Path,
    dir: Dir,
}

impl<'a> Root<'a> {
    fn open(path: &'a Path) -> Result<Self, ArchiveError> {
        let dir = Dir::open_ambient_dir(path, cap_std::ambient_authority())
            .map_err(|e| invalid(e.to_string()))?;
        let root = Self { path, dir };
        root.verify()?;
        Ok(root)
    }

    fn verify(&self) -> Result<(), ArchiveError> {
        use std::os::unix::fs::MetadataExt as StdMetadataExt;
        let open = self
            .dir
            .dir_metadata()
            .map_err(|e| invalid(e.to_string()))?;
        let current = fs::metadata(self.path).map_err(|e| invalid(e.to_string()))?;
        if (open.dev(), open.ino()) != (current.dev(), current.ino())
            || fs::canonicalize(self.path).map_err(|e| invalid(e.to_string()))? != self.path
        {
            return Err(invalid(
                "physical directory changed during archive resolution",
            ));
        }
        Ok(())
    }

    // The caller has resolved symlinks, including links to missing targets.
    // Walk relative to the open directory. A new link indicates a replacement.
    fn existing_prefix(&self, target: &Path) -> Result<Vec<(u64, u64)>, ArchiveError> {
        let relative = target
            .strip_prefix(self.path)
            .map_err(|_| rejected("archive path escapes its owner"))?;
        if relative.as_os_str().is_empty() {
            return Err(rejected("owner root is not an archive target"));
        }
        let mut dir = self.dir.try_clone().map_err(|e| rejected(e.to_string()))?;
        let mut ids = Vec::new();
        let mut parts = relative.components().peekable();
        while let Some(component) = parts.next() {
            let Component::Normal(name) = component else {
                return Err(rejected("invalid archive component"));
            };
            let metadata = match dir.symlink_metadata(name) {
                Ok(metadata) => metadata,
                Err(e) if e.kind() == io::ErrorKind::NotFound => break,
                Err(e) => return Err(rejected(e.to_string())),
            };
            if metadata.is_symlink() {
                return Err(rejected("archive path changed to a symbolic link"));
            }
            let id = (metadata.dev(), metadata.ino());
            if parts.peek().is_some() {
                dir = dir
                    .open_dir_nofollow(name)
                    .map_err(|e| rejected(e.to_string()))?;
                let opened = dir.dir_metadata().map_err(|e| rejected(e.to_string()))?;
                if (opened.dev(), opened.ino()) != id {
                    return Err(rejected("archive directory changed while opening it"));
                }
            }
            ids.push(id);
        }
        Ok(ids)
    }
}

pub(super) fn check(parent: &Path, source: &Path, target: &Path) -> Result<(), ArchiveError> {
    let root = Root::open(parent)?;
    let source_root = Root::open(source)?;
    let common = git_path(parent, "--git-common-dir")?;
    let git_dir = Root::open(&common)?;
    if !source.starts_with(parent)
        || git_path(parent, "--show-toplevel")? != parent
        || git_path(source, "--show-toplevel")? != source
    {
        return Err(invalid(
            "expected the parent and its source to be Git checkout roots",
        ));
    }
    let active = env::var("AGENT_CANON_ACTIVE_REPOSITORY_ROOT").unwrap_or_default();
    if !active.trim().is_empty()
        && fs::canonicalize(active.trim()).map_err(|e| invalid(e.to_string()))? != parent
    {
        return Err(invalid("active repository differs from selected parent"));
    }
    let owner = if target.starts_with(&common) {
        &git_dir
    } else {
        &root
    };
    let prefix = owner.existing_prefix(target)?;
    if git_path(parent, "--git-common-dir")? != common
        || git_path(source, "--show-toplevel")? != source
        || git_path(parent, "--show-toplevel")? != parent
    {
        return Err(invalid("Git identity changed during archive resolution"));
    }
    if owner.existing_prefix(target)? != prefix {
        return Err(rejected("archive path changed during resolution"));
    }
    root.verify()?;
    git_dir.verify()?;
    source_root.verify()
}
