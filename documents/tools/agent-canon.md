<!--
@dependency-start
contract reference
responsibility Documents the unified Rust CLI surface and selected command contracts.
upstream implementation ../../tools/runtime/dispatch/agent-canon/src/export_agent_loop_traces.rs projects selected external runtime hook events into trace JSONL.
upstream implementation ../../tools/runtime/dispatch/agent-canon/src/hook_event_log.rs owns hook-event spool paths and Codex trace keys.
upstream implementation ../../tools/runtime/dispatch/agent-canon/src/docs.rs implements docs check, format, and check-bootstrap.
upstream implementation ../../tools/runtime/dispatch/agent-canon/src/docs.rs implements the native exact duplicate-design route.
upstream implementation ../../tools/runtime/dispatch/agent-canon/src/entrypoint_owner_map.rs implements docs check-entrypoints.
upstream implementation ../../tools/runtime/dispatch/agent-canon/src/config.rs implements the lifecycle-only TOML context projection
downstream design ../../agents/skills/md-style-check.md routes Markdown style work to this tool.
@dependency-end
-->

# agent-canon CLI

`agent-canon` is the canonical Rust entrypoint for deterministic AgentCanon
tooling. This page covers the command families that share the wrapper.
`agent-canon docs` owns Markdown documentation formatting and adjacent checks.
`agent-canon test-design` owns resilient test-design diagnostics.
The host lifecycle invokes `codex-config` after native compilation to project
the two managed context defaults into the personal Codex config. It passes the
personal TOML through stdin and receives the format-preserving result through
stdout, which the host writes to its same-directory temporary file before the
atomic replacement. This helper does not create a separate host configuration
route.
Deterministic prompt-to-skill routing is owned by
`tools/bin/agent-canon route --prompt`.

Use `tools/bin/agent-canon docs -h` as the option contract before opening
implementation files. The help output lists commands, shared options, and
examples in a compact text block.

## Reader Map

- Owns the documented command families for the unified Rust `agent-canon`
  wrapper, especially docs checks and test-design diagnostics.
- Main path: Commands and Legacy Entrypoints.
- Read this before using `agent-canon docs` or deciding whether a legacy
  Python entrypoint should forward to the Rust wrapper.
- Boundary: prompt-to-skill routing is owned by
  `tools/bin/agent-canon route --prompt`.

## Commands

```bash
tools/bin/agent-canon docs -h
tools/bin/agent-canon docs check <paths...>
tools/bin/agent-canon docs find-redundant-designs [--design-root <path>] [--delete] [--mutation-capability-json <json>] [--runtime-root <path>] [--output <path>]
tools/bin/agent-canon docs check-entrypoints [--root <repo-root>] [--format text|json]
tools/bin/agent-canon docs check-bootstrap [--root <path>] [--static-seed-consumer | --source-policy PATH]
tools/bin/agent-canon template-bundle export --source-root <root> --source-ref <commit-ish> --profile static-seed --output <directory>
tools/bin/agent-canon template-bundle committed-tree --source-root <root> --source-ref <commit-ish>
tools/bin/agent-canon test-design check <test-paths...>
tools/bin/agent-canon render-code-template --root <agent-canon-source> <template-path>
tools/bin/agent-canon run-accumulated-agent-evals --root <root> --runtime-root <external-root> --run-id <id>
tools/bin/agent-canon check-agent-runtime-alignment --root <root>
tools/bin/agent-canon evaluate-codex-agent-roles --root <root> --generate-role-views [--projection live|consumer-static]
tools/bin/agent-canon evaluate-codex-agent-roles --root <root> --check-role-views [--projection live|consumer-static]
tools/bin/agent-canon skill-shim-materializer {check,materialize,readback} --root <root> --all
agent-canon codex-config --source-config <read-only-source-config>
tools/bin/agent-canon route --prompt "<request>" --mode routing-only --format json
tools/bin/agent-canon export-agent-loop-traces --events-dir <runtime-relative-posttooluse-dir> --trace-id <task-rep> --codex-trace-key <key> [--root <source-root>] [--runtime-root <external-root>]
```

`render-code-template` writes the selected canonical template bytes to stdout;
the caller selects a destination. `run-accumulated-agent-evals` runs the
registered native role and workflow producers and captures their output under
the external runtime owner. `skill-shim-materializer` uses the catalog-derived
native v3 owner for checks, external readback, or capability-scoped source
materialization.

### Agent loop trace export

`export-agent-loop-traces` reads one selected hook-event directory through the
read-only external runtime boundary and writes JSON Lines to stdout. The event
directory is relative to `--runtime-root` (or `AGENT_CANON_RUNTIME_ROOT`) and
must contain only regular `.json` hook event files. Supply a unique task and
repetition in `--trace-id` and the exact `codex_trace_key` recorded by that run.
For the default hook spool, select the existing per-hook event directory under
`spool/hook-events/<repo-key>/<runtime-namespace>`; the event records retain the
hook name and `codex_trace_key` needed to select `PostToolUse` events for one run
([hook event path owner](../../tools/runtime/dispatch/agent-canon/src/hook_event_log.rs)).
The exporter includes only matching `PostToolUse` events that record a
subagent invocation, and emits the fields `trace_id`, `agent`, and `ts` for the
single-agent-loop kit's trace reader. It does not inspect tool payloads or write
an artifact; redirect stdout to a file under the external runtime when the
upstream comparison script needs a `traces.jsonl` path. Missing trace identity,
agent target or type, timestamp, or matching completed invocation fails instead of
producing an empty trace that could look like no subagents were used.
The `agent` label comes from `subagent_targets`, then `subagent_target`, then
`subagent_agent_type`; verify it uses the same identifiers as `by_agent` in the
baseline results before running chain coverage.

`check` invokes the configured `markdownlint-cli2` and offline `lychee` commands
for the selected Markdown paths, parses each file with Quarto's embedded
Pandoc AST, and validates Mermaid fences with `mmdc`. Provider output and exit
status are passed through. AgentCanon retains only the checks the standard
providers do not own: per-depth unordered-marker consistency, the exact math
delimiter convention, workspace-absolute local targets, bootstrap-facing docs,
and runtime profile inventory drift. Mermaid validation renders to a temporary
directory; it never rewrites diagram source. When no path is supplied, the
command checks the repository documentation targets used by the shared docs
gate.

The native CLI includes default Markdown and link settings. A project's
`.markdownlint-cli2.jsonc` and `tools/validation/documentation/config/lychee.toml`
take precedence when present. Absent settings use temporary copies of the
bundled defaults; the command creates no configuration inside the project.
Invalid project settings are reported by the provider and remain unchanged.
The external providers themselves must be installed or supplied by the shared
runtime.

If the command contract is unclear, run `tools/bin/agent-canon docs -h` first.

`docs check-bootstrap` validates bootstrap-facing documentation and can validate
an exported static seed or source-hidden consumer root with
`--static-seed-consumer`. It reads the selected root and emits the existing
bootstrap-check findings and pass/fail markers without resolving an AgentCanon
source checkout.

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
`forbidden_paths` はファイルまたはディレクトリ、`forbidden_path_fragments` はパス名の部分文字列です。
`references` では対象パス、その中で許可する個別ファイル、禁止する文字列を指定します。

```toml
source_name_pattern = '(?i)agent[\W_]*canon'
forbidden_paths = ["vendor/agent-canon", ".agent-canon"]
forbidden_path_fragments = ["agent-canon-static-seed"]

[[references]]
paths = [".github/workflows"]
forbidden = ["vendor/agent-canon", "checkout_agent_canon_submodule"]
```

リンク検査とワークフロー検査は既存の共有ツール環境でも実行できます。
登録検査と持ち込み検査はRust製CLIが担当し、製品のビルドや実験はプロジェクトが実行します。

`template-bundle export --profile static-seed` exports the exact allowlisted
source snapshot. `template-bundle committed-tree` returns the resolved commit
and complete Git tree entries for native consumers such as the dependency graph
renderer.

`test-design check` reports missing oracle, brittle coupling, exact
mock/output/prose assertions, time coupling, unseeded randomness, and
property/metamorphic candidates. Its detailed contract lives in
[test_design.md](test_design.md).

`agent-canon route --prompt` returns the full selected `SKILLS`, `ACTIVE_SKILLS` for the
current stage, and `DEFERRED_SKILLS` for dynamic wave triggers. Use it before
broad skill-selection prose or subagent fan-out.

Use [Pandoc](../design/formatting.md#markdown-execution) to format Markdown.

`check` uses `markdownlint-cli2` and offline `lychee` for lint and links.
Quarto's Pandoc reads GitHub Flavored Markdown, and `mmdc` renders the Mermaid
blocks found in the document. The check reports Pandoc-style Mermaid fences
and unclosed `$$` display math blocks. GitHub's hosted preview uses its own
renderer. [GitHub Mermaid syntax](https://docs.github.com/en/get-started/writing-on-github/working-with-advanced-formatting/creating-diagrams)

`check-entrypoints` validates the finite root entrypoint owner-map grammar,
required owner rows and destinations, and marker ownership. It uses the same
`--root` and `--format text|json` shape as the retired checker while keeping
entrypoint grammar in its dedicated native owner.

## Link repair and source mutation

`tools/bin/agent-canon docs links` is the native link audit route and does not
create `reports/broken_links.txt`; without apply it runs the canonical docs check.
The `--apply` mode requires
`--mutation-capability-json` with exactly `allowed_paths`, `purpose`,
and `authority` fields; every changed file must be within its allowed source
paths. The optional `--check` flag runs the complete docs check after rewriting.
`docs find-redundant-designs` detects exact duplicates natively and requires an
explicit external `--runtime-root` (or the equivalent runtime environment) for
its report. Its `--delete` mode requires an explicit source mutation capability;
all deletion grants and the external report destination are admitted before
source files are removed. `docs find-similar-designs` compares design Markdown
with the native SequenceMatcher owner and writes its report to the external
runtime. `docs organize-designs` plans placements without source writes; its
`--apply` mode requires an explicit mutation capability for every target. No
documentation tool defaults output to the source checkout.
