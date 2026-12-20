<!--
@dependency-start
contract design
responsibility Defines semantic parent-audit units while keeping path ownership canonical in responsibility-scope.toml.
upstream design ../rule/README.md document placement and Japanese prose rules
upstream design responsibility-scope-management.md owns the unique tracked-path ownership relation
upstream design ../structure/repo-structure-contract.toml owns path existence and filesystem kind
downstream design ../parent-repository-audit/README.md owns the reader route
downstream implementation ../../tools/runtime/dispatch/agent-canon/src/parent_repository_audit.rs enumerates units and evidence
downstream implementation ../../tests/agent_tools/test_parent_repository_audit.py verifies semantic selection and failure semantics
@dependency-end
-->

# 親レポ監査の設計

## Reader Map

親レポの監査は意味上の change surface で選び、path の所有・構造・runtime projection と分離します。

## Canonical Types And Invariants

各 tracked path の owner は `responsibility-scope.toml` の include/exclude でちょうど一つ。
空の glob は正常で、存在と filesystem kind は別契約です。owner checker は tracked path
を一度走査し、owner がゼロまたは複数の path を報告します。

各監査 unit は `Related Change Surfaces` に一つ以上の stable surface を宣言します。
`--surface` は unit を選び、`--scope` は tracked evidence を絞るだけです。

## Separation Of Responsibilities

| 正本 | 責務 |
| --- | --- |
| `responsibility-scope.toml` | tracked path → owner/class |
| `documents/structure/repo-structure-contract.toml` | required path → filesystem kind |
| `documents/runtime/shared-runtime-surfaces.toml` | source/view projection |
| `documents/parent-repository-audit/audit-unit/*.md` | unit の不変条件・修正・検証・完了 |
| `parent_repository_audit.rs` | unit 列挙・surface 選択・evidence receipt |

owner/class を structure に複製せず、runtime view の変更時だけ projection を更新します。

## Canonical Source And Evidence

[監査の入口](../parent-repository-audit/README.md) と unit 文書を規範とし、実装と
`test_parent_repository_audit.py` を選択・失敗の証拠とします。親の tracked tree、branch、
commit、finding、修正・readback receipt は親固有。生成 report・inventory・bundle は再生成可能です。
AgentCanon と親の公開経路は別で、互いの正本へ親固有 finding を混ぜません。

## Canonical Audit Unit Map

unit と stable surface は [監査入口](../parent-repository-audit/README.md) と
`documents/parent-repository-audit/audit-unit/*.md` が正本です。各 unit は
`Owner Responsibility`、`Invariant`、`Evidence Sources`、`Repair Route`、
`Validation`、`Close Condition`、`Related Change Surfaces`、`Legacy Migration IDs` を持ちます。

## Deterministic Execution

```bash
agent-canon parent-repository-audit list --root <parent-root> --format text
agent-canon parent-repository-audit list --root <parent-root> \
  --surface <stable-surface> --scope <tracked-evidence> --format text
agent-canon parent-repository-audit check --root <parent-root> \
  --unit-status <pass|closed|failed|deferred|blocked> --format text
```

unit file は path 昇順、surface selector は CLI の最初の出現順を保持します。未知 surface、
path escape、missing scope、invalid unit、parent Git missing は typed failure です。scope なしの
実行は全 tracked path を evidence として数えますが、coverage/overlap を再分類しません。
submodule 内部は親 tracked universe に展開しません。

unit receipt の集約は、`failed|deferred` を failed、`blocked` を blocked、全て
`pass|closed` の場合だけ closed とします。finding は owner repair、target readback、close
まで進め、blocked unit は未完了のまま次 unit へ進みます。

## Validation And Close Condition

選択された検証で、tracked path ごとの owner 一意性、空 glob 許容、owner 不在・重複の拒否、
structure の path/kind 限定、広い selector ではなく semantic surface による unit 選択、
scope による evidence 限定、全 171 legacy ID の単一 unit 割り当て、receipt 集約を確認します。

## One-Time Legacy Migration Ledger

次の表は旧 checklist から unit への一回限りの対応を保持します。実行時の owner map、path
selector、または新規項目の registry ではありません。

| Stable ID | Canonical audit unit |
| --- | --- |
| `PRA-C040` | [documents/parent-repository-audit/audit-unit/ci-hooks-skills.md](../parent-repository-audit/audit-unit/ci-hooks-skills.md) |
| `PRA-C041` | [documents/parent-repository-audit/audit-unit/ci-hooks-skills.md](../parent-repository-audit/audit-unit/ci-hooks-skills.md) |
| `PRA-C042` | [documents/parent-repository-audit/audit-unit/ci-hooks-skills.md](../parent-repository-audit/audit-unit/ci-hooks-skills.md) |
| `PRA-C047` | [documents/parent-repository-audit/audit-unit/ci-hooks-skills.md](../parent-repository-audit/audit-unit/ci-hooks-skills.md) |
| `PRA-C048` | [documents/parent-repository-audit/audit-unit/ci-hooks-skills.md](../parent-repository-audit/audit-unit/ci-hooks-skills.md) |
| `PRA-C049` | [documents/parent-repository-audit/audit-unit/ci-hooks-skills.md](../parent-repository-audit/audit-unit/ci-hooks-skills.md) |
| `PRA-C055` | [documents/parent-repository-audit/audit-unit/ci-hooks-skills.md](../parent-repository-audit/audit-unit/ci-hooks-skills.md) |
| `PRA-C092` | [documents/parent-repository-audit/audit-unit/ci-hooks-skills.md](../parent-repository-audit/audit-unit/ci-hooks-skills.md) |
| `PRA-C093` | [documents/parent-repository-audit/audit-unit/ci-hooks-skills.md](../parent-repository-audit/audit-unit/ci-hooks-skills.md) |
| `PRA-C094` | [documents/parent-repository-audit/audit-unit/ci-hooks-skills.md](../parent-repository-audit/audit-unit/ci-hooks-skills.md) |
| `PRA-C095` | [documents/parent-repository-audit/audit-unit/ci-hooks-skills.md](../parent-repository-audit/audit-unit/ci-hooks-skills.md) |
| `PRA-C096` | [documents/parent-repository-audit/audit-unit/ci-hooks-skills.md](../parent-repository-audit/audit-unit/ci-hooks-skills.md) |
| `PRA-X026` | [documents/parent-repository-audit/audit-unit/ci-hooks-skills.md](../parent-repository-audit/audit-unit/ci-hooks-skills.md) |
| `PRA-X028` | [documents/parent-repository-audit/audit-unit/ci-hooks-skills.md](../parent-repository-audit/audit-unit/ci-hooks-skills.md) |
| `PRA-X029` | [documents/parent-repository-audit/audit-unit/ci-hooks-skills.md](../parent-repository-audit/audit-unit/ci-hooks-skills.md) |
| `PRA-X030` | [documents/parent-repository-audit/audit-unit/ci-hooks-skills.md](../parent-repository-audit/audit-unit/ci-hooks-skills.md) |
| `PRA-X031` | [documents/parent-repository-audit/audit-unit/ci-hooks-skills.md](../parent-repository-audit/audit-unit/ci-hooks-skills.md) |
| `PRA-X035` | [documents/parent-repository-audit/audit-unit/ci-hooks-skills.md](../parent-repository-audit/audit-unit/ci-hooks-skills.md) |
| `PRA-X049` | [documents/parent-repository-audit/audit-unit/ci-hooks-skills.md](../parent-repository-audit/audit-unit/ci-hooks-skills.md) |
| `PRA-C052` | [documents/parent-repository-audit/audit-unit/code-type-boundaries.md](../parent-repository-audit/audit-unit/code-type-boundaries.md) |
| `PRA-C053` | [documents/parent-repository-audit/audit-unit/code-type-boundaries.md](../parent-repository-audit/audit-unit/code-type-boundaries.md) |
| `PRA-C054` | [documents/parent-repository-audit/audit-unit/code-type-boundaries.md](../parent-repository-audit/audit-unit/code-type-boundaries.md) |
| `PRA-C071` | [documents/parent-repository-audit/audit-unit/code-type-boundaries.md](../parent-repository-audit/audit-unit/code-type-boundaries.md) |
| `PRA-C072` | [documents/parent-repository-audit/audit-unit/code-type-boundaries.md](../parent-repository-audit/audit-unit/code-type-boundaries.md) |
| `PRA-C073` | [documents/parent-repository-audit/audit-unit/code-type-boundaries.md](../parent-repository-audit/audit-unit/code-type-boundaries.md) |
| `PRA-C074` | [documents/parent-repository-audit/audit-unit/code-type-boundaries.md](../parent-repository-audit/audit-unit/code-type-boundaries.md) |
| `PRA-C075` | [documents/parent-repository-audit/audit-unit/code-type-boundaries.md](../parent-repository-audit/audit-unit/code-type-boundaries.md) |
| `PRA-C076` | [documents/parent-repository-audit/audit-unit/code-type-boundaries.md](../parent-repository-audit/audit-unit/code-type-boundaries.md) |
| `PRA-C077` | [documents/parent-repository-audit/audit-unit/code-type-boundaries.md](../parent-repository-audit/audit-unit/code-type-boundaries.md) |
| `PRA-C078` | [documents/parent-repository-audit/audit-unit/code-type-boundaries.md](../parent-repository-audit/audit-unit/code-type-boundaries.md) |
| `PRA-X032` | [documents/parent-repository-audit/audit-unit/code-type-boundaries.md](../parent-repository-audit/audit-unit/code-type-boundaries.md) |
| `PRA-X033` | [documents/parent-repository-audit/audit-unit/code-type-boundaries.md](../parent-repository-audit/audit-unit/code-type-boundaries.md) |
| `PRA-X040` | [documents/parent-repository-audit/audit-unit/code-type-boundaries.md](../parent-repository-audit/audit-unit/code-type-boundaries.md) |
| `PRA-X041` | [documents/parent-repository-audit/audit-unit/code-type-boundaries.md](../parent-repository-audit/audit-unit/code-type-boundaries.md) |
| `PRA-X042` | [documents/parent-repository-audit/audit-unit/code-type-boundaries.md](../parent-repository-audit/audit-unit/code-type-boundaries.md) |
| `PRA-X043` | [documents/parent-repository-audit/audit-unit/code-type-boundaries.md](../parent-repository-audit/audit-unit/code-type-boundaries.md) |
| `PRA-X044` | [documents/parent-repository-audit/audit-unit/code-type-boundaries.md](../parent-repository-audit/audit-unit/code-type-boundaries.md) |
| `PRA-C025` | [documents/parent-repository-audit/audit-unit/dependency-integrity.md](../parent-repository-audit/audit-unit/dependency-integrity.md) |
| `PRA-C026` | [documents/parent-repository-audit/audit-unit/dependency-integrity.md](../parent-repository-audit/audit-unit/dependency-integrity.md) |
| `PRA-C027` | [documents/parent-repository-audit/audit-unit/dependency-integrity.md](../parent-repository-audit/audit-unit/dependency-integrity.md) |
| `PRA-C028` | [documents/parent-repository-audit/audit-unit/dependency-integrity.md](../parent-repository-audit/audit-unit/dependency-integrity.md) |
| `PRA-C029` | [documents/parent-repository-audit/audit-unit/dependency-integrity.md](../parent-repository-audit/audit-unit/dependency-integrity.md) |
| `PRA-C030` | [documents/parent-repository-audit/audit-unit/dependency-integrity.md](../parent-repository-audit/audit-unit/dependency-integrity.md) |
| `PRA-C031` | [documents/parent-repository-audit/audit-unit/dependency-integrity.md](../parent-repository-audit/audit-unit/dependency-integrity.md) |
| `PRA-C032` | [documents/parent-repository-audit/audit-unit/dependency-integrity.md](../parent-repository-audit/audit-unit/dependency-integrity.md) |
| `PRA-X018` | [documents/parent-repository-audit/audit-unit/dependency-integrity.md](../parent-repository-audit/audit-unit/dependency-integrity.md) |
| `PRA-X019` | [documents/parent-repository-audit/audit-unit/dependency-integrity.md](../parent-repository-audit/audit-unit/dependency-integrity.md) |
| `PRA-X020` | [documents/parent-repository-audit/audit-unit/dependency-integrity.md](../parent-repository-audit/audit-unit/dependency-integrity.md) |
| `PRA-X021` | [documents/parent-repository-audit/audit-unit/dependency-integrity.md](../parent-repository-audit/audit-unit/dependency-integrity.md) |
| `PRA-C033` | [documents/parent-repository-audit/audit-unit/docs-design-trace.md](../parent-repository-audit/audit-unit/docs-design-trace.md) |
| `PRA-C034` | [documents/parent-repository-audit/audit-unit/docs-design-trace.md](../parent-repository-audit/audit-unit/docs-design-trace.md) |
| `PRA-C035` | [documents/parent-repository-audit/audit-unit/docs-design-trace.md](../parent-repository-audit/audit-unit/docs-design-trace.md) |
| `PRA-C036` | [documents/parent-repository-audit/audit-unit/docs-design-trace.md](../parent-repository-audit/audit-unit/docs-design-trace.md) |
| `PRA-C037` | [documents/parent-repository-audit/audit-unit/docs-design-trace.md](../parent-repository-audit/audit-unit/docs-design-trace.md) |
| `PRA-C038` | [documents/parent-repository-audit/audit-unit/docs-design-trace.md](../parent-repository-audit/audit-unit/docs-design-trace.md) |
| `PRA-C039` | [documents/parent-repository-audit/audit-unit/docs-design-trace.md](../parent-repository-audit/audit-unit/docs-design-trace.md) |
| `PRA-X022` | [documents/parent-repository-audit/audit-unit/docs-design-trace.md](../parent-repository-audit/audit-unit/docs-design-trace.md) |
| `PRA-X023` | [documents/parent-repository-audit/audit-unit/docs-design-trace.md](../parent-repository-audit/audit-unit/docs-design-trace.md) |
| `PRA-X024` | [documents/parent-repository-audit/audit-unit/docs-design-trace.md](../parent-repository-audit/audit-unit/docs-design-trace.md) |
| `PRA-X025` | [documents/parent-repository-audit/audit-unit/docs-design-trace.md](../parent-repository-audit/audit-unit/docs-design-trace.md) |
| `PRA-C056` | [documents/parent-repository-audit/audit-unit/environment-containers.md](../parent-repository-audit/audit-unit/environment-containers.md) |
| `PRA-C057` | [documents/parent-repository-audit/audit-unit/environment-containers.md](../parent-repository-audit/audit-unit/environment-containers.md) |
| `PRA-C058` | [documents/parent-repository-audit/audit-unit/environment-containers.md](../parent-repository-audit/audit-unit/environment-containers.md) |
| `PRA-C059` | [documents/parent-repository-audit/audit-unit/environment-containers.md](../parent-repository-audit/audit-unit/environment-containers.md) |
| `PRA-C060` | [documents/parent-repository-audit/audit-unit/environment-containers.md](../parent-repository-audit/audit-unit/environment-containers.md) |
| `PRA-C061` | [documents/parent-repository-audit/audit-unit/environment-containers.md](../parent-repository-audit/audit-unit/environment-containers.md) |
| `PRA-C062` | [documents/parent-repository-audit/audit-unit/environment-containers.md](../parent-repository-audit/audit-unit/environment-containers.md) |
| `PRA-C063` | [documents/parent-repository-audit/audit-unit/environment-containers.md](../parent-repository-audit/audit-unit/environment-containers.md) |
| `PRA-C064` | [documents/parent-repository-audit/audit-unit/environment-containers.md](../parent-repository-audit/audit-unit/environment-containers.md) |
| `PRA-C065` | [documents/parent-repository-audit/audit-unit/environment-containers.md](../parent-repository-audit/audit-unit/environment-containers.md) |
| `PRA-C066` | [documents/parent-repository-audit/audit-unit/environment-containers.md](../parent-repository-audit/audit-unit/environment-containers.md) |
| `PRA-C067` | [documents/parent-repository-audit/audit-unit/environment-containers.md](../parent-repository-audit/audit-unit/environment-containers.md) |
| `PRA-C068` | [documents/parent-repository-audit/audit-unit/environment-containers.md](../parent-repository-audit/audit-unit/environment-containers.md) |
| `PRA-C069` | [documents/parent-repository-audit/audit-unit/environment-containers.md](../parent-repository-audit/audit-unit/environment-containers.md) |
| `PRA-C070` | [documents/parent-repository-audit/audit-unit/environment-containers.md](../parent-repository-audit/audit-unit/environment-containers.md) |
| `PRA-X036` | [documents/parent-repository-audit/audit-unit/environment-containers.md](../parent-repository-audit/audit-unit/environment-containers.md) |
| `PRA-X037` | [documents/parent-repository-audit/audit-unit/environment-containers.md](../parent-repository-audit/audit-unit/environment-containers.md) |
| `PRA-X038` | [documents/parent-repository-audit/audit-unit/environment-containers.md](../parent-repository-audit/audit-unit/environment-containers.md) |
| `PRA-X039` | [documents/parent-repository-audit/audit-unit/environment-containers.md](../parent-repository-audit/audit-unit/environment-containers.md) |
| `PRA-C001` | [documents/parent-repository-audit/audit-unit/ownership-root-views.md](../parent-repository-audit/audit-unit/ownership-root-views.md) |
| `PRA-C002` | [documents/parent-repository-audit/audit-unit/ownership-root-views.md](../parent-repository-audit/audit-unit/ownership-root-views.md) |
| `PRA-C003` | [documents/parent-repository-audit/audit-unit/ownership-root-views.md](../parent-repository-audit/audit-unit/ownership-root-views.md) |
| `PRA-C004` | [documents/parent-repository-audit/audit-unit/ownership-root-views.md](../parent-repository-audit/audit-unit/ownership-root-views.md) |
| `PRA-C005` | [documents/parent-repository-audit/audit-unit/ownership-root-views.md](../parent-repository-audit/audit-unit/ownership-root-views.md) |
| `PRA-C006` | [documents/parent-repository-audit/audit-unit/ownership-root-views.md](../parent-repository-audit/audit-unit/ownership-root-views.md) |
| `PRA-C007` | [documents/parent-repository-audit/audit-unit/ownership-root-views.md](../parent-repository-audit/audit-unit/ownership-root-views.md) |
| `PRA-C008` | [documents/parent-repository-audit/audit-unit/ownership-root-views.md](../parent-repository-audit/audit-unit/ownership-root-views.md) |
| `PRA-C009` | [documents/parent-repository-audit/audit-unit/ownership-root-views.md](../parent-repository-audit/audit-unit/ownership-root-views.md) |
| `PRA-C010` | [documents/parent-repository-audit/audit-unit/ownership-root-views.md](../parent-repository-audit/audit-unit/ownership-root-views.md) |
| `PRA-C011` | [documents/parent-repository-audit/audit-unit/ownership-root-views.md](../parent-repository-audit/audit-unit/ownership-root-views.md) |
| `PRA-C012` | [documents/parent-repository-audit/audit-unit/ownership-root-views.md](../parent-repository-audit/audit-unit/ownership-root-views.md) |
| `PRA-C013` | [documents/parent-repository-audit/audit-unit/ownership-root-views.md](../parent-repository-audit/audit-unit/ownership-root-views.md) |
| `PRA-C014` | [documents/parent-repository-audit/audit-unit/ownership-root-views.md](../parent-repository-audit/audit-unit/ownership-root-views.md) |
| `PRA-C015` | [documents/parent-repository-audit/audit-unit/ownership-root-views.md](../parent-repository-audit/audit-unit/ownership-root-views.md) |
| `PRA-C016` | [documents/parent-repository-audit/audit-unit/ownership-root-views.md](../parent-repository-audit/audit-unit/ownership-root-views.md) |
| `PRA-C017` | [documents/parent-repository-audit/audit-unit/ownership-root-views.md](../parent-repository-audit/audit-unit/ownership-root-views.md) |
| `PRA-C018` | [documents/parent-repository-audit/audit-unit/ownership-root-views.md](../parent-repository-audit/audit-unit/ownership-root-views.md) |
| `PRA-C019` | [documents/parent-repository-audit/audit-unit/ownership-root-views.md](../parent-repository-audit/audit-unit/ownership-root-views.md) |
| `PRA-C020` | [documents/parent-repository-audit/audit-unit/ownership-root-views.md](../parent-repository-audit/audit-unit/ownership-root-views.md) |
| `PRA-C021` | [documents/parent-repository-audit/audit-unit/ownership-root-views.md](../parent-repository-audit/audit-unit/ownership-root-views.md) |
| `PRA-C022` | [documents/parent-repository-audit/audit-unit/ownership-root-views.md](../parent-repository-audit/audit-unit/ownership-root-views.md) |
| `PRA-C023` | [documents/parent-repository-audit/audit-unit/ownership-root-views.md](../parent-repository-audit/audit-unit/ownership-root-views.md) |
| `PRA-C024` | [documents/parent-repository-audit/audit-unit/ownership-root-views.md](../parent-repository-audit/audit-unit/ownership-root-views.md) |
| `PRA-C087` | [documents/parent-repository-audit/audit-unit/ownership-root-views.md](../parent-repository-audit/audit-unit/ownership-root-views.md) |
| `PRA-C088` | [documents/parent-repository-audit/audit-unit/ownership-root-views.md](../parent-repository-audit/audit-unit/ownership-root-views.md) |
| `PRA-C089` | [documents/parent-repository-audit/audit-unit/ownership-root-views.md](../parent-repository-audit/audit-unit/ownership-root-views.md) |
| `PRA-C090` | [documents/parent-repository-audit/audit-unit/ownership-root-views.md](../parent-repository-audit/audit-unit/ownership-root-views.md) |
| `PRA-C091` | [documents/parent-repository-audit/audit-unit/ownership-root-views.md](../parent-repository-audit/audit-unit/ownership-root-views.md) |
| `PRA-C097` | [documents/parent-repository-audit/audit-unit/ownership-root-views.md](../parent-repository-audit/audit-unit/ownership-root-views.md) |
| `PRA-C098` | [documents/parent-repository-audit/audit-unit/ownership-root-views.md](../parent-repository-audit/audit-unit/ownership-root-views.md) |
| `PRA-C099` | [documents/parent-repository-audit/audit-unit/ownership-root-views.md](../parent-repository-audit/audit-unit/ownership-root-views.md) |
| `PRA-C100` | [documents/parent-repository-audit/audit-unit/ownership-root-views.md](../parent-repository-audit/audit-unit/ownership-root-views.md) |
| `PRA-C102` | [documents/parent-repository-audit/audit-unit/ownership-root-views.md](../parent-repository-audit/audit-unit/ownership-root-views.md) |
| `PRA-C103` | [documents/parent-repository-audit/audit-unit/ownership-root-views.md](../parent-repository-audit/audit-unit/ownership-root-views.md) |
| `PRA-C104` | [documents/parent-repository-audit/audit-unit/ownership-root-views.md](../parent-repository-audit/audit-unit/ownership-root-views.md) |
| `PRA-C105` | [documents/parent-repository-audit/audit-unit/ownership-root-views.md](../parent-repository-audit/audit-unit/ownership-root-views.md) |
| `PRA-X001` | [documents/parent-repository-audit/audit-unit/ownership-root-views.md](../parent-repository-audit/audit-unit/ownership-root-views.md) |
| `PRA-X002` | [documents/parent-repository-audit/audit-unit/ownership-root-views.md](../parent-repository-audit/audit-unit/ownership-root-views.md) |
| `PRA-X003` | [documents/parent-repository-audit/audit-unit/ownership-root-views.md](../parent-repository-audit/audit-unit/ownership-root-views.md) |
| `PRA-X004` | [documents/parent-repository-audit/audit-unit/ownership-root-views.md](../parent-repository-audit/audit-unit/ownership-root-views.md) |
| `PRA-X005` | [documents/parent-repository-audit/audit-unit/ownership-root-views.md](../parent-repository-audit/audit-unit/ownership-root-views.md) |
| `PRA-X006` | [documents/parent-repository-audit/audit-unit/ownership-root-views.md](../parent-repository-audit/audit-unit/ownership-root-views.md) |
| `PRA-X007` | [documents/parent-repository-audit/audit-unit/ownership-root-views.md](../parent-repository-audit/audit-unit/ownership-root-views.md) |
| `PRA-X008` | [documents/parent-repository-audit/audit-unit/ownership-root-views.md](../parent-repository-audit/audit-unit/ownership-root-views.md) |
| `PRA-X009` | [documents/parent-repository-audit/audit-unit/ownership-root-views.md](../parent-repository-audit/audit-unit/ownership-root-views.md) |
| `PRA-X010` | [documents/parent-repository-audit/audit-unit/ownership-root-views.md](../parent-repository-audit/audit-unit/ownership-root-views.md) |
| `PRA-X011` | [documents/parent-repository-audit/audit-unit/ownership-root-views.md](../parent-repository-audit/audit-unit/ownership-root-views.md) |
| `PRA-X012` | [documents/parent-repository-audit/audit-unit/ownership-root-views.md](../parent-repository-audit/audit-unit/ownership-root-views.md) |
| `PRA-X013` | [documents/parent-repository-audit/audit-unit/ownership-root-views.md](../parent-repository-audit/audit-unit/ownership-root-views.md) |
| `PRA-X014` | [documents/parent-repository-audit/audit-unit/ownership-root-views.md](../parent-repository-audit/audit-unit/ownership-root-views.md) |
| `PRA-X015` | [documents/parent-repository-audit/audit-unit/ownership-root-views.md](../parent-repository-audit/audit-unit/ownership-root-views.md) |
| `PRA-X016` | [documents/parent-repository-audit/audit-unit/ownership-root-views.md](../parent-repository-audit/audit-unit/ownership-root-views.md) |
| `PRA-X017` | [documents/parent-repository-audit/audit-unit/ownership-root-views.md](../parent-repository-audit/audit-unit/ownership-root-views.md) |
| `PRA-X047` | [documents/parent-repository-audit/audit-unit/ownership-root-views.md](../parent-repository-audit/audit-unit/ownership-root-views.md) |
| `PRA-X048` | [documents/parent-repository-audit/audit-unit/ownership-root-views.md](../parent-repository-audit/audit-unit/ownership-root-views.md) |
| `PRA-X050` | [documents/parent-repository-audit/audit-unit/ownership-root-views.md](../parent-repository-audit/audit-unit/ownership-root-views.md) |
| `PRA-X051` | [documents/parent-repository-audit/audit-unit/ownership-root-views.md](../parent-repository-audit/audit-unit/ownership-root-views.md) |
| `PRA-X052` | [documents/parent-repository-audit/audit-unit/ownership-root-views.md](../parent-repository-audit/audit-unit/ownership-root-views.md) |
| `PRA-X053` | [documents/parent-repository-audit/audit-unit/ownership-root-views.md](../parent-repository-audit/audit-unit/ownership-root-views.md) |
| `PRA-M01` | [documents/parent-repository-audit/audit-unit/templates-generated-boundaries.md](../parent-repository-audit/audit-unit/templates-generated-boundaries.md) |
| `PRA-M02` | [documents/parent-repository-audit/audit-unit/templates-generated-boundaries.md](../parent-repository-audit/audit-unit/templates-generated-boundaries.md) |
| `PRA-M03` | [documents/parent-repository-audit/audit-unit/templates-generated-boundaries.md](../parent-repository-audit/audit-unit/templates-generated-boundaries.md) |
| `PRA-M04` | [documents/parent-repository-audit/audit-unit/templates-generated-boundaries.md](../parent-repository-audit/audit-unit/templates-generated-boundaries.md) |
| `PRA-M05` | [documents/parent-repository-audit/audit-unit/templates-generated-boundaries.md](../parent-repository-audit/audit-unit/templates-generated-boundaries.md) |
| `PRA-M06` | [documents/parent-repository-audit/audit-unit/templates-generated-boundaries.md](../parent-repository-audit/audit-unit/templates-generated-boundaries.md) |
| `PRA-M07` | [documents/parent-repository-audit/audit-unit/templates-generated-boundaries.md](../parent-repository-audit/audit-unit/templates-generated-boundaries.md) |
| `PRA-M08` | [documents/parent-repository-audit/audit-unit/templates-generated-boundaries.md](../parent-repository-audit/audit-unit/templates-generated-boundaries.md) |
| `PRA-C043` | [documents/parent-repository-audit/audit-unit/templates-generated-boundaries.md](../parent-repository-audit/audit-unit/templates-generated-boundaries.md) |
| `PRA-C044` | [documents/parent-repository-audit/audit-unit/templates-generated-boundaries.md](../parent-repository-audit/audit-unit/templates-generated-boundaries.md) |
| `PRA-C045` | [documents/parent-repository-audit/audit-unit/templates-generated-boundaries.md](../parent-repository-audit/audit-unit/templates-generated-boundaries.md) |
| `PRA-C046` | [documents/parent-repository-audit/audit-unit/templates-generated-boundaries.md](../parent-repository-audit/audit-unit/templates-generated-boundaries.md) |
| `PRA-C079` | [documents/parent-repository-audit/audit-unit/templates-generated-boundaries.md](../parent-repository-audit/audit-unit/templates-generated-boundaries.md) |
| `PRA-C080` | [documents/parent-repository-audit/audit-unit/templates-generated-boundaries.md](../parent-repository-audit/audit-unit/templates-generated-boundaries.md) |
| `PRA-C081` | [documents/parent-repository-audit/audit-unit/templates-generated-boundaries.md](../parent-repository-audit/audit-unit/templates-generated-boundaries.md) |
| `PRA-C082` | [documents/parent-repository-audit/audit-unit/templates-generated-boundaries.md](../parent-repository-audit/audit-unit/templates-generated-boundaries.md) |
| `PRA-C083` | [documents/parent-repository-audit/audit-unit/templates-generated-boundaries.md](../parent-repository-audit/audit-unit/templates-generated-boundaries.md) |
| `PRA-C084` | [documents/parent-repository-audit/audit-unit/templates-generated-boundaries.md](../parent-repository-audit/audit-unit/templates-generated-boundaries.md) |
| `PRA-C085` | [documents/parent-repository-audit/audit-unit/templates-generated-boundaries.md](../parent-repository-audit/audit-unit/templates-generated-boundaries.md) |
| `PRA-C086` | [documents/parent-repository-audit/audit-unit/templates-generated-boundaries.md](../parent-repository-audit/audit-unit/templates-generated-boundaries.md) |
| `PRA-C101` | [documents/parent-repository-audit/audit-unit/templates-generated-boundaries.md](../parent-repository-audit/audit-unit/templates-generated-boundaries.md) |
| `PRA-C106` | [documents/parent-repository-audit/audit-unit/templates-generated-boundaries.md](../parent-repository-audit/audit-unit/templates-generated-boundaries.md) |
| `PRA-C107` | [documents/parent-repository-audit/audit-unit/templates-generated-boundaries.md](../parent-repository-audit/audit-unit/templates-generated-boundaries.md) |
| `PRA-C108` | [documents/parent-repository-audit/audit-unit/templates-generated-boundaries.md](../parent-repository-audit/audit-unit/templates-generated-boundaries.md) |
| `PRA-C109` | [documents/parent-repository-audit/audit-unit/templates-generated-boundaries.md](../parent-repository-audit/audit-unit/templates-generated-boundaries.md) |
| `PRA-C110` | [documents/parent-repository-audit/audit-unit/templates-generated-boundaries.md](../parent-repository-audit/audit-unit/templates-generated-boundaries.md) |
| `PRA-X027` | [documents/parent-repository-audit/audit-unit/templates-generated-boundaries.md](../parent-repository-audit/audit-unit/templates-generated-boundaries.md) |
| `PRA-X045` | [documents/parent-repository-audit/audit-unit/templates-generated-boundaries.md](../parent-repository-audit/audit-unit/templates-generated-boundaries.md) |
| `PRA-X046` | [documents/parent-repository-audit/audit-unit/templates-generated-boundaries.md](../parent-repository-audit/audit-unit/templates-generated-boundaries.md) |
| `PRA-C050` | [documents/parent-repository-audit/audit-unit/tests-and-oracles.md](../parent-repository-audit/audit-unit/tests-and-oracles.md) |
| `PRA-C051` | [documents/parent-repository-audit/audit-unit/tests-and-oracles.md](../parent-repository-audit/audit-unit/tests-and-oracles.md) |
| `PRA-X034` | [documents/parent-repository-audit/audit-unit/tests-and-oracles.md](../parent-repository-audit/audit-unit/tests-and-oracles.md) |

全 ID は unit file 側にも一度だけ存在し、test がこの対応の全単射を readback します。
