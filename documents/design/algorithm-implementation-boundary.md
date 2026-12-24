<!--
@dependency-start
contract policy
responsibility Documents アルゴリズム数理・実装境界方針 for this repository.
upstream design ./README.md durable document index
upstream design ../conventions/REVIEW_PROCESS.md review gate for equation/spec alignment
upstream design ../experiments/experiment-critical-review.md mathematical validity review
upstream design ../../agents/skills/research-workflow.md research workflow equation-to-code mapping
upstream design ../conventions/coding-conventions-python.md Python implementation policy entrypoint
upstream design ../conventions/coding-conventions-cpp.md C++ implementation policy entrypoint
upstream implementation ../../bootstrap.sh standalone runtime entrypoint
@dependency-end
-->

# アルゴリズム数理・実装境界方針

この文書は、アルゴリズムの数理上の分解と実装上の module / function / class / API 境界を一致させるための共通方針です。
対象は、数式、擬似コード、仕様記述、method contract、数値法、最適化、シミュレーション、推論、変換 pipeline を伴うすべての実装です。

## 基本原則

module/function/class/API は確定した数理・仕様・状態の写像とします。class/helper の前に式、変数、制約、仮定、遷移を割り当て、近似、省略、guard、代替、cache、vectorization、並列化を記録します。動作や性能だけでは対応を示せず、数理・近似・構造の差は区別します。

## 実装前に固定する境界

対象の集合・空間・変数・状態・目的・制約・単位、入出力の shape/dtype/range/error、状態の変異・導出・cache・乱数・ownership、更新/変換/停止/収束/初期・境界条件、近似・安定性・conditioning・dtype の仮定、非数理側の I/O・serialization・logging・CLI・並列/adapter を固定します。仕様が自然言語ならその項目を式の代わりに使います。境界が未決なら実装しません。

## Boundary Map

設計 artifact には、少なくとも次の表を置きます。

| Math / Spec Item | Implementation Boundary | Inputs | Outputs | State Owner | Approximation / Omission / Guard | Validation |
| ---------------- | ----------------------- | ------ | ------- | ----------- | -------------------------------- | ---------- |
| 式、制約、変数、仮定、仕様項目 | path と module / function / class / method | shape、dtype、unit | shape、dtype、unit | state を保持する boundary | 近似、省略、guard、alternate route | test、reference、review evidence |

この表は reader と reviewer が数理から code へ辿るための正本です。
実装者の頭の中にだけある対応や、実装後に説明を合わせる後付け mapping は不可です。

## 境界設計ルール

多対一は合成理由、一対多は分割軸と中間表現を示します。I/O・runtime 等は非数理境界に分離し、最適化/batching/memoization が構造だけか近似を変えるかを明示します。API は数理 object と lifecycle を隠し過ぎず、型・docstring・test に必要な invariant を出します。class は数理 entity、protocol、state owner、adapter のいずれかを担います。

## 変更種別

変更計画と review artifact では、各差分を次のどれかに分類します。

- `Mathematical Change`: 目的関数、制約、更新式、停止条件、仮定、定義域、単位を変える。
- `Numerical Change`: 離散化、近似、solver、tolerance、dtype、stability guard を変える。
- `Implementation Boundary Change`: module、function、class、state ownership、cache、data flow を変える。
- `API / Runtime Change`: CLI、serialization、config、parallel runtime、external boundary を変える。
- `Test / Evidence Change`: reference case、property test、analytical solution、snapshot、report を変える。

差分は影響する変更種別を明示し、分離できる場合は個別に検証します。依存関係上同じ iteration に複数種別が必要な場合は、それぞれの境界と validation を区別して記録します。

## テストとレビュー

アルゴリズム実装の validation は、次を分けます。

- `Boundary Mapping Review:` Boundary Map の全項目に実装 boundary があり、逆に実装 boundary が未対応の数理責務を持っていないこと。
- `Reference Correctness:` analytical solution、trusted implementation、small hand-computable case、既知解との比較。
- `Invariant Test:` shape、dtype、unit、conservation、monotonicity、symmetry、bounds、state lifecycle。
- `Numerical Risk Test:` tolerance、conditioning、overflow / underflow、boundary condition、dtype 差。
- `Runtime Evidence:` smoke、benchmark、throughput、memory、profiling。

runtime evidence は最後の分類であり、前四つの代替ではありません。
reviewer は、run が通っていても Boundary Map と implementation がズレていれば `fix now` とします。

## Closeout 条件

変更後の境界を [Boundary Map](#boundary-map) と両方向に照合し、近似・省略・guard・alternate route を記録します。対象検証またはレビューで対応を直接確認し、README、workflow、docstring、report の旧境界参照を除去して完了です。
