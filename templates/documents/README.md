<!--
@dependency-start
contract reference
responsibility Documents Templates for this repository.
upstream design ../../documents/rule/README.md document filename, placement, and language rules
downstream implementation ./github/README.md GitHub template source and checked-in standalone target map
downstream implementation ../experiments/_template/README.md runnable experiment topic planning contract
downstream implementation ../experiments/_template/provenance.toml machine-readable provenance contract
@dependency-end
-->

# Templates

このディレクトリは、reader-facing な canonical template の owner です。filename は英語、
本文は日本語とし、実値は各利用 repo、topic、host、GitHub event へ投影します。実値を
この階層へ戻して別の正本にしません。

## 含む内容

| surface | canonical path | natural format | role |
| --- | --- | --- | --- |
| design document | [design-document.template.md](design-document.template.md) | Markdown | 設計の目的、責務、公開境界、判断と根拠 |
| semantic responsibility contract | `semantic-responsibility-contract.template.toml` | TOML | run-local semantic delta、obligation、一次検証 owner、hard-edge closure |
| README | [README.template.md](README.template.md) | Markdown | 目的、構成、責務、正本への参照 |
| experiment topic scaffold | `../experiments/_template/` | directory + Python/Markdown/TOML | plan、resource/GPU、run/result provenance、accepted failure、reproducibility |
| GitHub Issue | `github/issue/*.yml` | GitHub Issue Form YAML | observed facts、reproduction、owner、impact、options、acceptance、non-goal |
| GitHub PR | [github/pull-request/agent_canon.md](github/pull-request/agent_canon.md) | GitHub Markdown template | essence、dependency closure、head/review/validation/artifact/cleanup evidence |

[GitHub 様式](github/README.md)に従い、standalone の対応ファイルと同時更新します。
派生先の GitHub 設定は派生先が所有します。

## Remote Execution

SSH 接続先には `remote_execution_target.template.toml`、clone URL と実行 profile には `remote_execution_repo.template.toml` を使います。

## Server Host

[インベントリ](server_host_inventory.template.md)に準備状況、`server_runtime_layout.template.toml` にパス・mount・builder を記録します。

## Rule

キーの意味変更は関連設計と同時に行います。実値や実行記録はここに置かず、説明用の例は匿名化します。
