<!--
@dependency-start
contract reference
responsibility Documents the current GitHub remote boundary for the project template and standalone AgentCanon.
upstream design ../agent-canon/agent-canon-github-remote.md defines AgentCanon remote policy.
downstream design ./template-bootstrap.md consumes source-free parent bootstrap policy.
downstream design ../../agents/skills/agent-canon-update.md consumes AgentCanon source PR evidence.
@dependency-end
-->

# Template GitHub Remote

`iwashita-nozomu/project_template` is the canonical template repository and
`iwashita-nozomu/agent-canon` is the canonical standalone source repository.

## Canonical Defaults

テンプレートの正本は `https://github.com/iwashita-nozomu/project_template.git` の `main`。
編集 repo を `origin` にし、Issue/PR に repo 名を付けます。AgentCanon は
[専用の公開手順](../agent-canon/agent-canon-github-remote.md) を使い、親の submodule/vendor にしません。

## Authentication and CI

公開 source の読み取りに AgentCanon 用 token は不要。親 CI では source を mount・checkout せず、
公開の資格情報は各 host workflow に留め、共有 tool container に既定で渡しません。

## Branch Protection Baseline

両方の `main` で PR と必須チェックを要求し、force-push・削除を禁止します。
保護設定が読めない場合は `missing_or_unavailable`。AgentCanon は source PR、
親は自分の Docker、test、CI を担当します。
