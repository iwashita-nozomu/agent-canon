<!--
@dependency-start
contract design
responsibility Defines the semantic responsibility contract for implementation deltas and their verification ownership.
upstream design ../rule/README.md document filename, placement, and language rules
upstream design codex-spark-implementation-routing.md implementation owner and validation route
downstream implementation ../../templates/documents/semantic-responsibility-contract.template.toml reusable empty task instance
downstream implementation ../../tools/runtime/dispatch/agent-canon/src/semantic_responsibility.rs schema, identity, and reference validator
downstream design ../../agents/COMMUNICATION_PROTOCOL.md active design packet reference
@dependency-end
-->

# Semantic Responsibility Contract

## 目的

実装前、意味の差分ごとに obligation と一次検証 owner を決めます。同じ task-local instance で設計、変更 mechanism、観測可能な assertion と oracle を照合します。tracked path は `responsibility-scope.toml` の責務で、semantic grouping は class/module/file を要求しません。

## 正本と instance

[空の template](../../templates/documents/semantic-responsibility-contract.template.toml)から作る実値 instance は、active design packet が参照する `reports/agents/<run-id>/` のみに置きます。`check-semantic-responsibility-contract` は schema・identity・reference を fail-closed で判定し、意味・実装の妥当性・レビューの合否は保証しません。

## Semantic delta

一つの semantic delta は、変更の意味を説明する `summary`、設計参照、そして次の
implementation action を持ちます。

| action | 意味 |
| --- | --- |
| `reuse` | 既存 mechanism を同じ契約のもとで使う |
| `extend` | 既存 mechanism に外部根拠のある意味を追加する |
| `replace` | 既存 mechanism を新しい mechanism に置き換える |
| `introduce` | 新しい mechanism を契約に追加する |

delta は一つ以上の obligation を持ちます。obligation は「何を満たすか」を表す
claim と、一次検証 owner、一次検証の reference を持ちます。一次検証 owner は
obligation ごとに一つだけです。supporting evidence は一次 owner の代替ではなく、
別の property または別の role を検証するときだけ記録します。同じ property/role を
別 owner で重ねません。

## Owner-local guarantee correspondence

外部から根拠付けられる authority または再現 witness を、property を成立させる mechanism transition に結びます。owner は `not_guaranteed`・failure・execution plane・tool input・一次観測・local receipt も照合します。設計文書、review/Issue/PR/approval/merge/label/handoff や既出 claim 自体は authority ではありません。

`(candidate_digest, property_ref, owner_ref, execution_plane, tool_input_locator)` は lookup tuple であり専用 registry/counter/時刻ではありません。tuple と mechanism/effect closure が一致する receipt を再利用し、mechanism/effect/dependency/input/snapshot を変えた owner と既存 DAG の到達先だけ失効を検討します。影響なしは再実行せず reuse/not-applicable。integration owner は receipt の存在、candidate/property/owner の適合と DAG の閉包だけを確かめ、同じ command を実行しません。

`verified` は owner-local 観測で承認ではなく、`advisory`、`unproven`、`refuted` は要求や終了条件を生みません。owner enum: `compiler`、`static_checker`、`design_review`、`existing_test`、`test_extension`、`new_test`、`experiment`、`formal_proof`。

## 既存 test の証跡

既存 test が一次 owner なら `contract_ref → changed_mechanism_ref → observable_assertion → decidable_oracle` を一体で記録し、旧経路の削除・非到達化・契約置換を示す `removal_witness` を結びます。単なる test の存在は witness ではありません。

## 割り当ての時点と test_designer

obligation と一次 owner は実装開始前に割り当てます。実装後に新しい検証を思いついた
ことだけで owner を差し替えません。

`test_designer` は、実装 mechanism が確立または修復された後に、static checker、
既存 checker、targeted validation では閉じない、具体的な test-owned runtime risk が
残った場合だけ起動します。起動時も未解決の oracle、specification、regression、
failure-mode を明示し、契約 instance の obligation と結び付けます。

## Hard-edge closure

grouping の前に `invariant`、`atomic_transition`、`transaction`、`lifecycle`、`effect`、`consistency`、`substitutability` の関連を閉じます。実装構造は別の設計境界、既存 owner、依存方向・検証手順で選びます。

## 完了条件

実装開始前に、active design packet から task-local instance を辿れます。instance の
各 delta は許可された action を一つ持ち、obligation は一次 owner と参照を持ち、
既存 test の obligation は上記の証跡順序と removal witness を持ちます。hard-edge
closure は全種類を明示し、semantic grouping に構造要求を含めません。これらは
checker の存在だけでなく、設計 reviewer と実装者の readback によって完了します。
