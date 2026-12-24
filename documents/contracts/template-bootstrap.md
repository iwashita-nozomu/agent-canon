<!--
@dependency-start
contract reference
responsibility Documents the source-free project-template clone contract and the optional static-seed consumer route.
upstream design ./static-seed-export.md static seed ownership, provenance, and exclusion contract
upstream design ./template-github-remote.md template GitHub canonical remote policy
upstream design ../../agents/skills/start-repository.md default repository-start workflow
upstream implementation ../../tools/runtime/dispatch/agent-canon/src/docs.rs `docs check-bootstrap` validates the bootstrap documentation and selected static-seed consumers
@dependency-end
-->

# Template Bootstrap

この文書は、project template を clone した後に新しい repository を使い始める default path を定めます。
clone 後の project は source-free です。初期化と validation は clone 先の project が所有し、この文書は
どの template にも存在しない script、project identity 変更、static seed を要求しません。

## Reader Map

初期化・検証は clone 先が所有します。Static seed と live integration は選択時だけ扱います。

## 1. Clone and read the project instructions

``` bash
git clone <template-repo> <your-project>
cd <your-project>
git status --short --branch
```

clone 先の README、指示、setup files に従います。slug、表示名、remote、build、
実行は文書化された場合だけ設定し、そのまま編集可能なら初期化を追加しません。

## 2. Run project-owned validation

clone 先の validation を使い、Git state から変更理由を確認します。手順がなければ
未確認として報告し、別 template や AgentCanon lifecycle を代用しません。既定は local/offline、
destination の作成・push は明示選択時のみ。

## 3. Optional static seed

[static seed](static-seed-export.md) を選んだ maintainer は allowlist を一方向 export し、
regular files と `agent-canon-static-seed.json` をレビューして
[consumer check](static-seed-export.md#source-free-consumer-validation) を実行します。
取り込み後は consumer が所有し、clone、bootstrap、CI、runtime で再生成しません。
この検査は build/test の代替でも、非採用 project に seed を追加する理由でもありません。

## 4. Live integration is separate

AgentCanon source や runtime を project に結び付ける場合は、default bootstrap の延長として扱いません。
別の明示的な architecture decision として owner boundary と validation を定めます。
