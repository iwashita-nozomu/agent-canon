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

Use the clone's README, instructions and setup files. Change slug, display
name, remote, build and execution only as documented; do not invent an
initializer for an editable clone.

## 2. Run project-owned validation

Run clone-owned validation; read back Git state to record changed paths.
If no command is documented, say it is unverified; do not substitute another
template or AgentCanon lifecycle. Local bootstrap is offline; create/push
a destination only when selected.

## 3. Optional static seed

When the maintainer chooses [static seed](static-seed-export.md), use one-way export
against the allowlist, review regular files and `agent-canon-static-seed.json` and run the
[consumer check](static-seed-export.md#source-free-consumer-validation).
The consumer owns the resulting files; clone, bootstrap, CI and runtime do
not regenerate them. The check does not replace build/test or justify adding
seed files to non-adopters.

## 4. Live integration is separate

AgentCanon source や runtime を project に結び付ける場合は、default bootstrap の延長として扱いません。
別の明示的な architecture decision として owner boundary と validation を定めます。
