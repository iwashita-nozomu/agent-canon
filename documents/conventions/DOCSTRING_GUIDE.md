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

意味は本ガイド、構文と配置は [Python](coding-conventions-python.md) / [C++](coding-conventions-cpp.md)、利用側は [設計テンプレート](../../templates/documents/design-document.template.md) と `templates/experiments/_template/{run,cases}.py`。Python の `__all__` と公開名は Python 規約が所有し、Docstring へ再掲しません。

## Semantic contract

対象の責務・観測可能な目的を一文で示し、[判断表](#reviewer-decision-matrix)から既存コード・仕様に足りない clause だけを選びます。名前空間、継承、access modifier、署名・型や compiler/checker で分かる事実、全 field/引数/例外や長い使用例・逐語説明は要求しません。

## Semantic delta and non-enforcement

型、署名、名前空間、設計から読めない意味だけを記載します。既存の DIC trace、型情報、全欄や引数の再掲は不要です。責務しか追加情報がなければ、一文で完了します。省略は静的な根拠に基づく判断です。

## Reviewer decision matrix

| 観測できる意味 | 必要な clause |
| --- | --- |
| 呼出側の暗黙条件（単位、range、入力正規化） | `precondition` |
| 非自明な返値、出力または遷移後の状態 | `postcondition` |
| 状態・lifecycle を通じて保持する条件 | `invariant` |
| I/O・mutation・cache・logging・環境・乱数・subprocess の発生、owner、順序、失敗時残存 | `side effect` |
| 例外・エラー・部分書込み・timeout・再試行・rollback・fail-closed の意味 | `failure semantics` |
| resource/view/callback/pointer/lock 等の借用・移管・解放・alias の期間 | `ownership / lifetime` |
| アルゴリズム・近似・順序・収束・安定性・設計に依存する保証 | `algorithm / design` |

module/class/function で欄数を固定しません。自明なら責務以外を省き、根拠がなく contract を確定できないなら owner へ戻します。

### DIC path / clause / evidence trace

既存の DIC-004（target と clause）・DIC-005（forward/reverse）で repository-relative `path`、section/qualname/責務範囲の `section`、semantic clause と DSC/DIC ID の `clause`、source/static/review/readback locator の `evidence` を対応させます。`present`、静的根拠のある `omitted`、未決内容の `owner-returned` を記録可。関数ごとの schema や台帳は追加しません。

## Canonical template skeleton

言語に依らず `ResponsibilitySnippet`（責務一文）に、必要な場合だけ次を加えます: `PreconditionSnippet`、`PostconditionSnippet`、`InvariantSnippet`、`SideEffectSnippet`、`FailureSnippet`、`OwnershipLifetimeSnippet`、`AlgorithmDesignSnippet`。選ぶ意味は [判断表](#reviewer-decision-matrix)を使い、固定順、全欄、各一回の条件はありません。必要なら合成して DIC に結び、[設計テンプレート](../../templates/documents/design-document.template.md)および言語 adapter はこの正本を参照します。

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
