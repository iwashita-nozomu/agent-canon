<!--
@dependency-start
contract design
responsibility Defines the single schema and materializer for the catalog-defined public Codex runtime skill shims.
upstream design ../rule/README.md document naming and Japanese-content rule
upstream design ./README.md design-canon reader route
upstream design ../../agents/skills/catalog.yaml public skill identity, discovery metadata, and command owner
upstream design ../../agents/skills/skill-dependencies.yaml typed prerequisite, successor, order, routing-candidate, and parallel relations
upstream design ../../agents/canonical/skills.md public skill reader/index boundary
upstream design ./skill-tool-invocation-graph.md skill/tool identity, graph projection, and readback contract
upstream design ../../documents/codex/prompt-skill-evaluation-checklist.md fresh evaluator and report contract
downstream implementation ../../tools/runtime/dispatch/agent-canon/src/catalog/skill_routes.rs deterministic catalog-backed route consumer
downstream implementation ../../tools/runtime/dispatch/agent-canon/src/catalog/skill_dependency_graph.rs graph materializer and semantic golden producer
downstream implementation ../../tools/runtime/dispatch/agent-canon/src/runtime_alignment.rs host-discovery and catalog/shim parity checker
downstream implementation ../../tools/runtime/dispatch/agent-canon/src/catalog/skill_materialization.rs native v3 readback renderer and byte comparison
downstream implementation ../../tools/runtime/dispatch/agent-canon/src/skill_frontmatter.rs native frontmatter compatibility command
downstream implementation ../../tools/runtime/dispatch/agent-canon/src/catalog/skill_dependency_graph.rs graph projection readback checker
@dependency-end
-->

# Skill Runtime Shim Materialization

## Git delivery contract (#1296)

配布する `.codex/personal/skills/<skill>/SKILL.md` は Git 追跡ファイルです。
本文の正本は `agents/skills/<skill>.md`、metadata/route は catalog が所有します。
既存 materializer は保守者が source 変更と一緒に adapter を更新・commit するためだけに
使います。install/update/sync/prepare/launch は生成器を実行しません。利用側は Git が
配布した同じファイルを固定 directory link で読みます。個人 config は引き続き ignored です。

`~/.agents/skills` は配布 directory への固定リンクです。隔離 CODEX_HOME は
`skills/agent-canon` から同じ directory を参照し、公開 skill のファイル別一覧を管理しません。
既存の runtime-private skill と agent/config/hook の所有境界は変えません。
既存の正常なリンクは再作成せず、衝突した他者のリンク・ファイルは削除しません。
旧版が所有していたファイル別リンクは既存 manifest の移行処理で取り除きます。

Git 更新と無関係な全削除・再配置は、正しいリンクにも ENOENT の窓を作ります。
そのため runtime exchange への skill 転送とその専用処理を削除します。
原子的な世代差し替えや第二の同期器は、不要な配布機構を温存するため採用しません。
Git の checkout 自体が複数ファイル全体を原子的に更新するとは保証しません。

検証は Git 追跡された全 catalog adapter の readback、初回リンク後の Git pull による
追加・変更・削除、正常リンクの inode 維持、他者のリンク保護、runtime から生成器が
呼ばれないことです。skill の意味変更、consumer repo 移行、コンテナ全体の再設計は含めません。
以下の schema と保守者向け materialization 契約は維持し、利用時生成の契約はこの節で置き換えます。

## Reader Map

この設計は、AgentCanon の catalog-defined public skill について、Codex host が発見する
`~/.agents/skills/*/SKILL.md` の source view を一つの schema と一つの materializer から生成する
target state を定めます。実装者は先に「正本と adapter の境界」「生成 record の
field order」「移行/readback」を読み、その後に graph/route golden と
gpt-5.4-mini 評価を確認します。skill の本文は個別の
agents/skills/<skill>.md が所有し、この文書は本文の複製ではありません。

## Decision Summary

現在の public skill identity は agents/skills/catalog.yaml の全 `skill_families` 行、依存関係は
agents/skills/skill-dependencies.yaml、読者向け索引は
[agents/canonical/skills.md](../../agents/canonical/skills.md)、host discovery は bootstrap が
`~/.agents/skills` から directory link で参照する Git 追跡済み `.codex/personal/skills/<skill>/SKILL.md`
が所有します。

Wave 4 の target state は次です。

- agents/skills/<skill>.md は唯一の canonical prose owner とする。
- agents/skills/catalog.yaml は id、host discovery metadata、route identity の唯一の machine source とする。
- Skill execution uses the existing CLI/API/script/Make owner with native argv; no AgentCanon command schema, binding resolver, or packet regeneration is required.
- agents/skills/skill-dependencies.yaml の relation は唯一の dependency source
  とする。shim に relation の配列や routing policy を写さない。
- .codex/personal/skills/<skill>/SKILL.md は frontmatter、owner link、source identity、
- catalog の全 public skill を同じ schema、同じ template、同じ native materializer で生成する（`agents/skills/catalog.yaml`、`tools/runtime/dispatch/agent-canon/src/catalog/skill_materialization.rs`）。
  SKILL.md の唯一の writer は materializer である。
- shim 側には routing 実装を置かない。prompt の keyword、description の単語、
  近接 filename、shim の prose は capability、workflow、ToolCall を選ぶ authority
  ではない。全体 agent-canon route は既存の catalog/dependency の route owner として、
  catalog の既存の route identity を入力に決定論的な route output を作る。この
  Wave は triggers を追加・複製・再解釈しない。したがって「keyword routing を
  廃止する」は shim prose からの keyword matcher/classifier を廃止する、という
  所有境界であり、agent-canon route の既存 owner data を別の shim route に置き換えること
  ではない。

この設計は、実装済みの materializer、bootstrap、catalog、graph readback の責務と
更新順を定義します。adapter は保守時に生成し、source change と同じ commit で配布します。

## Scope and Non-Goals

### Scope

対象は catalog.yaml の全 public skill と、対応する全 generated target です。

~~~text
.codex/personal/skills/<skill>/SKILL.md
~~~

これは source checkout 内の Git 追跡された配布 view です。bootstrap がその directory を
`~/.agents/skills` に固定リンクし、Codex の global skill discovery に渡します。
materializer はその target だけを生成し、`.codex/config.toml` に skill の列挙や
有効化順を作りません。

### Non-Goals

- canonical skill の policy、numbered rules、例、proof、workflow prose を shim に
  再掲すること。
- routing.triggers を新しい keyword matcher、classifier、shim-side policy に
  変えること。
- skill-dependencies.yaml、agent-canon route、graph の identity を shim から再構築する
  こと。
- third-party vendor/skills adapter の symlink 契約を public skill shim に
  流用すること。
- この Wave で model、public skill id、ToolID、argument schema を
  変更すること。

## Responsibility Boundaries

| 判断 | 正本 | shim が持つもの | shim が持たないもの |
| --- | --- | --- | --- |
| skill identity / purpose | agents/skills/catalog.yaml | skill_id への参照 | 別の skill 一覧 |
| host discovery | `~/.agents/skills/*/SKILL.md` の Codex 自動探索 | name、description | 列挙 config、独自 discovery lane |
| canonical prose | agents/skills/<skill>.md | 相対 link | canonical rules のコピー |
| trigger / route identity | catalog.yaml#skill:<id>.routing と agent-canon route | route locator と route digest | trigger 配列、keyword matcher、route decision |
| dependencies | skill-dependencies.yaml | invocation locator と digest | prerequisite/successor の再掲 |
| graph identity / edge | skill_dependency_map.py の source universe | 参照用 graph locator | graph edge の再 materialize |

[agents/canonical/skills.md](../../agents/canonical/skills.md) は index/read parity の projection であり（正本: `agents/skills/catalog.yaml`）、catalog-derived な
identity source ではありません。[documents/design/skill-tool-invocation-graph.md](skill-tool-invocation-graph.md)
の graph owner はこの設計の owner/identity locator を参照できますが、shim の
Markdown template は所有しません。

## Canonical Input Record

materializer は catalog/dependency/route reader と native execution owner の戻り値を、次の
順序の `agent_canon.skill_runtime_shim.v3` record に canonicalize します。JSON の
object field order、array order、scalar normalization、digest preimage を固定し、
未定義 field、`null`、任意の policy prose、absolute path は拒否します。optional
な関係は `[]` で表し、optional key を省略しません。

~~~text
SkillRuntimeShimRecord = {
  schema, skill_id, discovery, owner, identity, render, provenance
}

schema = { id, version }
discovery = { name, description, shim_path, method }
owner = {
  canonical_doc, canonical_ref, catalog_ref, dependency_ref,
  route_ref, graph_ref
}
identity = {
  catalog_identity_digest, dependency_identity_digest, route_identity_digest
}
provenance = {
  catalog_source_digest, dependency_source_digest, canonical_doc_digest,
  materializer_id, record_digest
}
~~~

field の値は次のように固定します。

| field | 生成値と検査 |
| --- | --- |
| schema.id / schema.version | `agent_canon.skill_runtime_shim` / `3`。未知の version は fail-closed |
| skill_id | catalog の `skill_families[].id` と完全一致。lower hyphen-case |
| discovery.name | 現在の shim frontmatter の name を migration で catalog の discovery metadata に移す。skill_id と一致 |
| discovery.description | 現在の shim frontmatter の description を UTF-8/NFC の scalar として byte-preserving に catalog の discovery metadata へ移す。`purpose` の要約で置換しない |
| discovery.shim_path | .codex/personal/skills/<skill_id>/SKILL.md |
| discovery.method | `managed-global-agents-skills-discovery`。bootstrap の固定 directory link 経由で Codex の global skill 自動探索を使い、config 配列は作らない |
| identity.* | catalog、dependency、route owner の identity digest。shim は payload を複製しない |
| render.mode | 常に adapter_only。canonical prose は materialize 対象外 |
| render.template_id | skill-runtime-shim-md-v4 |
| provenance.* | repository-relative source digest、materializer identity、record digest。absolute execution path は入れない |

### Canonical serialization and digest

全 scalar は UTF-8、通常文字列は NFC、identifier は NFKC 後に lower hyphen-case
検査、改行は LF、JSON は compact、末尾改行なしとします。record の object key order は
上記の `schema,skill_id,discovery,owner,identity,render,provenance`、各 nested object は
schema block に記載した order とします。arrays は semantic order を持つものだけ source
order を維持し、その他は normalized id の昇順です。`null`、unknown key、absolute path、
YAML mapping の偶然の挿入順は digest に入りません。

record digest は、digest field を除いた canonical JSON bytes `P` に対して
`sha256("agent-canon.skill-runtime-shim.record.v3\0" || P)` とします。owner identity
digest は catalog、dependency、route owner の canonical bytes から計算します。
shim record は owner payload を複製せず、各 owner の identity digest を参照します。

materializer は owner source から `SkillRuntimeShimRecord` を組み立て、
実行結果に record digest を返します。canonical doc、route/dependency identity、
discovery、materializer/template の変更はこの record に反映されます。
起動用のファイルは discovery metadata と canonical doc への相対リンクから生成します。
readback は実ファイルを生成した内容と比較し、projection digest は skill ID と生成内容から計算します。

### Determinism and idempotent fixed point

この二つを同じ性質として扱いません。

- `determinism` は同じ source snapshot、native owner、materializer
  version、record input に対して、同じ canonical record bytes/digest、同じ generated
  content bytes、同じ catalog-sized projection digest map を返す純粋な render property です（`tools/runtime/dispatch/agent-canon/src/catalog/skill_materialization.rs`）。
- `idempotent fixed point` は実体 target に対する二回の materialize/readback protocol
  の property です。初回は legacy body から content delta が発生し得ます。初回完了後、
  source が不変なら（`tools/runtime/dispatch/agent-canon/src/catalog/skill_materialization.rs`）、二回目は同じ record digest、catalog-sized projection digest map、readback
  digest/status を返し、`content_delta_count=0`、`content_delta_paths=[]` になります。
  canonical source が変わった場合は、acceptance fixture を更新する前に全 catalog row の
  source identity と expected bytes を再構成して readback します。source snapshot digest は
  全入力の整合性を示し、`content_delta_paths` は実際に変わった shim bytes だけを示します。
  materializer は全 target を確認しますが、書き換えるのは content delta のある target だけです。その
  収束済み tree から fixture producer を二回実行し、first/second とも
  `content_delta_count=0`、`content_delta_paths=[]` を固定します。

全 catalog row の digest が更新された場合も、Git diff と個別の動作確認は
`content_delta_paths` または変更された契約に絞ります。全件 readback と global
`source_snapshot_digest` は provenance/整合性を確認するために維持します。

`agent-canon check-skill-frontmatter` は read-only native readback route です。
既存の Rust catalog/route/dependency owners から v3 record と expected shim bytes を再構成し、
tracked target と比較します。対象を書き換えず、native `skill-shim-materializer` が同じ
`skill_materialization.rs` owner の byte contract で check/materialize/readback を実行し、
既存 checker は差分 path を返します。

Checker の責務は catalog schema admission、typed route/dependency validation、v3 record と
rendered bytes の readback です。Python writer が source snapshot digest を作るために呼ぶ
skill/tool graph の design-correspondence checks は、この checker の drift 判定に使われないため
重ねて実行しません。graph と design の admission は既存 graph owner が担当します。

受入条件は `tests/agent_tools/test_skill_shim_materializer.py::test_materialize_reaches_a_fixed_point` で検証します。

~~~text
FixedPointAcceptance = {
  schema: "agent_canon.skill_runtime_shim.fixed_point",
  version: 1,
  source_snapshot_digest: hex64,
  first_run: {
    record_digests: {skill_id: hex64},
    projection_digests: {skill_id: hex64},
    readback_digest: hex64,
    content_delta_count: integer,
    content_delta_paths: string[]
  },
  second_run: {
    record_digests: {skill_id: hex64},
    projection_digests: {skill_id: hex64},
    readback_digest: hex64,
    content_delta_count: 0,
    content_delta_paths: []
  },
  equal_record_digests: true,
  equal_projection_digests: true,
  equal_readback_digest: true,
  status: "pass"
}
~~~

acceptance は record/projection/readback の各 map が catalog の skill id 集合と一致すること（`agents/skills/catalog.yaml`、`tools/runtime/dispatch/agent-canon/src/catalog/skill_materialization.rs`）、first/second
の digest map が byte-for-byte equal であること、second run の content delta がゼロ
であることを同時に検査します。per-file replace の途中停止後も、同じ materializer を
再実行した second run がこの fixed-point fixture に一致するまで accepted にしません。

discovery は host metadata の source であり、routing policy の複製ではありません。
catalog に追加する場合も既存 field の意味・順序・trigger 値を変更せず、
discovery の値は現行 frontmatter の readback から一度だけ移します。

## Exact Generated Shim

各 SKILL.md は次の順序・節だけを持ちます。実装時の template は placeholder を
出力しません。例えば `agent-orchestration` の canonical path は
`../../../../agents/skills/agent-orchestration.md` と具体化されます。
各 skill では `posixpath.relpath(owner.canonical_doc, ".codex/personal/skills/<id>")` で
同じ相対 link を計算します。

~~~markdown
---
name: <discovery.name>
description: <discovery.description>
---

<!--
@dependency-start
contract skill
responsibility Exposes <skill-id> for runtime discovery.
upstream design ../../../../agents/skills/<skill-id>.md owner
@dependency-end
-->

# <skill_id>

## Canonical Skill

Canonical workflow and policy: [agent-orchestration](../../../../agents/skills/agent-orchestration.md).

1. Read the canonical owner before applying this skill.
~~~

dependency header は discovery の責務と canonical doc への upstream を示します。

native entrypoint owner is responsible for argv, process status, output, and permission/environment semantics.
materializer 以外の writer が SKILL.md を変更したら writer-inventory failure とします。
実行時の absolute path は durable shim metadata に入りません。

## Adapter-Only / Canonical-Prose Handling

ここでの二つの状態を混同しません。

| 状態 | canonical owner | runtime file | 処理 |
| --- | --- | --- | --- |
| canonical_prose | agents/skills/<id>.md | adapter_only shim | discovery metadata、canonical link、生成された案内を保持 |
| generated_prior_schema | 以前の generated schema | adapter 節 | skill 名と生成された本文が一致する場合、旧 record comment を外した形へ再生成 |
| legacy_canonical_prose | canonical doc と重複する既存 shim prose | 生成停止 | canonical prose を adapter 節へ推測で縮退しない |
| legacy_mixed_or_unknown | 未確定 | 生成停止 | shim-only の意味を自動で canonical policy に昇格せず、blocking finding として修正 |

移行は current shim body を正規表現で keyword routing するものではありません。
旧 generated schema の判定には frontmatter の skill 名と、
旧 record comment を除いた本文の一致を使います。
受理できない block は全件 locator/digest 付き receipt に出し、一件でも存在すれば
per-file replace の前に generation を停止します。canonical prose については semantic
similarity を oracle にせず、次の `LegacyResolutionRecord` を全 block に対して作ります。

~~~text
LegacyResolutionRecord = {
  skill_id, classification, resolution, accepted_sections,
  unmatched_blocks: [{locator, digest}], reviewer_ref
}
~~

`unmatched_blocks` は adapter template に割り当てられない block の完全な locator/digest
list、`resolution` は `migrated` または `blocked` のみです。一致範囲がない、frontmatter
の owner が不明、または policy が shim-only だった場合は `blocked` とし、canonical policy
に推測で昇格させません。この receipt が旧 body と新 adapter の対応 oracle であり、単なる
`show` 行、canonical 文書の先頭 heading、LLM の類似判定は equivalence oracle ではありません。

generic prompt checklist が numbered executable instruction を要求するため、生成
adapter は上記の 1 行の numbered owner-read instruction を必ず保持します。この行は
policy の複製ではなく canonical owner を読むための実行指示です。旧 shim にある
numbered policy rule は移行 receipt を経ずに保持しません。

## Materializer Contract

予定する唯一の writer surface は次です。

~~~bash
tools/bin/agent-canon skill-shim-materializer check --root . --all
tools/bin/agent-canon skill-shim-materializer materialize --root . --all \
  --source-mutation-capability-json '{"allowed_paths":[".codex/personal/skills"],"purpose":"skill-shim-materializer","authority":"explicit-materialize"}'
tools/bin/agent-canon skill-shim-materializer readback --root . --all
~~~

materialize に渡す `SourceMutationCapability` は catalog 由来の shim subtree だけを
許可します。writer はそこでも catalog が指定した
`.codex/personal/skills/<skill_id>/SKILL.md` だけを更新します。

readback 自体は変更せず、materializer の段階は
`preflight -> classify -> bind -> render -> stage -> per-file replace -> readback`
です。directory swap と journal は採用せず、per-file replace と全件 readback だけを
runtime recovery contract とします。

1. catalog の全 public entry、canonical doc、dependency row、route owner を load する。catalog の skill id 集合との不一致、重複、欠落、unknown id は停止する。
2. catalog で宣言された route identity を使い、固定 serializer で SkillRuntimeShimRecord を作る。
   prose、keyword、近接 path から route を決めない。
3. legacy shim の全 catalog id を分類し、LegacyResolutionRecord を作る。unresolved block が
   あれば write phase に入らない。
4. 全 record をメモリ上で render し、各 target の bytes、row digest、staged readback
   を検査する。
5. 検査済みの各 target を deterministic path order で temp file に書き、同じ filesystem
   上で `os.replace` する。これは per-file atomic replace であり、全件 transaction
   ではない。
6. 実体の全 catalog target を再読込し、byte digest、frontmatter、owner refs を検査する。途中停止や一部 replace failure
   は `partial_stop` として記録し、別の recovery writer を作らず、同じ
   materializer を再実行して canonical source から全 target を収束させる。materialize
   は同じ input record に対して同じ bytes を出す idempotent operation とする。

### Failure Semantics

| failure | state | 次の判断 |
| --- | --- | --- |
| catalog_count_mismatch / missing_canonical_doc | blocked | owner/source を修復して record を再生成 |
| frontmatter_drift / shim_path_mismatch | drifted | catalog discovery metadata と target path を readback |
| unresolved_legacy_block | blocked | canonical owner を明示するまで materialize しない |
| trigger_identity_mismatch / dependency_identity_mismatch | drifted | route/dependency owner から再解決。shim prose を補修しない |
| canonical_prose_in_adapter / duplicate_policy | failed | canonical doc に戻し、shim を template から再生成 |
| absolute_locator / unknown_schema | failed | logical locator/schema に戻して readback |
| partial_stop / per_file_replace_failure | partial_stop | 同じ materializer を再実行し、catalog-derived な全 target の readback が pass するまで accepted にしない |

## Migration and Catalog-Derived Readback

移行は全件を事前検査し、catalog が指定する生成 shim だけを明示的な権限で更新します。
失敗時も復旧範囲は影響を受けた生成対象に限り、canonical skill、依存・ルート定義、
無関係なファイルは変更しません。既存の materialize/readback と
fixed-point テストで、catalog 全件の照合と、2回目の差分ゼロを確認します。

## Graph and Route Golden Preservation

shim の変更で型付き skill・edge・order・capability・routing の意味を変えません。
catalog の discovery metadata が変われば、provenance の digest は変わり得ます。
[グラフ契約](skill-tool-invocation-graph.md) と
[評価ケースの宣言](../../eval/definitions/workflow_selection_eval.toml) を参照し、
保存済みペアは native graph checker の `--artifact` で検査し、生成物は Git に登録しません。
ルート失敗は安定したエラー分類と digest で比較し、表示文の一致は要求しません。

## Prompt Token Reduction and Fresh gpt-5.4-mini Evaluation

### Token Contract

[計測マニフェスト](../../eval/definitions/skill_runtime_shim_eval.toml) と
[native producer](../../tools/runtime/dispatch/agent-canon/src/skill_shim_evaluation.rs) が正本です。
同じケースの実測 host token を対にし、欠測をゼロに置き換えません。正規化した UTF-8
バイト数と Unicode scalar 数は別に集計し、実測 token、全体削減率、ケース別の結果を混同しません。
必須の比較行や分母が欠ければ全体を合格にしません。独自 tokenizer は追加しません。

### Fresh Scenario Packets

モデルと推論設定はマニフェストを参照し、read-only の新規 evaluator に答えを含まない
1ケースだけを渡します。比較の各回は別の新規インスタンスを使い、期待ルート・成果物・過去の結果は
評価側に渡しません。カバレッジ・正本追従・誤起動・
ToolCall・レポートの妥当性は token とは別に判定し、artifact は native
`skill-shim-evaluation packets/tokens` で生成します。

## Validation Route

Wave 4 design の validation evidence は次です。

~~~bash
tools/bin/agent-canon check-agent-runtime-alignment
tools/bin/agent-canon check-skill-frontmatter --root .
tools/bin/agent-canon check-skill-tool-invocation-graph --root .
tools/bin/agent-canon evaluate-workflow-selection \
  --root . --manifest eval/definitions/workflow_selection_eval.toml \
  --report-out <run-dir>/workflow-selection.md
~~~

implementation acceptance では上記に materializer の check/readback、catalog-derived migration
receipt、route golden diff、graph readback、fresh mini packet/token
producer reports を追加します。固定点 acceptance は次の focused test で検証します。

~~~bash
python3 -m pytest \
  tests/agent_tools/test_skill_shim_materializer.py \
  -k test_materialize_fixed_point
tools/bin/agent-canon skill-shim-evaluation route-golden \
  --root . --manifest eval/definitions/workflow_selection_eval.toml \
  --output <runtime-root>/reports/route-golden.json --runtime-root <runtime-root>
tools/bin/agent-canon skill-shim-evaluation tokens \
  --root . --model gpt-5.4-mini --manifest eval/definitions/skill_runtime_shim_eval.toml \
  --host-evaluation-dir tests/fixtures/skill-runtime-shim/host-evaluations \
  --output <runtime-root>/reports/measurement.json --runtime-root <runtime-root>
~~~

上記の producer/test は native `agent-canon route` と native `skill-shim-materializer` の
既存 owner を使います。依存グラフの検査は、生成ペアを保存していない fresh clone でも実行できます。

## Evidence And Assumption Ledger

| kind | statement | evidence / owner | status |
| --- | --- | --- | --- |
| fact | public shim と canonical skill doc は catalog の skill id 集合で照合される | current find inventory、agent-canon check-agent-runtime-alignment、graph checker | observed |
| fact | graph projection の skill/command/tool/edge counts は source snapshot から生成される | `agent-canon check-skill-tool-invocation-graph --root .` | observed |
| fact | shim frontmatter は catalog-derived な全件で readback され、body size は不均一になり得る | `agent-canon check-skill-frontmatter`、catalog-sized inventory | observed |
| assumption | discovery metadata を catalog に追加しても graph semantic payload は変わらない | graph builder の skill payload は id/doc/shim/command/capability/phase だけを投影 | explicit; implementation readback required |
| assumption | Codex の `.agents/skills` 自動探索（bootstrap の固定 directory link 経由）は frontmatter を読み、fresh gpt-5.4-mini evaluator は adapter の canonical relative link を辿れる | official discovery contract、fresh packet artifact と observation reportで検証 | pending implementation eval |
| limitation | fresh clone には dependency graph DB と semantic-index cache がなく、依存 review/semantic relations は今回実行不可 | run_repo_dependency_review.sh、semantic-index output | recorded, non-blocking for design |

## Design-To-Implementation Trace

| clause | implementation owner | planned path / symbol | reverse readback |
| --- | --- | --- | --- |
| SHIM-001 one schema and fixed field order | shim materializer | tools/runtime/dispatch/agent-canon/src/catalog/skill_materialization.rs / v3 record types | schema/version/field order and canonical JSON digest |
| SHIM-002 catalog-owned discovery metadata | catalog reader | agents/skills/catalog.yaml / skill_families[].discovery | catalog-sized frontmatter pairs equal generated records |
| SHIM-003 canonical prose stays out of runtime adapter | human skill canon | agents/skills/<skill>.md and generated template | adapter links to the canonical doc and stays byte-stable across prose-only changes |
| SHIM-004 owner/dependency/route identity | route/dependency readers | `agents/skills/catalog.yaml`、`tools/runtime/dispatch/agent-canon/src/catalog/skill_routes.rs`、`tools/runtime/dispatch/agent-canon/src/catalog/skill_dependency_graph.rs` | catalog-derived route/dependency digests and semantic edge golden |
| SHIM-005b native owner preservation | graph/native-route owner | native CLI/API/script owner and [skill-tool-invocation-graph.md](skill-tool-invocation-graph.md) | native route and process guarantees remain owner-owned; no private command schema in shim |
| SHIM-006 host discovery preservation | runtime alignment | `.codex/personal/skills/*/SKILL.md`, `agent-canon check-agent-runtime-alignment` | catalog-sized shim paths、frontmatter pass、project config skill registry absent |
| SHIM-008 all-catalog migration/readback | migration route | `tools/bin/agent-canon skill-shim-materializer materialize/readback` and tests | catalog-sized row receipt, unresolved=0 |
| SHIM-009 graph/route golden | graph and route checkers | tools/runtime/dispatch/agent-canon/tests/skill_dependency_graph_native.rs, skill_dependency_graph.rs, frozen route cases | typed identity/edge/order/route equality |
| SHIM-010 token reduction | prompt eval owner | existing prompt/workflow CLIs plus native skill-shim evaluation tokens | observed host usage, UTF-8 bytes/Unicode scalars, envelope/cache observation, percentile/paired rows; metric status uses aggregate >=70% |
| SHIM-011 fresh mini usability | evaluator route | native skill-shim evaluation packets; checklist full/changed packet classes | three scenario variants in two packet classes, no prior context, fixed report grammar |
| SHIM-012 no keyword/duplicate policy | route and checker tests | route tests plus shim materializer negative tests | keyword-only route and canonical-prose-in-adapter both fail |
| SHIM-013 determinism vs fixed point | materializer acceptance | `tests/agent_tools/test_skill_shim_materializer.py::test_materialize_reaches_a_fixed_point` | first/second catalog-sized record/projection maps, readback digest equal; second content delta=0 |
| SHIM-014 route CLI error normalization | golden producer owner | `tools/runtime/dispatch/agent-canon/src/skill_shim_evaluation.rs::route_error_normalization_preserves_argparse_failure_class_and_digest` | native route argument error maps to the stable `ARGUMENT_ERROR` class and digest |
| SHIM-015 measurement artifact contract | measurement producer owner | `tools/runtime/dispatch/agent-canon/src/skill_shim_evaluation.rs tokens` and `tests/agent_tools/test_skill_shim_evaluation.py` | top-level schema/version, required non-null rows, host_input_tokens >=0, host/candidate separation |

Implementation handoff must cite SHIM-001..SHIM-015. The normal implementation diff may
contain the materializer source, command-surface source, catalog discovery metadata,
tests, and eval producer; the materializer runtime write set（`tools/runtime/dispatch/agent-canon/src/catalog/skill_materialization.rs`）remains only the `agents/skills/catalog.yaml`-generated
shim targets. Required checker/eval projections are readback artifacts, not a second runtime
writer. The handoff must not edit canonical skill prose to make the adapter look useful. Any
need to change public identity, route semantics, ToolID, argument schema, or discovery method
reopens this design before implementation.

## Structure Contract

- structure_kind: implementation-ready design specification
- audience: materializer, route/graph/checker owners, evaluator, and reviewer
- first_artifact: exact generated shim schema/table
- first_artifact_question: host discovery に必要な最小入力と canonical prose の owner は何か
- visual_plan: text-only; schema table、state table、trace table、既存 generated graph を使うため新規 Mermaid は追加しない
- document_unit: owner=[documents/design/skill-runtime-shim-materialization.md](skill-runtime-shim-materialization.md); reader=implementation and validation owners; source map=catalog/dependencies/canonical docs/graph/checklist; validation=design claims, headers, alignment, graph readback; cadence=Wave 4 implementation and future shim template changes; canonical parent=[documents/design/README.md](README.md); consumers=materializer, checkers, route, evaluator
- document_split_decision: split because this is a new owner, schema, materializer, migration route, and validation surface
- invalid_interpretations: this document is not a route keyword dictionary, not a generated graph, not permission to implement/commit, and not evidence that the planned materializer already exists
