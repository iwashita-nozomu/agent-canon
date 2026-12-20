<!--
@dependency-start
contract reference
responsibility Documents Remote Execution Repo Contract for this repository.
@dependency-end
-->

# Remote Execution Repo Contract

この文書は、server や orchestration layer から SSH 経由で remote execution を受けられる repo の最小契約です。
target host のセットアップ自体は利用者責務にしつつ、repo 側で揃えるべき項目だけを固定します。

## 必須

repo root の入口、`docker/Dockerfile`、`docker/packs/*.toml`、固定 commit での
再現、log/成果物の出力先。

## 推奨

default は CPU pack、必要時のみ GPU pack。README に役割を書き、
`agent-canon run-container-pack --pack ... --print-only` で確認できます。

## branch と commit の扱い

依頼時の branch は orchestration が commit SHA に解決して記録し、target はその SHA を checkout。

## Docker 契約

env・mount を含め repo 定義の Docker pack または script を使い、サーバー固有の断片に依存しません。

## artifact 契約

repo と orchestration の保管先を区別し、partial run を正式結果として扱う条件を文書化します。

## template

[Repository](../../templates/documents/remote_execution_repo.template.toml) と
[Target](../../templates/documents/remote_execution_target.template.toml) の template が正本です。
