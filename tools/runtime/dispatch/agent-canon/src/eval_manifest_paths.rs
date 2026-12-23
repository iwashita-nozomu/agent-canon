// @dependency-start
// contract implementation
// responsibility Resolves Eval manifest defaults and explicit input paths for native Eval producers.
// upstream design ../../../../../eval/README.md owns evidence-directory placement
// upstream design ../../../../../eval/definitions/README.md owns canonical manifest sources
// downstream implementation run_evaluation.rs resolves behavior evaluation manifests
// downstream implementation eval_accumulation_check.rs resolves its family registry
// @dependency-end

use std::path::{Path, PathBuf};

pub fn eval_manifest_path(filename: &str) -> PathBuf {
    Path::new("eval/definitions").join(filename)
}

pub fn resolve_eval_manifest(root: &Path, value: impl AsRef<Path>) -> PathBuf {
    root.join(value)
}
