// @dependency-start
// contract test
// responsibility Verifies source-root binding, exact allowed subtrees, and no-follow source writes/removals.
// upstream implementation ../src/source_mutation.rs owns the explicit source-mutation capability
// downstream implementation ../src/docs.rs uses the capability for native link rewrites
// @dependency-end

use agent_canon::source_mutation::SourceMutationCapability;
use std::fs;
#[cfg(unix)]
use std::io;
use std::path::{Path, PathBuf};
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
            "agent-canon-source-mutation-{}-{sequence}-{nonce}",
            std::process::id()
        ));
        fs::create_dir_all(&path).expect("temporary source root is created");
        Self(path.canonicalize().expect("temporary root is canonical"))
    }

    fn write(&self, relative: &str, text: &str) -> PathBuf {
        let path = self.0.join(relative);
        fs::create_dir_all(path.parent().expect("fixture has parent"))
            .expect("fixture parent is created");
        fs::write(&path, text).expect("fixture is written");
        path
    }
}

impl Drop for TempRoot {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn capability(root: &Path, allowed_paths: &[&str]) -> SourceMutationCapability {
    let json = serde_json::json!({
        "allowed_paths": allowed_paths,
        "purpose": "link-repair",
        "authority": "issue-1630"
    });
    SourceMutationCapability::from_json(
        root,
        Some(&serde_json::to_string(&json).expect("capability serializes")),
    )
    .expect("exact capability parses")
}

#[cfg(unix)]
fn invalid_byte_path_is_unsupported(error: &io::Error) -> bool {
    #[cfg(target_os = "macos")]
    {
        // macOS reports EILSEQ (92) when its filesystem rejects raw path bytes.
        error.raw_os_error() == Some(92)
    }
    #[cfg(not(target_os = "macos"))]
    {
        let _ = error;
        false
    }
}

#[test]
fn source_capability_binds_root_and_exact_allowed_subtree() {
    let root = TempRoot::new();
    let guide = root.write("docs/guide.md", "before\n");
    let exact_capability = capability(&root.0, &["docs/guide.md"]);
    assert_eq!(
        exact_capability
            .assert_allowed(&guide)
            .expect("allowed file resolves"),
        guide.canonicalize().expect("file is canonical")
    );
    assert!(exact_capability
        .assert_allowed(&root.0.join("README.md"))
        .is_err());
    let subtree_capability = capability(&root.0, &["docs"]);
    assert!(subtree_capability.assert_allowed(&guide).is_ok());

    let other = TempRoot::new();
    let outside = other.write("docs/guide.md", "outside\n");
    assert!(exact_capability.assert_allowed(&outside).is_err());
}

#[cfg(unix)]
#[test]
fn posix_backslash_filename_does_not_alias_a_slash_allowed_subtree() {
    let root = TempRoot::new();
    let slash_path = root.write("docs/x/guide.md", "slash path\n");
    let backslash_component = root.write("docs\\x/guide.md", "backslash path\n");
    let capability = capability(&root.0, &["docs/x"]);

    assert!(capability.assert_allowed(&slash_path).is_ok());
    assert!(capability.assert_allowed(&backslash_component).is_err());
    assert!(capability
        .atomic_write_text(&backslash_component, "must remain\n", 0o600)
        .is_err());
    assert_eq!(
        fs::read_to_string(&backslash_component).unwrap(),
        "backslash path\n"
    );
}

#[cfg(unix)]
#[test]
fn posix_replacement_character_grant_does_not_alias_invalid_utf8_component() {
    use std::os::unix::ffi::OsStringExt;

    let root = TempRoot::new();
    let valid = root.write("docs/�/guide.md", "valid subtree\n");
    let invalid = root
        .0
        .join("docs")
        .join(std::ffi::OsString::from_vec(vec![0xff]))
        .join("guide.md");
    let invalid_parent = invalid.parent().expect("invalid-byte fixture has parent");
    if let Err(error) = fs::create_dir_all(invalid_parent) {
        if invalid_byte_path_is_unsupported(&error) {
            eprintln!("filesystem-bound invalid-byte write oracle unavailable: EILSEQ");
            return;
        }
        panic!("invalid-byte fixture directory is created: {error}");
    }
    if let Err(error) = fs::write(&invalid, "invalid-byte subtree remains\n") {
        if invalid_byte_path_is_unsupported(&error) {
            eprintln!("filesystem-bound invalid-byte write oracle unavailable: EILSEQ");
            return;
        }
        panic!("invalid-byte fixture is written: {error}");
    }
    let capability = capability(&root.0, &["docs/�"]);

    assert!(capability.assert_allowed(&valid).is_ok());
    assert!(capability.assert_allowed(&invalid).is_err());
    assert!(capability
        .atomic_write_text(&invalid, "must remain denied\n", 0o600)
        .is_err());
    assert_eq!(
        fs::read_to_string(&invalid).unwrap(),
        "invalid-byte subtree remains\n"
    );
}

#[cfg(unix)]
#[test]
fn posix_control_character_component_is_an_exact_valid_grant() {
    let root = TempRoot::new();
    let allowed = root.write("docs/a\u{1}b/guide.md", "before\n");
    let different = root.write("docs/ab/guide.md", "different path\n");
    let capability = capability(&root.0, &["docs/a\u{1}b"]);

    assert!(capability.assert_allowed(&allowed).is_ok());
    assert!(capability.assert_allowed(&different).is_err());
    capability
        .atomic_write_text(&allowed, "after\n", 0o600)
        .expect("valid control-character path is within its exact grant");
    assert!(capability
        .atomic_write_text(&different, "must remain denied\n", 0o600)
        .is_err());
    assert_eq!(fs::read_to_string(&allowed).unwrap(), "after\n");
    assert_eq!(fs::read_to_string(&different).unwrap(), "different path\n");
}

#[test]
fn streaming_publication_preserves_collisions_and_cleans_partial_output() {
    use std::io::Write;

    let root = TempRoot::new();
    root.write("archive/keep.txt", "keep\n");
    let target = root.0.join("archive/result.tar.gz");
    let capability = capability(&root.0, &["archive/result.tar.gz"]);
    capability
        .publish_noreplace_with(&target, 0o644, |file| file.write_all(b"archive bytes"))
        .expect("first publication succeeds");
    assert!(capability
        .publish_noreplace_with(&target, 0o644, |file| file.write_all(b"replacement"))
        .is_err());
    assert_eq!(fs::read(&target).unwrap(), b"archive bytes");
    fs::remove_file(&target).unwrap();
    assert!(capability
        .publish_noreplace_with(&target, 0o644, |file| {
            file.write_all(b"partial")?;
            Err(std::io::Error::other("injected writer failure"))
        })
        .is_err());
    assert!(!target.exists());
    let names: Vec<_> = fs::read_dir(root.0.join("archive"))
        .unwrap()
        .map(|entry| entry.unwrap().file_name())
        .collect();
    assert_eq!(names, vec![std::ffi::OsString::from("keep.txt")]);
}

#[test]
fn atomic_source_write_can_create_only_the_approved_target_parents() {
    let root = TempRoot::new();
    let relative = Path::new(".codex/personal/skills/example/SKILL.md");
    let target = root.0.join(relative);
    let capability = capability(&root.0, &[".codex/personal/skills/example/SKILL.md"]);

    capability
        .atomic_write_text_with_parents(relative, "generated\n", 0o644, true)
        .expect("atomic writer creates missing parents beneath the exact grant");

    assert_eq!(fs::read(&target).unwrap(), b"generated\n");
    assert!(target.parent().unwrap().is_dir());
    assert!(capability
        .atomic_write_text_with_parents(
            Path::new(".codex/personal/skills/other/SKILL.md"),
            "deny\n",
            0o644,
            true
        )
        .is_err());
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        assert_eq!(
            fs::metadata(&target).unwrap().permissions().mode() & 0o777,
            0o644
        );
    }
}

#[test]
fn source_capability_atomically_replaces_only_the_approved_file() {
    let root = TempRoot::new();
    let approved = root.write("documents/runtime/graph.md", "before\n");
    let untouched = root.write("documents/runtime/untouched.md", "untouched\n");
    let capability = capability(&root.0, &["documents/runtime/graph.md"]);

    capability
        .atomic_write_text(&approved, "after\n", 0o644)
        .expect("approved source file is atomically replaced");

    assert_eq!(fs::read_to_string(&approved).unwrap(), "after\n");
    assert_eq!(fs::read_to_string(&untouched).unwrap(), "untouched\n");
    assert_eq!(
        fs::read_dir(approved.parent().unwrap()).unwrap().count(),
        2,
        "the same-directory temporary file is removed after publication"
    );
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        assert_eq!(
            approved.metadata().unwrap().permissions().mode() & 0o777,
            0o644
        );
    }
    assert!(capability
        .atomic_write_text(&untouched, "must remain denied\n", 0o644)
        .is_err());
    assert_eq!(fs::read_to_string(&untouched).unwrap(), "untouched\n");
}

#[test]
fn source_capability_removes_only_the_approved_file() {
    let root = TempRoot::new();
    let approved = root.write("docs/approved.md", "remove me\n");
    let untouched = root.write("docs/untouched.md", "untouched\n");
    let capability = capability(&root.0, &["docs/approved.md"]);

    capability
        .remove_file(&approved)
        .expect("approved source file is removed");

    assert!(!approved.exists());
    assert!(capability.remove_file(&untouched).is_err());
    assert_eq!(fs::read_to_string(&untouched).unwrap(), "untouched\n");
}

#[test]
fn source_capability_rejects_malformed_fields_and_escaping_paths() {
    let root = TempRoot::new();
    for json in [
        r#"{"allowed_paths":["docs/guide.md"],"authority":"issue-1630"}"#,
        r#"{"allowed_paths":["docs/guide.md"],"purpose":"link-repair","authority":"issue-1630","extra":true}"#,
        r#"{"allowed_paths":[],"purpose":"link-repair","authority":"issue-1630"}"#,
        r#"{"allowed_paths":["../outside.md"],"purpose":"link-repair","authority":"issue-1630"}"#,
    ] {
        assert!(
            SourceMutationCapability::from_json(&root.0, Some(json)).is_err(),
            "invalid capability accepted: {json}"
        );
    }
}

#[cfg(unix)]
#[test]
fn source_capability_rechecks_symlink_components_before_write_or_remove() {
    use std::os::unix::fs::symlink;

    let root = TempRoot::new();
    let guide = root.write("docs/guide.md", "before\n");
    let outside = root.write("outside.md", "outside remains\n");
    let capability = capability(&root.0, &["docs/guide.md"]);

    fs::remove_file(&guide).expect("regular target is removed");
    symlink(&outside, &guide).expect("replacement symlink is created");
    assert!(capability
        .atomic_write_text(&guide, "must not follow link\n", 0o600)
        .is_err());
    assert!(capability
        .atomic_write_text(&guide, "must not replace link\n", 0o644)
        .is_err());
    assert!(capability.remove_file(&guide).is_err());
    assert!(fs::symlink_metadata(&guide)
        .expect("replacement symlink remains")
        .file_type()
        .is_symlink());
    assert_eq!(fs::read_to_string(&outside).unwrap(), "outside remains\n");
}
