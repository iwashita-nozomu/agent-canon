# 実験運用規約
<!--
@dependency-start
contract policy
responsibility Documents 実験運用規約 for this repository.
upstream design README.md durable document index
upstream design ../runtime/runtime-profiles-and-check-matrix.md experiment profile and validation route
upstream design ../experiments/gpu-admission-r5-source-packet.md exact managed GPU admission and source-freeze contract
@dependency-end
-->


この文書は、project-owned experiment topic と managed run の build、run、result、report
責務を分けて扱います。Native C++ source/build manifest の path と graph は
[cpp-build-layout.md](../design/cpp-build-layout.md) の selected profile に従い、この文書は固定
`cpp/experiments/` directory や target 名を導入しません。
研究の問い、数式、比較対象、逐次改造の記録方法は [agents/skills/research-workflow.md](../../agents/skills/research-workflow.md) を正本とします。
準備、実装、静的チェック、実行、結果レポートの標準手順は [agents/skills/experiment-lifecycle.md](../../agents/skills/experiment-lifecycle.md) を参照してください。

## 2. ディレクトリ構成

managed topic は `experiments/<topic>/` に置き、README に問い、比較、標準コマンド、設定、renderer、出力 schema、run_name を示します。[作成手順](../design/experiment-topic-template.md#materialization) に従って topic と registry を同じ差分で追加します。正式入口は `experiments/registry.toml` を source membership として必ず freeze し、別名・live command にフォールバックしません。run manifest は `agentcanon.experiment-run-identity/v2` の `identity=(topic, variant, run_name)` を一つ持ちます。

C++ の build/target は [CMake profile](../design/cpp-build-layout.md)、実行と result は lifecycle が所有。renderer `visualization.py` は `summary/summary.json`、`summary/cases.jsonl`、必要なログだけを読む結果確認入口で、run/test/設定の入口ではありません。

## 3. 実行原則

1 run は条件固定・出力先 1 つの fresh 実行です。partial run を正式結果に継ぎ足さず、C++ build は run と分離し result を公開しません。native run は lifecycle から `--run-name`、`--config`、`--result-root` を受けます。

formal/server run は `tools/bin/agent-canon run-managed-experiment` で起動します。Rust owner は `run_manifest.json`、`eval_manifest.json`、`artifact_manifest.json`、`command.json`、`environment.json`、`source_snapshot.json`、`config.json`、`config_source.yaml`、`run.log`、`logs/{startup.jsonl,stdout.log,stderr.log}` と exit status を保存します。追加ログは `result/<run-id>/logs/` に置き、生結果を main の入口文書に混ぜません。

canonical `run.py` と argv は fd-bound source snapshot に束縛し、snapshot の `main()` だけを fixed ff97 で実行。topic に live callable や task/cases、scheduler、Context、initializer、resource estimator、別 launch wrapper を注入させません。GPU admission は runner 構築前に full physical/MIG UUID で環境化し、CPU fallback、GPU index、UUID prefix、direct launch、compatibility route を使いません。1 scheduler、1 `StandardRunner`、1 `run(worker)`（return `None`）で completion は scheduler が保持します。

### 3.1 設定 snapshot

checked-in `experiments/<topic>/config.yaml` を正本とし、managed owner が `config.json` と `config_source.yaml` を保存します。`run_manifest.json` から source/snapshot、seed、範囲、timeout、dtype、backend、worker/allocator、flag、比較対象の実値を辿れるようにし、暗黙の closure/global/renderer/env で条件を変えません。変える値は artifact に反映します。`smoke_inner_command` / `formal_inner_command` の `{config_path}` と `EXPERIMENT_CONFIG_PATH` で渡し、script は `--config` で読み、summary に path または digest/key list を残します。

### 3.2 Make target と実行入口

`make experiment-check` は registry、`make experiment-smoke TOPIC=<topic>` と `make experiment-formal TOPIC=<topic>` は `run-managed-experiment --topic <topic> --variant <variant> --use-registered-command <variant>` を呼びます。topic alias も同じ経路を使います。直接起動は開発中の `--help`、import check、単一 case debugger に限ります。

### 3.3 禁止事項

renderer/chat/ad hoc command を正式 run の代わりにせず、process 管理、GPU 割当、timeout、signal cleanup は実験本体に再実装しません。

## 3.1 設定 snapshot

- 実験 script は `--config <path>` 引数で、runner が生成した `config.json` を読めるようにします。
- `experiments/<topic>/config.yaml` は human-authored な設定正本です。default 値は `config.yaml`、`config.json`、`config_source.yaml`、`run_manifest.json` から辿れる形にします。
- `tools/bin/agent-canon run-managed-experiment` を使う run では、managed owner が `result/<run-id>/config.json` と `result/<run-id>/config_source.yaml` を生成し、`EXPERIMENT_CONFIG_PATH` と `{config_path}` placeholder で inner command に渡します。
- YAML を正本にする topic では、`experiments/<topic>/config.yaml` を編集し、runner が run 用 snapshot を保存します。`run_manifest.json` から設定正本と run 用 snapshot を辿れるようにします。
- `experiments/registry.toml` の `smoke_inner_command` と `formal_inner_command` は `{config_path}` を含めます。
- `summary/summary.json` には、少なくとも `config_path` または config digest / config key list を残します。
- 実験中に Python closure、module global、visualization.py renderer cell state、環境変数で条件を変える場合、その値を run artifact に反映します。

## 3.2 Make target と実行入口

各 project は、実験 topic ごと、または registry topic 共通で、次の入口を `Makefile` に置きます。

```makefile
.PHONY: experiment-check experiment-smoke experiment-formal

experiment-check:
  agent-canon experiment-registry

experiment-smoke:
  tools/bin/agent-canon run-managed-experiment \
    --topic $(TOPIC) \
    --variant smoke \
    --use-registered-command smoke

experiment-formal:
  tools/bin/agent-canon run-managed-experiment \
    --topic $(TOPIC) \
    --variant formal \
    --use-registered-command formal
```

`experiments/<topic>/config.yaml` が checked-in 正本です。Make target は正式な入口として、`make experiment-smoke TOPIC=<topic>` と `make experiment-formal TOPIC=<topic>` で同じ runner 経路を再実行できるようにします。

topic 固有の target 名を置く場合も、内側では同じ managed runner を呼びます。

```makefile
.PHONY: demand-site-battery-smoke demand-site-battery-formal

demand-site-battery-smoke:
  $(MAKE) experiment-smoke TOPIC=demand_site_battery_control

demand-site-battery-formal:
  $(MAKE) experiment-formal TOPIC=demand_site_battery_control
```

直接許可するのは、開発中の `--help`、import check、単一 case の debugger 起動だけです。
正式な smoke / formal / server-side run は Make target から managed runner を通します。

## 3.3 禁止事項

- formal / server-side run を visualization.py renderer、chat、または未登録の ad hoc command だけから起動して正式 evidence にすることを禁止します。
- 実験設定を Python closure、module global、visualization.py renderer cell state、または環境変数だけに閉じ込めることを禁止します。
- `experiment_runner` を使う実験で、process 管理、GPU 割当、timeout、signal cleanup を実験本体に重複実装することを禁止します。

## 4. report と notes

各 run の report は `experiments/<topic>/report/<run-id>.md`、複数 run の比較や再利用知識は `documents/notes/experiments/` または `documents/notes/themes/`。Results と Discussion を分け、解釈と制約は同じ report で読めるようにします。

## 5. branch 方針

- 実験も既定では `main` 基準で進めます。
- branch や worktree は隔離が必要な場合だけ使います。
- branch 固有の台帳を長期保存先にしません。
