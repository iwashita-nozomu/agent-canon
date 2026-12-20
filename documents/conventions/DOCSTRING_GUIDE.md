<!--
@dependency-start
contract policy
responsibility Defines the language-neutral semantic Docstring contract, its canonical template skeleton, and its language projection trace.
upstream design ../rule/README.md document filename, placement, and language rules
upstream design ../design/cpp-build-layout.md selects derived-repo native C++ target identities and build layout
upstream design ../../agents/skills/catalog.yaml selects the OOP/type-design capability owner
upstream design ../../agents/skills/skill-dependencies.yaml selects reviewer prerequisite and dependency order
downstream implementation ../../templates/README.md indexes template projection consumers and sparse Docstring boundaries
downstream design ./coding-conventions-python.md projects the contract into Python docstring syntax and public-surface rules
downstream design ./coding-conventions-cpp.md projects the contract into C++ documentation syntax and native-boundary rules
downstream implementation ../../templates/documents/design-document.template.md consumes the semantic skeleton in the reusable design template
downstream implementation ../../templates/experiments/_template/run.py projects the contract into the Python code template
downstream implementation ../../templates/experiments/_template/cases.py projects the contract into the Python module template
downstream design ../../agents/skills/python-review.md routes explicit Docstring review and semantic projection when selected
downstream design ../../agents/skills/cpp-review.md reviews C++ semantic projection when its changed-surface route is selected
downstream design ../../agents/skills/oop-type-design.md selects language-neutral responsibility and type boundaries before projection
@dependency-end
-->

# Docstring Semantic Contract

## Reader map

この文書は Docstring の [意味契約](#semantic-contract)、[skeleton](#canonical-template-skeleton)、言語別投影とレビューを所有します。

## Ownership and fixed projection paths

| responsibility | canonical owner or projection path | role |
| --- | --- | --- |
| semantic contract | [documents/conventions/DOCSTRING_GUIDE.md](DOCSTRING_GUIDE.md) | 唯一の正本 |
| canonical template skeleton | [documents/conventions/DOCSTRING_GUIDE.md#canonical-template-skeleton](DOCSTRING_GUIDE.md#canonical-template-skeleton) | 言語非依存の clause source |
| reusable document-template projection | [templates/documents/design-document.template.md](../../templates/documents/design-document.template.md) | skeleton を参照する既存 template |
| Python adapter projection | [documents/conventions/coding-conventions-python.md](coding-conventions-python.md) | Python docstring syntax / format |
| C++ adapter projection | [documents/conventions/coding-conventions-cpp.md](coding-conventions-cpp.md) | C++ documentation syntax / native format |
| Python code-template projection | `templates/experiments/_template/run.py` | runtime code への current projection |
| Python module-template projection | `templates/experiments/_template/cases.py` | module responsibility の current projection |
| Python public surface | [documents/conventions/coding-conventions-python.md](coding-conventions-python.md) | `__all__` と公開 export の owner |

`__all__` は Docstring contract の一部ではありません。Python public surface owner へ
分離し、Docstring 側では公開名、namespace、field、annotation を再掲しません。

## Semantic contract

Docstring は型名や namespace の説明ではなく、読者が実装の意味を再構築するための
最小の責務契約です。次の clause は固定欄ではなく、実装・設計との意味関係がある場合
だけ記載します。

| clause | 記載する意味 |
| --- | --- |
| responsibility | この unit が存在する責務と観測可能な目的 |
| precondition | 呼び出し側が満たすべき、コードだけでは自明でない条件 |
| postcondition | 戻り値、状態、出力について呼び出し後に成立する条件 |
| invariant | 呼び出し前後または lifecycle 中に保持される条件 |
| side effect | I/O、mutation、cache、logging、environment、randomness、subprocess 等 |
| failure semantics | exception、error code、partial effect、retry、rollback、fail-closed の意味 |
| ownership / lifetime | resource、pointer、view、callback、borrow、transfer、release の責任 |
| algorithm / design | correctness が algorithm、近似、順序、収束、数値安定性、設計 clause に依存する場合 |

次の内容は Docstring の責務ではありません。

- signature、annotation、namespace、access modifier、inheritance、field の全列挙
- compiler / type checker が既に検証する型事実
- 全引数・全属性・全 method・全例外の機械的な列挙
- 使用例の一律要求、長い narrative、実装行の逐語的な説明

## Semantic delta and non-enforcement

型、署名、名前空間、設計から読めない意味だけを記載します。既存の DIC trace、型情報、全欄や引数の再掲は不要です。責務しか追加情報がなければ、一文で完了します。省略は静的な根拠に基づく判断です。

## Reviewer decision matrix

Reviewer は module / class / function という有限の Docstring 種別から欄を選びません。
実装、design clause、observable effect の意味関係から、各 target / clause / adapter の
projection 要否を導き、既存 DIC の path / clause / evidence trace に束縛します。同一
Docstring に複数の関係が同時に成立してよく、関係がなければ追加 clause の projection
は作りません。この matrix は関係を導く decision aid であり、結果分類や文章量・欄数を
増やす checklist ではありません。

| evidence in code or design | decision relation | clause | reviewer question |
| --- | --- | --- | --- |
| state transition、mutable state、lifecycle、aggregate operation | transition changes an observable state or preserves a state rule | postcondition / invariant | 遷移後の状態と保持条件が読者に復元できるか |
| pure function with a nontrivial return、output、or result condition | result meaning is not derivable from the signature, types, or an obvious expression | postcondition | 副作用がなくても、返却結果の成立条件をコード再解析なしに判断できるか |
| file/network/database/process access、mutation、cache、logging、environment access | operation crosses or changes an external boundary | side effect | effect の owner、trigger、順序、失敗時の残存状態が分かるか |
| resource、pointer、view、iterator、callback、handle、lock、buffer | value or callback crosses a lifetime/ownership boundary | ownership / lifetime | borrow、transfer、release、alias、callback lifetime が誤読されないか |
| exception、error result、partial write、retry、rollback、timeout、fail-closed | failure changes caller action or persisted state | failure semantics | failure 条件、partial effect、retry/rollback の意味が一致するか |
| algorithm、approximation、ordering、convergence、numerical stability、proof/design clause | correctness depends on a non-obvious design choice | algorithm / design | どの設計条件を守る必要があるか、正本へ辿れるか |
| non-obvious input normalization, precondition, unit, valid range | caller obligation is not evident from the signature | precondition | 境界で守るべき条件が明示されているか |
| none of the above and no non-obvious public behavior | responsibility is sufficient; any omitted clause needs static-surface evidence | no additional clause | 不要な projection を足さず、省略根拠を trace へ残しているか |

clause の owner、partial-effect semantics、algorithm/design source、または public
contract が未確定で、実装者が Docstring で補ってはいけない場合は、既存 DIC の evidence
trace から設計 owner へ返します。

### DIC path / clause / evidence trace

既存の Design-Implementation Correspondence (DIC) record が semantic completeness の
owner です。各 function に別の materialized record schema を追加せず、DIC-004 の変更
target と clause ID、DIC-005 の forward / reverse coverage、そして validation / evidence
locator を current projection に結び付けます。

各 projection の trace は次の4点を持つ既存 DIC の対応関係として read back します。

| trace field | content | positive completion evidence |
| --- | --- | --- |
| path | repo-relative current projection path | changed-path inventory と implementation target |
| section | section、qualname、または cohesive responsibility region | projection anchor と責務境界 |
| clause | `responsibility` などの clause と `DSC-*` / DIC clause ID | forward clause mapping |
| evidence | source、static-surface、review、または canonical readback locator | reverse evidence mapping |

present、omitted、owner-returned は projection の結果分類として DIC evidence に記録
できます。omitted は static surface で意味が閉じる positive decision、owner-returned は
未確定 contract を owner に戻す positive decision です。いずれも function ごとの新しい
schema、全 function の record、固定 field の穴埋めを要求しません。

## Canonical template skeleton

この skeleton は固定全欄の form ではなく、責務と意味関係から必要な snippet を合成・
選択する language-neutral な構造です。まず responsibility を置き、reviewer decision
matrix で必要と判断された snippet だけを追加します。角括弧は optional であり、
意味関係がなければ省略します。

```text
Docstring := ResponsibilitySnippet
             [ + PreconditionSnippet ]
             [ + PostconditionSnippet ]
             [ + InvariantSnippet ]
             [ + SideEffectSnippet ]
             [ + FailureSnippet ]
             [ + OwnershipLifetimeSnippet ]
             [ + AlgorithmDesignSnippet ]

ResponsibilitySnippet      := <one concise responsibility sentence>
PreconditionSnippet        := <caller obligation not evident from static expression>
PostconditionSnippet       := <non-obvious result or state condition after the operation>
InvariantSnippet           := <state or lifecycle rule preserved across the operation>
SideEffectSnippet          := <I/O, mutation, cache, logging, environment, or randomness>
FailureSnippet             := <failure condition and partial/retry/rollback meaning>
OwnershipLifetimeSnippet  := <borrow, transfer, release, alias, or callback lifetime>
AlgorithmDesignSnippet     := <non-obvious correctness, ordering, convergence, or design rule>
```

Snippet は matrix の意味関係から選択し、同じ関係に対応する複数の snippet は必要な
範囲で合成できます。`ResponsibilitySnippet` 以外に semantic delta がなければ、生成物
は responsibility の一文だけです。空欄を埋めること、固定順序を守ること、各 snippet
を一度ずつ使うことは completion 条件ではありません。matrix で選択された結果を既存 DIC の
path / clause / evidence trace に束縛してから language adapter の syntax へ投影します。

この skeleton の reusable document-template projection target は
[templates/documents/design-document.template.md](../../templates/documents/design-document.template.md) です。そこへ semantic clause をコピー
する代わりに、contract owner と設計・実装の対応を参照します。

## Projection consumers and acceptance trace

[設計文書テンプレート](../../templates/documents/design-document.template.md)には責務・公開境界・設計根拠を、[Python](coding-conventions-python.md) には実際の qualname と副作用・失敗・状態境界を、[C++](coding-conventions-cpp.md) には [実在するヘッダ/実装の target](../design/cpp-build-layout.md) の責務と所有権・失敗を、各 adapter の形式で投影します。既存 DIC で path / section / clause / evidence と selected reviewer を結びます。native projection のために AgentCanon の C++ scaffold を新設しません。

## Language projection boundary

Python adapter は Google/NumPy/PEP 257 互換の表現と公開面、C++ adapter は Doxygen 互換の表現と ABI/header/native ownership を扱います。clause の要否や失敗・所有権の意味は変えません。

## Skill routing boundary

触れた surface に応じ、既存 changed-path route が `python_reviewer`、`cpp_reviewer`、`docs_workflow_steward` を候補にします。convention/template の文書は後者が所有します。設計前の OOP/type owner 選択だけは catalog capability と既存 route packet を使い、Docstring 専用 capability・keyword・reviewer 分岐は増やしません。

## Validation and review boundary

- Ruff D は、明示的な language-level Docstring review の存在・syntax・format signal を検証する。
- `pyright` と C++ compiler/build は、annotation、signature、namespace、header、ABI の
  static fact を検証する。
- OOP/readability checker は責務境界の signal を提供するが、clause の意味充足を判定しない。
- semantic clause の妥当性、設計との整合、side effect/failure/ownership の完全性は
  selected reviewer が判定する。
- 全引数・全属性・`Args`/`Returns` token の存在を意味契約の gate にしない。
- 実装 mechanism が存在し、なお未解決の behavior oracle がある場合だけ test design を
  追加する。Docstring prose 自体を test-first の対象にしない。

### Explicit Docstring review boundary

Docstring review は compile/runtime/graph/header correctness の必要条件ではありません。明示的な
Docstring review では、対象を限定して次の Ruff command を実行します。

```bash
ruff check \
  --config tools/validation/code/config/ruff-docstrings.toml \
  --select D <repo-relative.py>
```

AgentCanon の既定 review convention は source root 配下の
`tools/validation/code/config/ruff-docstrings.toml` で D213 を選択し、相反する D212 を無視します。
D212 と D213 を同時に要求しません。親固有の Docstring review は親 owner の別 command で実行し、
AgentCanon canonical config の authority を置き換えません。
他の active profile が選択する compiler、runtime、graph、
header、Rust、workflow、container、docs、registry、pytest、pyright などの owner gate は
それぞれの正本に従います。

### Performance and non-enforcement evaluation

評価するのは、読者が意味を再解析せず判断でき、静的表現と重複せず、言語別投影が契約を変えないことです。行数・coverage・見出し・`Args` や `Returns` の有無では判定しません。

## Positive completion and design trace

既存 DIC で、選択した clause と実装 path・section/qualname・証拠を双方向に辿ります。静的表現だけで十分な省略と未決内容の owner 返却も、根拠付きで記録できます。設計にない保証・副作用・失敗・所有権は記述せず、テンプレート、adapter、実装、レビューの対応を判断時に読む。新しい関数別 record は設けません。

| Clause | 対象と根拠 |
| --- | --- |
| DSC-01/08 | 意味契約と DIC-004..006: 本文の選択と実装・レビューの照合 |
| DSC-02/03 | [設計テンプレート](../../templates/documents/design-document.template.md)で skeleton と authority/target/acceptance を参照 |
| DSC-04/06 | [Python adapter](coding-conventions-python.md)と `templates/experiments/_template/{run,cases}.py` の実装境界 |
| DSC-05/06 | [C++ adapter](coding-conventions-cpp.md)と [build design](../design/cpp-build-layout.md) の target |
| DSC-07 | [OOP 設計](../../agents/skills/oop-type-design.md) と [Python](../../agents/skills/python-review.md)・[C++](../../agents/skills/cpp-review.md) レビューの既存経路 |
| DSC-09 | [変更時の readback](#dependencyskill-projection-readback-route) |

## Dependency/skill projection readback route

依存・Skill の投影元を変更した場合は canonical CI/static gate と、対象の依存ヘッダ・runtime alignment・routing で owner と edge を確認します。

## Mechanical checks

変更 Markdown の依存ヘッダ、formatter、docs check は読みやすさと構造の検証であり、意味契約の DIC と選択レビューを代替しません。

## References

- [Coding conventions index](README.md)
- [Python coding conventions](coding-conventions-python.md)
- [C++ coding conventions](coding-conventions-cpp.md)
- [Document rules](../rule/README.md)
