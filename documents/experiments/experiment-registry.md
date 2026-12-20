# Experiment Registry
<!--
@dependency-start
contract reference
responsibility Documents Experiment Registry for this repository.
upstream design README.md durable document index
upstream design ./gpu-admission-r5-source-packet.md exact registry closure and frozen topic adapter contract
downstream implementation ../../tools/runtime/dispatch/agent-canon/src/experiment_registry.rs validates registry schema
downstream implementation ../../tools/runtime/dispatch/agent-canon/tests/experiment_registry_native.rs exercises the native command and controlled registry fixtures
downstream implementation ../../tools/bin/agent-canon exposes the native command
@dependency-end
-->


この文書は、`experiments/registry.toml` を使って experiment topic を集中管理する契約を定めます。
server 上でどの実験コードを正式に実行するかを、topic ごとに 1 か所へ固定するのが目的です。

## この文書の読み方

Registry owns topic, entrypoint, run identity and execution metadata. Use CMake profile only for its C++ registry.

## 役割

Topic name owns the durable entrypoint, commands and topic README renderer.
Run identity is the ordered `(topic, variant, run_name)` tuple, recorded once
as nested `agentcanon.experiment-run-identity/v2` in each manifest, report and
pointer. Branch/worktree is auxiliary. Use the
[result layout](result-log-retention-and-visualization.md#storage-classes) and
raw-only annex archive with summary/manifest checksums. No old topic-only layout
fallback in runner, publication or LATEST.

## CMake profile

`agent-canon experiment-registry --profile cmake` はC++プロジェクトの登録表を検査します。
`schema_version = 1`、`defaults.integration_branch`、`[[topic]]` の `topic` と
`topic_dir` を読み、トピック名の重複と登録先ディレクトリを確認します。

`--cmake-entry` はプロジェクト内のCMake入口を指定し、既定値は `CMakeLists.txt` です。
入口と実験ディレクトリはリポジトリ内に置きます。個別トピックのCMakeファイル、
Pythonの実行入口、出力ディレクトリの生成はプロジェクトが管理します。

## 正本ファイル

`experiments/registry.toml` is required for managed runs; absence yields
`gpu_source_path_registry_missing` before launch, with no alternative.
Each topic records `name`, `status`, `topic_dir`, `topic_readme`,
`canonical_entrypoint`, `result_root`, `report_root`, `default_variant`,
`smoke_inner_command`, `formal_inner_command`, and optional
`required_eval_artifacts` / `optional_eval_artifacts`.

The README links question, comparison, commands, settings, renderer,
output schema, run-name rules. `result_root` includes per-run logs.
Both commands require `{run_dir}` and `{config_path}` and use the
`config.yaml` snapshot. Optional placeholders: `{config_source_path}`,
`{stdout_log_path}`, `{stderr_log_path}`, `{startup_log_path}`.

Place exact `experiments/<topic>/run.py` after the Python interpreter.
The managed adapter uses resolved argv and the fd-bound snapshot's
`main()` as one ff97 case; do not recurse into a creator, runner,
scheduler or live source callable.

## branch-only topics

`[[branch_topics]]` indexes implementations retained only on a branch. Main
keeps `name`, `status`, `remote_branch`, `primary_note`, optionally
`source_commit`, `branch_note`, `branch_entrypoint` and `result_root`, not code,
notebooks, outputs or required main-tree entrypoints.

## branch / worktree metadata

Optional `active_branch`, `active_worktree`, `scope_file` and `branch_note`
describe current work, not topic identity.

## update rule

- 新しい topic を追加したら、`experiments/registry.toml` に entry を追加します。
- topic の canonical entrypoint を変えたら、registry を同じ変更で更新します。
- formal run のコマンドを変えたら、registry と topic README を同じ変更で更新します。
- 実験 topic を隔離 branch / worktree で扱う場合だけ、`active_branch` や `scope_file` を更新します。
- branch を閉じたら、stale な `active_branch` や `active_worktree` を整理します。
- branch にだけ残す実験は、main から implementation tree を削除し、
  `[[branch_topics]]` だけで辿れるようにします。

新規 topic は[作成手順](../design/experiment-topic-template.md#materialization)に従います。

実行、publication、LATEST 更新には variant を必ず明示します。

```bash
tools/bin/agent-canon run-managed-experiment --topic <topic> --variant <variant> --skip-report-init -- python3 experiments/<topic>/run.py
agent-canon save-experiment-result-annex --raw-dir experiments/<topic>/result/<run-id>/raw --annex-repo "$EXPERIMENT_RAW_ANNEX_REPO"
agent-canon update-latest-result experiments/<topic>/result --variant <variant>
```

## server 実行ルール

Project Make owns smoke/formal targets (`make experiment-smoke TOPIC=<topic>`,
`make experiment-formal TOPIC=<topic>`). Formal uses `run-managed-experiment`
and preferably `--use-registered-command formal`. Full GPU/MIG UUID admission
precedes generic runner construction; CPU, index, prefix, direct and compatibility
fallback are not formal evidence.

`run_manifest.json` links registry/config snapshots and their paths.
`config.json` holds the run dictionary/path map; `config_source.yaml` copies
topic config. `command.json` records resolved argv and cwd, `environment.json`
all keys with secret-like values redacted, `source_snapshot.json` topic/registry/
command/runner and dirty bytes, hashes, Git status.

Each run keeps wrapper `run.log` and `logs/` (startup JSONL, stdout/stderr,
tool/diagnostic logs). Missing config, spawn failure and nonzero child exit
remain failed runs in run/eval/artifact manifests and logs. The artifact
manifest covers managed files, raw, summary, logs by relative path, bytes
and SHA-256, excluding itself. Default required eval files:
`summary/summary.json`, `summary/cases.jsonl`; no root-level fallback.
The topic renderer reads raw/summary and emits figures, never launching the
formal job or owning config. No default notebook.

## validation

```bash
agent-canon experiment-registry
make experiment-check
```

この native command は、path の存在、必須 field、command の placeholder、branch / worktree metadata の妥当性を確認します。
registered command から `{config_path}` が欠ける場合も fail します。

実験実行面の検証は [experiment-lifecycle](../../agents/skills/experiment-lifecycle.md#topic-boundary)
の契約に従います。
native registry command の契約は
`tools/runtime/dispatch/agent-canon/tests/experiment_registry_native.rs` が検証します。
`tools/runtime/dispatch/agent-canon/tests/managed_experiment_native.rs` は managed CLI、source snapshot、external provider protocol、terminal coverage の契約を検証します。
この文書の説明だけの変更に runner test や formal run を要求しません。
