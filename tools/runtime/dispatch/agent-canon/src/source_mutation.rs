//! Scoped atomic writes and removals for the skill and result publishers.
// @dependency-start
// contract implementation
// responsibility Validates source mutation capabilities and writes or removes files only beneath their exact source-bound paths.
// upstream implementation runtime_boundary.rs owns external runtime artifacts and intentionally rejects source writes
// upstream design ../../../../../documents/tools/agent-canon.md defines the explicit source mutation capability contract
// downstream implementation catalog/skill_materialization.rs regenerates skill adapters from the catalog
// downstream implementation ../tests/source_mutation_native.rs validates exact scope and no-follow writes/removals
// @dependency-end

use cap_fs_ext::{DirExt, FollowSymlinks, OpenOptionsFollowExt};
use serde_json::{Map, Value};
use std::collections::BTreeSet;
use std::ffi::OsString;
use std::fmt;
use std::fs;
use std::io::{self, Write};
use std::path::{Component, Path, PathBuf};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SourceMutationError {
    detail: String,
}

impl SourceMutationError {
    fn new(detail: impl Into<String>) -> Self {
        Self {
            detail: detail.into(),
        }
    }
}

impl fmt::Display for SourceMutationError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(&self.detail)
    }
}

impl std::error::Error for SourceMutationError {}

pub type Result<T> = std::result::Result<T, SourceMutationError>;

/// An opaque mutation grant bound to one canonical source root and allowed subtrees.
#[derive(Debug, Clone)]
pub struct SourceMutationCapability {
    source_root: PathBuf,
    allowed_paths: Vec<PathBuf>,
    _purpose: String,
    _authority: String,
}

impl SourceMutationCapability {
    /// Parse the existing exact three-field mutation-capability JSON shape.
    pub fn from_json(source_root: &Path, raw: Option<&str>) -> Result<Self> {
        let raw = raw.filter(|value| !value.is_empty()).ok_or_else(|| {
            SourceMutationError::new(
                "explicit mutation capability required; pass --source-mutation-capability-json",
            )
        })?;
        let value: Value = serde_json::from_str(raw)
            .map_err(|_| SourceMutationError::new("mutation capability is not valid JSON"))?;
        let object = value
            .as_object()
            .ok_or_else(|| SourceMutationError::new("mutation capability must be a JSON object"))?;
        reject_unknown_fields(object)?;
        let source_root = fs::canonicalize(source_root).map_err(|error| {
            SourceMutationError::new(format!(
                "cannot resolve mutation source root {}: {error}",
                source_root.display()
            ))
        })?;
        let allowed_paths = parse_allowed_paths(object, &source_root)?;
        let purpose = required_label(object, "purpose")?;
        let authority = required_label(object, "authority")?;
        Ok(Self {
            source_root,
            allowed_paths,
            _purpose: purpose,
            _authority: authority,
        })
    }

    /// Resolve and recheck one target against this exact capability.
    pub fn assert_allowed(&self, path: &Path) -> Result<PathBuf> {
        let candidate = if path.is_absolute() {
            path.to_path_buf()
        } else {
            self.source_root.join(path)
        };
        if !candidate.starts_with(&self.source_root) {
            return Err(SourceMutationError::new(format!(
                "mutation target is outside source: {}",
                path.display()
            )));
        }
        reject_symlink_components(&self.source_root, &candidate)?;
        let resolved = resolve_with_missing(&candidate)?;
        let relative = resolved.strip_prefix(&self.source_root).map_err(|_| {
            SourceMutationError::new(format!(
                "mutation target is outside source: {}",
                path.display()
            ))
        })?;
        if !relative_path_is_allowed(relative, &self.allowed_paths) {
            return Err(SourceMutationError::new(format!(
                "mutation target is outside allowed_paths: {}",
                relative_path_as_posix(relative)
            )));
        }
        Ok(resolved)
    }

    /// Atomically replace one approved UTF-8 source file without following a path symlink.
    pub fn atomic_write_text(&self, path: &Path, text: &str, mode: u32) -> Result<()> {
        self.atomic_write_text_with_parents(path, text, mode, false)
    }

    /// Create missing parents beneath the same exact source capability.
    pub fn atomic_write_text_with_parents(
        &self,
        path: &Path,
        text: &str,
        mode: u32,
        create_parents: bool,
    ) -> Result<()> {
        self.write_with(path, mode, true, create_parents, |file| {
            file.write_all(text.as_bytes())
        })
    }

    pub fn atomic_write_bytes(&self, path: &Path, bytes: &[u8], mode: u32) -> Result<()> {
        self.write_with(path, mode, true, false, |file| file.write_all(bytes))
    }

    /// Stream a new file without replacing a pre-existing directory entry.
    pub fn publish_noreplace_with(
        &self,
        path: &Path,
        mode: u32,
        writer: impl FnOnce(&mut cap_std::fs::File) -> io::Result<()>,
    ) -> Result<()> {
        self.write_with(path, mode, false, false, writer)
    }

    fn write_with(
        &self,
        path: &Path,
        mode: u32,
        replace: bool,
        create_parents: bool,
        writer: impl FnOnce(&mut cap_std::fs::File) -> io::Result<()>,
    ) -> Result<()> {
        use std::sync::atomic::{AtomicU64, Ordering};

        static NEXT_TEMP: AtomicU64 = AtomicU64::new(0);

        let resolved = self.assert_allowed(path)?;
        let relative = resolved.strip_prefix(&self.source_root).map_err(|_| {
            SourceMutationError::new(format!(
                "mutation target is outside source: {}",
                path.display()
            ))
        })?;
        let components = relative.components().collect::<Vec<_>>();
        let Some(Component::Normal(name)) = components.last() else {
            return Err(SourceMutationError::new(format!(
                "mutation target must name a source file: {}",
                path.display()
            )));
        };
        let (directory, target_name) =
            open_file_parent_nofollow(&self.source_root, relative, create_parents).map_err(
                |error| {
                    SourceMutationError::new(format!(
                        "cannot open mutation parent for {}: {error}",
                        path.display()
                    ))
                },
            )?;
        match directory.symlink_metadata(name) {
            Ok(metadata) if metadata.is_file() && replace => {}
            Ok(metadata) if metadata.is_file() => {
                return Err(SourceMutationError::new(format!(
                    "mutation target already exists: {}",
                    path.display()
                )))
            }
            Ok(metadata) if metadata.is_symlink() => {
                return Err(SourceMutationError::new(format!(
                    "mutation target contains symlink component: {}",
                    path.display()
                )))
            }
            Ok(_) => {
                return Err(SourceMutationError::new(format!(
                    "mutation target is not a regular file: {}",
                    path.display()
                )))
            }
            Err(error) if error.kind() == io::ErrorKind::NotFound => {}
            Err(error) => {
                return Err(SourceMutationError::new(format!(
                    "cannot inspect mutation target {}: {error}",
                    path.display()
                )))
            }
        }

        for _ in 0..32 {
            let sequence = NEXT_TEMP.fetch_add(1, Ordering::Relaxed);
            let temporary_name = OsString::from(format!(
                ".agent-canon-source-{}-{sequence}.tmp",
                std::process::id()
            ));
            let mut options = cap_std::fs::OpenOptions::new();
            options.read(!replace).write(true).create_new(true);
            options.follow(FollowSymlinks::No);
            #[cfg(unix)]
            {
                use cap_std::fs::OpenOptionsExt;
                options.mode(0o600);
            }
            let mut file = match directory.open_with(&temporary_name, &options) {
                Ok(file) => file,
                Err(error) if error.kind() == io::ErrorKind::AlreadyExists => continue,
                Err(error) => {
                    return Err(SourceMutationError::new(format!(
                        "cannot create mutation target temporary file {}: {error}",
                        path.display()
                    )))
                }
            };
            let result = (|| {
                writer(&mut file).map_err(|error| {
                    SourceMutationError::new(format!(
                        "cannot write mutation target {}: {error}",
                        path.display()
                    ))
                })?;
                file.flush().map_err(|error| {
                    SourceMutationError::new(format!(
                        "cannot flush mutation target {}: {error}",
                        path.display()
                    ))
                })?;
                file.sync_all().map_err(|error| {
                    SourceMutationError::new(format!(
                        "cannot sync mutation target {}: {error}",
                        path.display()
                    ))
                })?;
                #[cfg(unix)]
                {
                    use cap_std::fs::PermissionsExt;
                    file.set_permissions(cap_std::fs::Permissions::from_mode(mode))
                        .map_err(|error| {
                            SourceMutationError::new(format!(
                                "cannot set mutation target permissions {}: {error}",
                                path.display()
                            ))
                        })?;
                }
                #[cfg(not(unix))]
                let _ = mode;
                #[cfg(unix)]
                let published_identity = file
                    .metadata()
                    .map_err(|error| SourceMutationError::new(error.to_string()))?;
                drop(file);
                if replace {
                    directory
                        .rename(&temporary_name, &directory, &target_name)
                        .map_err(|error| {
                            SourceMutationError::new(format!(
                                "cannot publish mutation target {}: {error}",
                                path.display()
                            ))
                        })
                } else {
                    directory
                        .hard_link(&temporary_name, &directory, &target_name)
                        .map_err(|error| {
                            SourceMutationError::new(format!(
                                "cannot publish mutation target {}: {error}",
                                path.display()
                            ))
                        })?;
                    #[cfg(unix)]
                    if let Err(error) = directory.open(".").and_then(|file| file.sync_all()) {
                        use cap_fs_ext::MetadataExt;
                        if let Ok(actual) = directory.symlink_metadata(&target_name) {
                            if actual.is_file()
                                && actual.dev() == published_identity.dev()
                                && actual.ino() == published_identity.ino()
                            {
                                let _ = directory.remove_file(&target_name);
                            }
                        }
                        return Err(SourceMutationError::new(format!(
                            "cannot sync mutation parent: {error}"
                        )));
                    }
                    Ok(())
                }
            })();
            let cleanup = directory.remove_file(&temporary_name);
            return match (result, cleanup) {
                (Err(error), _) => Err(error),
                (Ok(()), Err(error)) if error.kind() != io::ErrorKind::NotFound => {
                    Err(SourceMutationError::new(format!(
                        "cannot remove mutation temporary file: {error}"
                    )))
                }
                _ => Ok(()),
            };
        }
        Err(SourceMutationError::new(
            "could not allocate a unique mutation temporary file",
        ))
    }

    /// Revalidate and remove one approved file through its no-follow parent directory.
    pub fn remove_file(&self, path: &Path) -> Result<()> {
        let resolved = self.assert_allowed(path)?;
        let relative = resolved.strip_prefix(&self.source_root).map_err(|_| {
            SourceMutationError::new(format!(
                "mutation target is outside source: {}",
                path.display()
            ))
        })?;
        let components = relative.components().collect::<Vec<_>>();
        let Some(Component::Normal(name)) = components.last() else {
            return Err(SourceMutationError::new(format!(
                "mutation target must name a source file: {}",
                path.display()
            )));
        };
        let mut directory = open_root_nofollow(&self.source_root).map_err(|error| {
            SourceMutationError::new(format!(
                "cannot open mutation source root {}: {error}",
                self.source_root.display()
            ))
        })?;
        for component in &components[..components.len() - 1] {
            let Component::Normal(component) = component else {
                return Err(SourceMutationError::new(format!(
                    "unsafe mutation target: {}",
                    path.display()
                )));
            };
            directory = directory.open_dir_nofollow(component).map_err(|error| {
                SourceMutationError::new(format!(
                    "cannot open mutation parent for {}: {error}",
                    path.display()
                ))
            })?;
        }
        // unlinkat-style removal does not follow a final symlink. The parent
        // handle was opened descriptor-relatively without following links.
        directory.remove_file(Path::new(name)).map_err(|error| {
            SourceMutationError::new(format!(
                "cannot remove mutation target {}: {error}",
                path.display()
            ))
        })
    }
}

fn open_file_parent_nofollow(
    root: &Path,
    relative: &Path,
    create_missing: bool,
) -> io::Result<(cap_std::fs::Dir, OsString)> {
    file_parent_from_root(
        &open_root_nofollow(root)?,
        relative,
        create_missing.then_some(0o777),
    )
}

pub(crate) fn file_parent_from_root(
    root: &cap_std::fs::Dir,
    relative: &Path,
    directory_mode: Option<u32>,
) -> io::Result<(cap_std::fs::Dir, OsString)> {
    let mut components = relative.components().collect::<Vec<_>>();
    let Some(Component::Normal(name)) = components.pop() else {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "source mutation target must name a file",
        ));
    };
    let parent = components
        .into_iter()
        .map(|component| match component {
            Component::Normal(name) => Ok(name.to_os_string()),
            _ => Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "unsafe source mutation parent path",
            )),
        })
        .collect::<io::Result<Vec<_>>>()?;
    let mut directory = root.try_clone()?;
    for part in parent {
        match directory.open_dir_nofollow(&part) {
            Ok(child) => directory = child,
            Err(error) if directory_mode.is_some() && error.kind() == io::ErrorKind::NotFound => {
                #[cfg(unix)]
                let created = rustix::fs::mkdirat(
                    &directory,
                    &part,
                    rustix::fs::Mode::from_bits_truncate(
                        directory_mode.expect("creation mode selected") as _,
                    ),
                )
                .map_err(io::Error::from);
                #[cfg(not(unix))]
                let created = directory.create_dir(&part);
                match created {
                    Ok(()) => {}
                    Err(create_error) if create_error.kind() == io::ErrorKind::AlreadyExists => {}
                    Err(create_error) => return Err(create_error),
                }
                directory = directory.open_dir_nofollow(&part)?;
            }
            Err(error) => return Err(error),
        }
    }
    Ok((directory, name.to_os_string()))
}

#[cfg(windows)]
fn open_file_parent_chain_nofollow(
    root: &Path,
    relative: &Path,
    create_missing: bool,
) -> io::Result<(Vec<cap_std::fs::Dir>, OsString, PathBuf)> {
    let mut components = relative.components().collect::<Vec<_>>();
    let Some(Component::Normal(name)) = components.pop() else {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "source mutation target must name a file",
        ));
    };
    let mut target_path = root.to_path_buf();
    for component in relative.components() {
        let Component::Normal(name) = component else {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "unsafe source mutation target path",
            ));
        };
        target_path.push(name);
    }

    let parent = components
        .into_iter()
        .map(|component| match component {
            Component::Normal(name) => Ok(name.to_os_string()),
            _ => Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "unsafe source mutation parent path",
            )),
        })
        .collect::<io::Result<Vec<_>>>()?;
    let mut directories = open_root_nofollow_chain(root)?;
    for part in parent {
        let next = match directories
            .last()
            .expect("root chain contains the volume root")
            .open_dir_nofollow(&part)
        {
            Ok(child) => child,
            Err(error) if create_missing && error.kind() == io::ErrorKind::NotFound => {
                let parent = directories
                    .last()
                    .expect("root chain contains the volume root");
                match parent.create_dir(&part) {
                    Ok(()) => {}
                    Err(create_error) if create_error.kind() == io::ErrorKind::AlreadyExists => {}
                    Err(create_error) => return Err(create_error),
                }
                parent.open_dir_nofollow(&part)?
            }
            Err(error) => return Err(error),
        };
        directories.push(next);
    }
    Ok((directories, name.to_os_string(), target_path))
}

fn relative_path_as_posix(path: &Path) -> String {
    let components = path
        .components()
        .map(|component| component.as_os_str().to_string_lossy().into_owned())
        .collect::<Vec<_>>();
    if components.is_empty() {
        ".".to_string()
    } else {
        components.join("/")
    }
}

fn relative_path_is_allowed(relative: &Path, allowed_paths: &[PathBuf]) -> bool {
    allowed_paths.iter().any(|allowed| {
        allowed.as_os_str().is_empty() || relative == allowed || relative.starts_with(allowed)
    })
}

fn reject_unknown_fields(object: &Map<String, Value>) -> Result<()> {
    const FIELDS: [&str; 3] = ["allowed_paths", "purpose", "authority"];
    let unknown = object
        .keys()
        .filter(|key| !FIELDS.contains(&key.as_str()))
        .cloned()
        .collect::<Vec<_>>();
    if unknown.is_empty() {
        Ok(())
    } else {
        Err(SourceMutationError::new(
            "mutation capability fields must be allowed_paths, purpose, authority",
        ))
    }
}

fn parse_allowed_paths(object: &Map<String, Value>, source_root: &Path) -> Result<Vec<PathBuf>> {
    let allowed = object
        .get("allowed_paths")
        .and_then(Value::as_array)
        .filter(|items| !items.is_empty())
        .ok_or_else(|| SourceMutationError::new("mutation capability allowed_paths is required"))?;
    let mut normalized = BTreeSet::new();
    for item in allowed {
        let item = item
            .as_str()
            .filter(|value| !value.trim().is_empty())
            .ok_or_else(|| SourceMutationError::new("mutation capability path must be text"))?;
        if item.starts_with('/')
            || Path::new(item).is_absolute()
            || Path::new(item)
                .components()
                .any(|component| matches!(component, Component::Prefix(_) | Component::RootDir))
            || cfg!(windows) && item.contains('\\')
        {
            return Err(SourceMutationError::new(format!(
                "unsafe mutation capability path: {item}"
            )));
        }
        let mut parts = Vec::new();
        for part in item.split('/') {
            match part {
                "" | "." => {}
                ".." => {
                    return Err(SourceMutationError::new(format!(
                        "unsafe mutation capability path: {item}"
                    )))
                }
                part => parts.push(part),
            }
        }
        let relative = PathBuf::from(parts.join("/"));
        let lexical = source_root.join(&relative);
        if !candidate_resolves_under(source_root, &lexical)? {
            return Err(SourceMutationError::new(format!(
                "mutation capability escapes source: {item}"
            )));
        }
        normalized.insert(relative);
    }
    Ok(normalized.into_iter().collect())
}

fn required_label(object: &Map<String, Value>, field: &str) -> Result<String> {
    object
        .get(field)
        .and_then(Value::as_str)
        .filter(|value| !value.trim().is_empty())
        .map(str::to_string)
        .ok_or_else(|| SourceMutationError::new(format!("mutation capability {field} is required")))
}

fn candidate_resolves_under(root: &Path, path: &Path) -> Result<bool> {
    let resolved = resolve_with_missing(path)?;
    Ok(resolved == root || resolved.starts_with(root))
}

fn reject_symlink_components(root: &Path, path: &Path) -> Result<()> {
    let relative = path.strip_prefix(root).map_err(|_| {
        SourceMutationError::new(format!(
            "mutation target is outside source: {}",
            path.display()
        ))
    })?;
    let mut cursor = root.to_path_buf();
    for component in relative.components() {
        let Component::Normal(part) = component else {
            return Err(SourceMutationError::new(format!(
                "unsafe mutation target: {}",
                path.display()
            )));
        };
        cursor.push(part);
        match fs::symlink_metadata(&cursor) {
            Ok(metadata) if metadata.file_type().is_symlink() => {
                return Err(SourceMutationError::new(format!(
                    "mutation target contains symlink component: {}",
                    cursor.display()
                )))
            }
            Ok(_) => {}
            Err(error) if error.kind() == io::ErrorKind::NotFound => {}
            Err(error) => {
                return Err(SourceMutationError::new(format!(
                    "cannot inspect mutation target {}: {error}",
                    cursor.display()
                )))
            }
        }
    }
    Ok(())
}

fn resolve_with_missing(path: &Path) -> Result<PathBuf> {
    let mut cursor = path.to_path_buf();
    let mut missing = Vec::new();
    loop {
        match fs::canonicalize(&cursor) {
            Ok(mut resolved) => {
                for component in missing.iter().rev() {
                    resolved.push(component);
                }
                return Ok(resolved);
            }
            Err(error)
                if matches!(
                    error.kind(),
                    io::ErrorKind::NotFound | io::ErrorKind::NotADirectory
                ) =>
            {
                let name = cursor.file_name().ok_or_else(|| {
                    SourceMutationError::new(format!(
                        "cannot resolve mutation path: {}",
                        path.display()
                    ))
                })?;
                missing.push(name.to_os_string());
                cursor = cursor
                    .parent()
                    .ok_or_else(|| {
                        SourceMutationError::new(format!(
                            "cannot resolve mutation path: {}",
                            path.display()
                        ))
                    })?
                    .to_path_buf();
            }
            Err(error) => {
                return Err(SourceMutationError::new(format!(
                    "cannot resolve mutation path {}: {error}",
                    path.display()
                )))
            }
        }
    }
}

#[cfg(windows)]
pub(crate) fn open_root_nofollow(root: &Path) -> io::Result<cap_std::fs::Dir> {
    open_root_nofollow_chain(root)?
        .pop()
        .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidInput, "empty source root chain"))
}

#[cfg(windows)]
fn open_root_nofollow_chain(root: &Path) -> io::Result<Vec<cap_std::fs::Dir>> {
    let mut components = root.components();
    let prefix = match components.next() {
        Some(Component::Prefix(prefix)) => prefix,
        _ => {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "absolute source root requires a volume prefix",
            ))
        }
    };
    if !matches!(components.next(), Some(Component::RootDir)) {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "absolute source root requires a volume root",
        ));
    }
    let mut volume_root = PathBuf::from(prefix.as_os_str());
    volume_root.push(std::path::MAIN_SEPARATOR.to_string());
    let mut directories = vec![cap_std::fs::Dir::open_ambient_dir(
        &volume_root,
        cap_std::ambient_authority(),
    )?];
    for component in components {
        match component {
            Component::Normal(name) => {
                let child = directories
                    .last()
                    .expect("root chain contains the volume root")
                    .open_dir_nofollow(name)?;
                directories.push(child);
            }
            Component::RootDir => {}
            Component::CurDir | Component::ParentDir | Component::Prefix(_) => {
                return Err(io::Error::new(
                    io::ErrorKind::InvalidInput,
                    "source root path is not canonical",
                ))
            }
        }
    }
    Ok(directories)
}

#[cfg(not(windows))]
pub(crate) fn open_root_nofollow(root: &Path) -> io::Result<cap_std::fs::Dir> {
    let mut components = root.components();
    if !matches!(components.next(), Some(Component::RootDir)) {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "absolute source root requires a root component",
        ));
    }
    let mut directory =
        cap_std::fs::Dir::open_ambient_dir(Path::new("/"), cap_std::ambient_authority())?;
    for component in components {
        match component {
            Component::Normal(name) => directory = directory.open_dir_nofollow(name)?,
            Component::RootDir => {}
            Component::CurDir | Component::ParentDir | Component::Prefix(_) => {
                return Err(io::Error::new(
                    io::ErrorKind::InvalidInput,
                    "source root path is not canonical",
                ))
            }
        }
    }
    Ok(directory)
}

#[cfg(all(test, unix))]
mod tests {
    use super::*;

    #[test]
    fn allowed_path_comparison_keeps_invalid_utf8_component_identity() {
        use std::os::unix::ffi::OsStringExt;

        let allowed = PathBuf::from("docs").join("�");
        let valid_target = allowed.join("guide.md");
        let invalid_target = PathBuf::from("docs")
            .join(std::ffi::OsString::from_vec(vec![0xff]))
            .join("guide.md");

        assert!(relative_path_is_allowed(
            &valid_target,
            std::slice::from_ref(&allowed)
        ));
        assert!(!relative_path_is_allowed(
            &invalid_target,
            std::slice::from_ref(&allowed)
        ));
    }
}

#[cfg(all(test, windows))]
mod windows_tests {
    use super::*;
    use std::sync::atomic::{AtomicU64, Ordering};
    use std::time::{SystemTime, UNIX_EPOCH};

    static TEMP_SEQUENCE: AtomicU64 = AtomicU64::new(0);

    struct TempRoot(PathBuf);

    impl TempRoot {
        fn new() -> Self {
            let nonce = SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .expect("clock is after epoch")
                .as_nanos();
            let sequence = TEMP_SEQUENCE.fetch_add(1, Ordering::Relaxed);
            let path = std::env::temp_dir().join(format!(
                "agent-canon-source-chain-{}-{sequence}-{nonce}",
                std::process::id()
            ));
            fs::create_dir_all(path.join("docs/parent"))
                .expect("target ancestor fixture is created");
            Self(path.canonicalize().expect("target root is canonical"))
        }
    }

    impl Drop for TempRoot {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    #[test]
    fn target_parent_chain_blocks_ancestor_rename_until_released() {
        let root = TempRoot::new();
        let relative = Path::new("docs/parent/link.md");
        let (directories, name, target_path) =
            open_file_parent_chain_nofollow(&root.0, relative, false)
                .expect("target directory chain opens");
        assert_eq!(name, std::ffi::OsStr::new("link.md"));
        assert_eq!(
            target_path,
            root.0.join("docs").join("parent").join("link.md")
        );
        let renamed = root.0.join("docs-renamed");

        assert!(
            fs::rename(root.0.join("docs"), &renamed).is_err(),
            "held non-delete-share directory handles block ancestor rename"
        );

        drop(directories);
        fs::rename(root.0.join("docs"), renamed)
            .expect("ancestor can be renamed after the chain is released");
    }
}
