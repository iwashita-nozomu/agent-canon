#![recursion_limit = "256"]

// @dependency-start
// contract implementation
// responsibility Provides the AgentCanon Rust CLI entrypoint.
// upstream design ../../../../../documents/design/rust-agent-tool-migration.md Rust tool migration policy
// upstream implementation lib.rs shares runtime-boundary and artifact APIs with the CLI
// downstream implementation lib.rs owns the existing private-feedback command route
// downstream implementation native_release.rs routes native release planning and publication
// downstream implementation lib.rs exposes the shared native docs command API
// downstream implementation artifacts/artifact_identity.rs exposes artifact identity materialize/verify CLI
// downstream implementation config.rs applies managed Codex context defaults while preserving TOML values
// downstream implementation dependency_headers.rs checks selected dependency manifests and typed edge syntax
// downstream implementation graph_client.rs exposes the in-process typed graph client API and native consumer CLI
// downstream implementation source_dependency_graph.rs exports tracked-source facts and source target resolution
// upstream implementation lib.rs exposes shared user-home path expansion
// downstream implementation python_cli_options.rs resolves unique argparse-compatible option prefixes
// downstream implementation semantic_responsibility.rs validates contract schemas, identities, and references
// downstream implementation responsibility_scope.rs validates tracked-path owner coverage and planned path owners
// downstream implementation python_cli_integer.rs shares Python-compatible CLI integer parsing
// downstream implementation python_text.rs shares Python-compatible Unicode string trimming
// downstream implementation historical_skill_usage.rs reads archived skill-usage history
// downstream implementation eval_accumulation_check.rs validates accumulated hook and eval results
// downstream implementation codex_runtime_summary.rs routes bounded Codex runtime summary export
// downstream implementation catalog/skill_routes.rs routes explicit skill capabilities
// @dependency-end

mod config;
mod dependency_headers;
mod dependency_manifest;
pub mod graph_client;
mod python_cli_options;
mod responsibility_scope;
mod runtime_log_archive;
mod semantic_responsibility;
mod skill_projection_registry;
pub mod source_dependency_graph;

use agent_canon::{
    catalog, codex_runtime_summary, entrypoint_composer, native_release, open_ontology,
    template_bundle,
};
use std::env;

const HELP: &str = "AgentCanon's native command line interface.

Usage: agent-canon <command> [arguments]

Commands:
  evaluate-codex-agent-roles [--root ROOT] [--runtime-root PATH] [--accumulate] [--format text|json]
  skill-dependency-map graph [options]
  knowledge|k <search|read|add|status|sync|capture>
  feedback|f <add|status|sync|capture>
  graph-client <query|context> --root <repo-root> [options] [--format json]
  source-dependency-graph [--root <repo-root> --edges-out PATH --manifests-out PATH] | resolve-targets --root ROOT --source FILE --target PATH | cycles --edges PATH --selected PATH [--scoped]
  check-dependency-headers [--root <repo-root>] [--changed] [--surface <glob>]... [paths...]
  artifact-identity [--root ROOT] <materialize ARTIFACT|verify RECORD>
  docs <links --consumer|check-bootstrap> [options]
  codex-config --source-config <path> | --remove-guidance | --rtk-home <home>
  responsibility-scope [--root <repo-root>] [--manifest <path>] [--format text|json] [--path <path>]...
  export-codex-runtime-summary [options]
  tool-catalog [--root <repo-root>] [--format text|json]
  capability-route [--capability ID] [--mode routing-only|repo-changing] [--format text|json|markdown] [--root PATH]
  route [--area AREA] [--prompt TEXT|--prompt-file PATH] [options]
  historical-skill-usage-read --path <skill_usage.jsonl>
  issue-sync [--repo OWNER/REPO] [--sync-pending|--receipt-preflight|--stage-publication-receipt] [options]
  eval-accumulation-check [--root ROOT] [--runtime-root ROOT] [--family-registry PATH] [--format text|json] [--compact-out PATH]
  formal-proof ontology <prepare|verify|preview> [options]
  check-semantic-responsibility-contract [paths...] [--root ROOT] [--template TEMPLATE] [--instance INSTANCE] [--artifact-root ARTIFACT_ROOT] [--format text|json]
  save-experiment-result-annex --raw-dir PATH [--annex-repo PATH] [options]
  check-proof-trace-alignment --trace-module PATH [options]
  repo-structure-contract [--root ROOT] [--contract PATH] [options]
  skill-shim-materializer <materialize|readback> [options]
  update-latest-result RESULT_ROOT --variant VARIANT [--result-dir PATH]
  compose-consumer-entrypoint --base <path> --specific <path> --output <path> [--source-root <path>]
  template-bundle <export|committed-tree|verify> [options]
  runtime-log-archive-git <archive command> [options]

Options:
  -h, --help     Print help
  --version      Print version";

fn main() {
    let argv: Vec<_> = env::args().skip(1).collect();
    if argv.is_empty() || (argv.len() == 1 && matches!(argv[0].as_str(), "-h" | "--help" | "help"))
    {
        println!("{HELP}");
        return;
    }

    let args = &argv[1..];
    let status = match argv[0].as_str() {
        "--version" | "version" => {
            let version =
                option_env!("AGENT_CANON_RELEASE_VERSION").unwrap_or(env!("CARGO_PKG_VERSION"));
            println!("agent-canon {version}");
            return;
        }
        "compose-consumer-entrypoint" => entrypoint_composer::run(args),
        "template-bundle" => template_bundle::run(args),
        "native-release" => native_release::run(args),
        "runtime-log-archive-git" => runtime_log_archive::run(args),
        agent_canon::eval_accumulation_check::SELECTOR => {
            agent_canon::eval_accumulation_check::run_cli(args)
        }
        "export-codex-runtime-summary" => codex_runtime_summary::run(args),
        "issue-sync" => agent_canon::issue_sync::run(args),
        "tool-catalog" => catalog::tool_catalog::run(args),
        "save-experiment-result-annex" => agent_canon::annex_retention::run(args),
        "skill-shim-materializer" => catalog::skill_materialization::run(args),
        "update-latest-result" => agent_canon::latest_result::run(args),
        "skill-dependency-map" => catalog::skill_dependency_graph::run_graph_cli(args),
        "capability-route" => catalog::skill_routes::run_capability_route(args),
        "route" => catalog::skill_routes::run_task_route(args),
        semantic_responsibility::SELECTOR => semantic_responsibility::run(args),
        "check-proof-trace-alignment" => agent_canon::check_proof_trace_alignment::run(args),
        "repo-structure-contract" => agent_canon::repo_structure_contract::run(args),
        agent_canon::codex_agent_role_eval::SELECTOR => {
            agent_canon::codex_agent_role_eval::run(args)
        }
        "check-dependency-headers" => dependency_headers::run(args),
        responsibility_scope::SELECTOR => responsibility_scope::run(args),
        "docs" => agent_canon::docs::run(args),
        "codex-config" => config::run(args),
        "graph-client" => graph_client::run(args),
        "source-dependency-graph" => source_dependency_graph::run(args),
        agent_canon::historical_skill_usage::SELECTOR => {
            agent_canon::historical_skill_usage::run(args)
        }
        "runtime-paths" => agent_canon::runtime_paths::run(args),
        "artifact-identity" => agent_canon::artifacts::artifact_identity::run(args),
        "knowledge" | "k" | "feedback" | "f" => agent_canon::private_feedback::run(&argv),
        "formal-proof" => {
            match args.first().map(String::as_str) {
                Some("ontology") => open_ontology::run(&args[1..]),
                None => open_ontology::run(args),
                Some("-h" | "--help" | "help") if args.len() == 1 => open_ontology::run(args),
                _ => {
                    eprintln!("usage: agent-canon formal-proof ontology <prepare|verify|preview> [options]");
                    2
                }
            }
        }
        _ => {
            eprintln!("agent-canon: unknown or missing command");
            eprintln!("Run 'agent-canon --help' for usage.");
            2
        }
    };
    std::process::exit(status);
}

#[cfg(test)]
mod source_dependency_tests;
