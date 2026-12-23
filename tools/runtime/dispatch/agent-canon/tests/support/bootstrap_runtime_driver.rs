//! Test-only process adapter that supplies fake Docker bind mount namespaces.

use agent_canon::bootstrap_runtime::{run_with_target_namespace, TargetNamespace};
use std::env;
use std::path::PathBuf;
use std::process::Command;

fn main() {
    let arguments = env::args().skip(1).collect::<Vec<_>>();
    // A dispatched Rust command re-enters this process through current_exe.
    // The fake container provides the real CLI on PATH for that child.
    if env::var("AGENT_CANON_DISPATCH_RUNTIME").is_ok_and(|runtime| runtime == "rust") {
        match Command::new("agent-canon").args(&arguments).status() {
            Ok(status) => std::process::exit(status.code().unwrap_or(2)),
            Err(error) => {
                eprintln!("test driver: start native CLI: {error}");
                std::process::exit(2);
            }
        }
    }
    let mut mounts = Vec::new();
    let mut control_root = None;
    let mut runtime_root = None;
    let mut source_root = None;
    let mut forwarded = Vec::new();
    let mut index = 0;
    while index < arguments.len() {
        if arguments[index] == "--test-target-mount" {
            let Some(logical) = arguments.get(index + 1) else {
                eprintln!("test driver: missing logical target mount path");
                std::process::exit(2);
            };
            let Some(physical) = arguments.get(index + 2) else {
                eprintln!("test driver: missing physical target mount source");
                std::process::exit(2);
            };
            mounts.push((PathBuf::from(logical), PathBuf::from(physical)));
            index += 3;
        } else if arguments[index] == "--test-control-root" {
            let Some(root) = arguments.get(index + 1) else {
                eprintln!("test driver: missing physical control root");
                std::process::exit(2);
            };
            control_root = Some(PathBuf::from(root));
            index += 2;
        } else if arguments[index] == "--test-runtime-root" {
            let Some(root) = arguments.get(index + 1) else {
                eprintln!("test driver: missing physical runtime root");
                std::process::exit(2);
            };
            runtime_root = Some(PathBuf::from(root));
            index += 2;
        } else if arguments[index] == "--test-source-root" {
            let Some(root) = arguments.get(index + 1) else {
                eprintln!("test driver: missing physical source root");
                std::process::exit(2);
            };
            source_root = Some(PathBuf::from(root));
            index += 2;
        } else {
            forwarded.push(arguments[index].clone());
            index += 1;
        }
    }
    let namespace = match TargetNamespace::from_readonly_mounts(mounts) {
        Ok(namespace) => namespace,
        Err(detail) => {
            eprintln!("test driver: invalid target mount namespace: {detail}");
            std::process::exit(2);
        }
    };
    let namespace = match (control_root, runtime_root, source_root) {
        (Some(control), Some(runtime), Some(source)) => {
            match namespace
                .with_runtime_roots(&control, &runtime)
                .and_then(|namespace| namespace.with_source_root(&source))
            {
                Ok(namespace) => namespace,
                Err(detail) => {
                    eprintln!("test driver: invalid resident mount namespace: {detail}");
                    std::process::exit(2);
                }
            }
        }
        (None, None, None) => namespace,
        _ => {
            eprintln!("test driver: control, runtime, and source roots must be provided together");
            std::process::exit(2);
        }
    };
    if forwarded.first().map(String::as_str) == Some("bootstrap-runtime") {
        std::process::exit(run_with_target_namespace(&forwarded[1..], namespace));
    }
    eprintln!("test driver: unsupported command");
    std::process::exit(2);
}
