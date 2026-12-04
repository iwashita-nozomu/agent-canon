# start-repository

<!--
@dependency-start
contract skill
responsibility Routes a fresh template clone through its selected project's documented setup and validation.
upstream design ../canonical/skills.md skill canon registry
upstream design ../../documents/contracts/template-bootstrap.md default source-free template clone contract
upstream design ../../documents/contracts/static-seed-export.md optional static-seed ownership and provenance
@dependency-end
-->

## Purpose

`git clone <template>` 後に repository を使い始める入口です。初期化と validation は選択した project の
README、instructions、setup files が所有します。clone がそのまま編集可能なら追加の初期化は必要ありません。

## Use When

- template clone から新しい repository を開始する
- project が文書化した identity、remote、setup、validation の手順を実行する
- project が static seed を提供する場合、その source-free boundary を確認する

## Read the selected project's instructions

1. Template を clone し、project root へ移動します。
2. `git status --short --branch` で初期状態を確認します。
3. その checkout の `README.md`、`AGENTS.md`、setup files を読み、記載された手順に従います。
4. Identity や remote を設定する場合は、documented command だけを使い、変更 diff を確認します。
5. Project-owned validation を実行し、未定義の validation は未確認として記録します。

存在しない script や別 template の command を推測して実行しません。

## Static seed and runtime boundary

Static seed は template が選択して提供した場合に限り通常の tracked file として所有します。clone/bootstrap 中に
再生成せず、その consumer validation は
[template-bootstrap contract](../../documents/contracts/template-bootstrap.md#3-optional-static-seed) に従います。

Clone 後の default bootstrap は source-free です。AgentCanon source checkout、runtime lifecycle、update state を
追加せず、destination repository の作成・push はその操作を明示的に選んだ場合に限ります。Live integration は
独立した architecture decision です。
