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

- Clone 直後: 選択した project の `README.md`、`AGENTS.md`、setup files を読みます。
- 初期化と validation: project が文書化した操作だけを実行します。
- Static seed: 選択した template が配布する場合だけ、regular file として所有します。
- Live AgentCanon integration: default path とは独立した architecture choice です。

## 1. Clone and read the project instructions

``` bash
git clone <template-repo> <your-project>
cd <your-project>
git status --short --branch
```

その checkout の README、agent instructions、setup files が clone 後の操作を決めます。README が
clone をそのまま編集できる状態と定義していれば、別の初期化コマンドを追加しません。`project slug`、
表示名、destination remote、build、execution、validation の設定は、その project が手順を文書化した場合に
だけ行います。該当する手順がなければ、既定 script を推測せず未指定として扱います。

## 2. Run project-owned validation

clone 先の README、CI、Makefile などに書かれた validation を使います。実行前後の Git state を読み返し、
初期化で変更したファイルとその理由を確認します。validation command が文書化されていなければ、その点を
未確認として報告します。AgentCanon source、runtime lifecycle、または別 template の script を代用しません。

Clone 後の default bootstrap は local/offline で実行できます。destination repository の作成や push は、
その操作を明示的に選んだ場合に限ります。

## 3. Optional static seed

Template maintainer が [Static Seed Export Contract](static-seed-export.md) を選択した場合、allowlist にある
configuration を regular file として export し、`agent-canon-static-seed.json` に最小 provenance を記録します。
この operation は maintainer-owned one-way export です。取り込まれた static seed は template/consumer が所有し、
clone、bootstrap、通常 CI、product runtime は再生成しません。

Static seed を採用した consumer だけに次の structural validation を行います。

``` bash
tools/bin/agent-canon docs check-bootstrap \
  --root <static-seed-consumer-root> \
  --static-seed-consumer
```

これは seed の provenance、regular-file surface、role reference closure、および禁止 runtime surface を検査します。
この consumer validation は project の build/test validation を置き換えません。seed を採用していない project に
`.codex` files や provenance を追加する理由にはなりません。

## 4. Live integration is separate

AgentCanon source や runtime を project に結び付ける場合は、default bootstrap の延長として扱いません。
別の明示的な architecture decision として owner boundary と validation を定めます。
