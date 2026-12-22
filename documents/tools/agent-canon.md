<!--
@dependency-start
contract reference
responsibility Documents the unified Rust CLI surface and selected command contracts.
upstream implementation ../../tools/runtime/dispatch/agent-canon/src/export_agent_loop_traces.rs projects selected external runtime hook events into trace JSONL.
upstream implementation ../../tools/runtime/dispatch/agent-canon/src/hook_event_log.rs owns hook-event spool paths and Codex trace keys.
upstream implementation ../../tools/runtime/dispatch/agent-canon/src/docs.rs implements docs check, format, and check-bootstrap.
upstream implementation ../../tools/runtime/dispatch/agent-canon/src/docs.rs implements the native exact duplicate-design route.
upstream implementation ../../tools/runtime/dispatch/agent-canon/src/config.rs implements the lifecycle-only TOML context projection
downstream design ../../agents/skills/md-style-check.md routes Markdown style work to this tool.
@dependency-end
-->

# agent-canon CLI

The native CLI covers deterministic tools; see `tools/bin/agent-canon docs -h` for documentation options. Host lifecycle uses `codex-config` to project two context defaults, preserving TOML format through stdin/stdout and host atomic replacement; it is not a separate configuration route.

## Reader Map

[Task routing](route.md) owns prompt selection; the commands here cover native documentation, adopted roles and evidence projections.

## Commands

```bash
tools/bin/agent-canon docs -h
tools/bin/agent-canon docs check <paths...>
tools/bin/agent-canon docs check-bootstrap [--root <path>] [--static-seed-consumer | --source-policy PATH]
tools/bin/agent-canon template-bundle export --source-root <root> --source-ref <commit-ish> --profile static-seed --output <directory>
tools/bin/agent-canon template-bundle committed-tree --source-root <root> --source-ref <commit-ish>
tools/bin/agent-canon render-code-template --root <agent-canon-source> <template-path>
tools/bin/agent-canon run-accumulated-agent-evals --root <root> --runtime-root <external-root> --run-id <id>
tools/bin/agent-canon evaluate-codex-agent-roles --root <root> --generate-role-views [--projection live|consumer-static]
tools/bin/agent-canon evaluate-codex-agent-roles --root <root> --check-role-views [--projection live|consumer-static]
tools/bin/agent-canon skill-shim-materializer {materialize,readback} --root <root> --all
agent-canon codex-config --source-config <read-only-source-config>
tools/bin/agent-canon export-agent-loop-traces --events-dir <runtime-relative-posttooluse-dir> --trace-id <task-rep> --codex-trace-key <key> [--root <source-root>] [--runtime-root <external-root>]
```

Templates print canonical bytes to stdout; role/workflow evals capture only to the external runtime. Skill shim operations use catalog-backed native v3 materialization, scoped write/readback only.

### Agent loop trace export

Read regular JSON records from a selected runtime-relative hook spool directory (`--runtime-root` or `AGENT_CANON_RUNTIME_ROOT`). Supply unique task/repetition `--trace-id` and exact `codex_trace_key`. Only matching `PostToolUse` completed subagent invocations emit `trace_id`, `agent`, `ts` JSONL; no tool payload inspection or artifact writes. Missing identity, target/type, timestamp or matching invocation fails instead of returning a misleading empty trace. Resolve agent as `subagent_targets`, `subagent_target`, then `subagent_agent_type`; match baseline `by_agent` labels before chain comparison. Redirect stdout only to the external runtime if a trace file is needed.

`docs check` uses [Markdown providers](../design/formatting.md#markdown-execution) for lint, offline links, Pandoc AST and Mermaid rendering; it forwards provider findings/status. Native checks retain marker-depth consistency, math delimiters, workspace-absolute links, Bootstrap docs and profile drift. Checks do not rewrite Mermaid or config. Project markdownlint/lychee configs override bundled temp defaults; provider invalid-config errors leave originals untouched. With no paths, use the existing docs-gate targets. Install providers or use the shared runtime.

`docs check-bootstrap --static-seed-consumer` checks the selected exported/source-hidden tree without resolving AgentCanon source. See [static seed](export_static_seed.md#validate-a-source-free-consumer).

## 下流リポジトリの検査

製品のビルド環境から独立して、インストール済みのネイティブCLIを対象リポジトリに向けます。
`docs links --consumer` はGit管理下のMarkdownを確認します。ローカルリンクが
リポジトリ内に解決することを既存のMarkdown解析で確かめ、`lychee` で確認します。
`experiment-registry --profile cmake` は[実験登録](../experiments/experiment-registry.md#cmake-profile)
と、プロジェクトが指定したCMakeの入口を確認します。

```bash
agent-canon docs links --root "$project" --consumer
agent-canon experiment-registry --repo-root "$project" --profile cmake --cmake-entry CMakeLists.txt
agent-canon check-github-workflows --root "$project" --consumer
agent-canon docs check-bootstrap --root "$project" --source-policy source-policy.toml
```

`--consumer` は対象のGitHub Actionsワークフローを `actionlint` で検査し、
`.github/actionlint.yaml` または `.github/actionlint.yml` の設定を使います。
AgentCanon自身のPR雛形に対する検査は通常のモードが担います。

`--source-policy` は対象リポジトリ内のTOMLを読み、Gitインデックス内の持ち込みを検査します。
`source_name_pattern` はsubmodule記述、gitlinkの名前、symlinkの名前と指す先を照合する正規表現です。
`forbidden_paths` は exact file/directory、`forbidden_path_fragments` は部分文字列。`references` に対象 path・許可する個別 file・禁止文字列を置きます。書式の例は `source-policy.toml` の owner に従います。実験と製品の実行は対象プロジェクトが担当します。

`template-bundle export --profile static-seed` は許可リストの committed bytes、`committed-tree` は解決した commit と全 tree entries を返します。[検証の設計](../../agents/skills/test-design.md) と [routing](route.md) は各 owner を参照してください。

## Link repair and source mutation

`tools/bin/agent-canon docs links` is the native link audit route and does not
create `reports/broken_links.txt`; without apply it runs the canonical docs check.
The `--apply` mode requires
`--mutation-capability-json` with exactly `allowed_paths`, `purpose`,
and `authority` fields; every changed file must be within its allowed source
paths. The optional `--check` flag runs the complete docs check after rewriting.

To find design documents, use `git grep` or `rg` on titles, paths, and unique phrases.
Compare candidates with `git diff --no-index`. Move or remove files only within
an authorized change and run `docs check` afterward.
