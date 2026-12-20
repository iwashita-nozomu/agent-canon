<!--
@dependency-start
contract reference
responsibility Documents the canonical standalone AgentCanon GitHub remote.
downstream design ../../agents/skills/agent-canon-update.md consumes branch/PR evidence.
downstream implementation ../../bootstrap.sh validates the source checkout locally.
@dependency-end
-->

# AgentCanon GitHub remote

`iwashita-nozomu/agent-canon` on GitHub is the canonical standalone
AgentCanon repository.

## Canonical defaults

`https://github.com/iwashita-nozomu/agent-canon.git` の `main` が正本。
1 Issue-qualified branch/PR とし、親に vendor、submodule、root projection は持ち込みません。

## Source clone and publication

親作業からは ignored の [作業用 checkout](../rule/repository-topic-clone.md) を使い、
公開前に `git remote get-url origin` と `gh repo view iwashita-nozomu/agent-canon` で確認。
対象 PR の規定経路と merged `main` の読み戻しを親側の更新より先に行います。

## Runtime and credentials

runtime は `bootstrap.sh --control-parent-root` で選び、資格情報は host GitHub
client に残します。接続失敗を記録し、隠れた clone・vendor・submodule に切り替えません。
