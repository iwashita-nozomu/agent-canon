# Parent Repository Audit
<!--
@dependency-start
contract design
responsibility Defines the canonical semantic-unit route for auditing an AgentCanon-consuming parent repository.
upstream design ../design/parent-repository-audit.md owns unit identity, selection, and failure semantics
upstream design ../rule/README.md owns document placement and filename rules
upstream design ../../responsibility-scope.toml owns AgentCanon path owner/class assignments
upstream implementation ../../tools/runtime/dispatch/agent-canon/src/parent_repository_audit.rs enumerates semantic units and records tracked evidence
upstream implementation ../../agents/skills/parent-repository-audit.md owns the public repair workflow
@dependency-end
-->

## Reader Map

`list` が選んだ `audit-unit/*.md` を使います。共通の修正、検証と close の境界は下記、
unit に必要な証拠と固有の完了条件は各ファイルが所有します。

## Canonical Boundary

`responsibility-scope.toml` assigns exactly one owner/class to each tracked
path. Empty glob matches are not missing paths. `repo-structure-contract.toml`
owns required/optional existence and kind. Audit units own semantic
inspection/repair/closure, not path coverage or overlap; paths are evidence,
not selectors.

## Unit Selection And Evidence

`parent-repository-audit` は unit file を POSIX lexicographic order で読み、
`Related Change Surfaces` にある `surface:<stable-id>` を semantic selector として使います。
`--surface` を省略すると全 unit、指定するとその surface を宣言する unit だけを選択します。
未知の surface は推測せず typed failure にします。

`--scope` は親 root 配下の tracked file/directory を evidence として絞るだけです。scope の
有無や path 名から unit、owner、class を決めません。AgentCanon source clone 内部は展開せず、親の tracked tree と明示された runtime/source clone
だけを tracked evidence とします。path escape、存在しない scope、親 Git 不在は fail closed
で返します。

```bash
agent-canon parent-repository-audit list \
  --root <parent-root> --format text
agent-canon parent-repository-audit list \
  --root <parent-root> --surface environment.containers --scope docker --format text
agent-canon parent-repository-audit check \
  --root <parent-root> --unit-status pass --unit-status closed --format text
```

## Unit Repair And Closure

Use the [repair loop](../../agents/skills/parent-repository-audit.md#audit-and-repair-loop).
List order is not execution priority; order dependencies/shared writes only.
Static evidence can close a unit without unrelated builds. Keep independent
units moving when blocked/deferred; record owner, blocker, attempted repair
and missing readback. Any failed/deferred unit prevents overall pass/closed.

## Stable Failures

- `agent_canon_source_root_missing`: canonical source root を解決できない。
- `parent_repository_audit_unit_invalid`: required section、surface、legacy ID uniqueness が不正。
- `parent_repository_audit_path_escape`: unit または evidence scope が owner root 外へ出る。
- `parent_repository_audit_scope_missing`: 指定 evidence scope が tracked tree に存在しない。
- `parent_repository_audit_surface_unknown`: 指定 semantic surface が unit 集合に存在しない。
- `parent_repository_audit_parent_git_missing`: 親 root が Git tracked evidence を提供できない。
- `parent_repository_audit_unit_status_failed`: failed/deferred receipt が残る。

## Change And Publication Boundary

AgentCanon 共通契約の変更は AgentCanon branch/PR、親固有 tree・finding・修正・pin は親側
branch/PR が所有します。generated report、inventory、summary、run bundle は evidence または
projection であり、unit や path owner map の代わりに判定しません。契約変更時は、その
`surface:<stable-id>` を所有する unit だけを同じ PR で更新します。
