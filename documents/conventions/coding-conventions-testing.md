<!--
@dependency-start
contract policy
responsibility Documents テスト規約（共通） for this repository.
upstream design ../design/semantic-responsibility-contract.md semantic responsibility allocation and verification ownership
downstream design ../../agents/skills/test-design.md consumes reproduction evidence without widening test admission
downstream design ../../agents/skills/pr-processing.md consumes Issue-linked reproduction evidence at publication
@dependency-end
-->

# テスト規約（共通）

この文書は、`tests/` 配下のテストと、バグ再現証拠の保存・参照・整理を対象にします。

## この文書の読み方

新規テストは [配置](#2-配置と分類) と [独立 oracle](#3-unit-test-contract)、バグは [再現証拠](#22-bug-reproduction-evidence)、wrapper は [静的検証](#32-contract-only-wrapper-gate) を先に参照します。

## Source Basis

この方針は、次の一次資料・公式資料を repo 方針へ翻訳したものです。

- pytest official docs:
  - <https://pytest.org/en/7.4.x/explanation/goodpractices.html>
  - <https://doc.pytest.org/en/latest/how-to/fixtures.html>
  - <https://pytest.org/en/8.1.x/how-to/parametrize.html>
- Python official `unittest` docs:
  - <https://docs.python.org/3/library/unittest.html>
- Google Testing Blog / Software Engineering at Google:
  - <https://testing.googleblog.com/2014/07/testing-on-toilet-dont-put-logic-in.html>
  - <https://testing.googleblog.com/2010/12/test-sizes.html>
  - <https://abseil.io/resources/swe-book/html/ch12.html>
- Wilson et al. 2014, "Best Practices for Scientific Computing":
  - <https://journals.plos.org/plosbiology/article?id=10.1371/journal.pbio.1001745>
- Test design flexibility source packet:
- [references/test-design-flexibility.md](../../references/test-design-flexibility.md)

## 1. 対象と目的

科学・数値コードは bounded な事例、独立した参照比較、選択した validation で同じ挙動を再検証可能にします。

## 2. 配置と分類

- `tests/<package>/`: 狭く・高速・決定的・順序非依存の unit。大規模ケースは `case` / `*_large` を明示。
- `tests/tools/`: repository tool、`tests/integration/`: package 横断。汎用 runner は外部 `experiment_runner` のテスト。
- 外部 process、network、長時間 GPU、大規模 fixture、複数 subsystem は smoke/integration/experiment validation として明示。

### 2.1 C++ test ownership

CMake の selected profile が path、target、CTest、build tree を所有します。root-aggregate は既存の test path を root graph へ接続し、consumer-local は選択した `tests/cpp/<test-id>/CMakeLists.txt` に閉じます。AgentCanon と cppdev のテストはそれぞれの owner に置き、derived project や production tree に互換パスやコピーを作りません。

### 2.2 Bug reproduction evidence

再現証拠と恒久テストの採用は別です。既存 test/static/integration の組合せで失敗と要求を識別できれば、その参照を Issue に残すだけで十分です。

#### 保存先の選択

必要な回帰 case は機能 owner の既存テストへ。特殊環境でのみ必要なら owning test root の `tests/repro/issue-123/` 等に安全な最小ソースと実行説明を置き、通常 discovery の対象にしません。既存コマンドで再現できるなら Issue にコマンドだけを記録し、専用 runner、registry、第二の test root を作りません。

#### 再現・判定と Issue evidence

実 API/CLI/build を呼び、修正前後で同じ入力と独立 oracle を使います。non-zero や依存・環境不足、別エラー、未実行は対象バグの再現ではありません。repository-qualified Issue に対象/再現/修正後の SHA を区別して書き、SHA 固定のファイルリンクや既存 case、入力・環境・依存、コマンド、期待値と観測値、継続検証と未確認範囲を残します。必要な再現ソースは PR 完成を待たず Issue 付き branch から参照可能にします。既存ソースだけで足りる場合は新 commit 不要。秘密・個人情報・大型実データ・生ログは commit しません。

#### 修正後の整理

回帰テストは機能 owner に統合し、Issue に元と統合先を示して不要な standalone を削除します。独立した用途で残す場合は理由と条件を残し、branch 処分時に必要な履歴を引き継ぎます。履歴保存だけで CI の既知 failure や根拠なしの skip/xfail を常設せず、未検証を検証済みと扱いません。

### Test classification axes

Scope（unit/API/integration/system）、Purpose（contract/regression/robustness/performance）、Technique（example/property/metamorphic/differential/snapshot）、実行条件・規模を独立に選びます。ラベルで case を増やさず、新しい観測経路・保証にだけ追加します。Smoke は短い選択セットであり、no-crash は保証の証拠ではありません。

静的解析はソース・型、実行テストは指定入力での挙動、形式証明は仮定下の命題を確認し、相互に代用しません。Rust port でも契約と独立 oracle を保持し、同じ前提を満たして API が失敗した場合と、fixture/環境が前提を満たさない場合を区別します。

## 2.5 Semantic responsibility test ownership

実装前に active design packet が参照する run-local semantic responsibility
contract で、delta の obligation と一次検証 owner を割り当てます。既存 test を
primary owner にする場合は、contract、changed mechanism、observable assertion、
decidable oracle、removal witness を一続きで記録します。supporting evidence は
異なる property または role の証拠に限ります。実装 mechanism の確立後にも
test-owned runtime risk が残る場合だけ `test_designer` を起動し、checker-owned
property や内部形状を test へ移しません。

## 3. Unit Test Contract

前提を具体化した fixture で owning API を実行し、独立 oracle で観測結果を判定します。入力不足は入力/setup、契約を満たす入力で挙動が欠ければ実装を修正。製品の処理をテストで実装したり、oracle を弱めたりしません。要求契約や仮定を変更する案は既存の [Decision Order](../../agents/skills/agent-orchestration.md#decision-order) に従います。

一つの観測可能な behavior を検証し、internal call order、private helper、全文 diagnostic は契約でない限り固定しない。compile/import/tool の成功だけを見る wrapper は作らず、static checker を直接実行します。保証の根拠、挙動、観測境界・結果、oracle、入力範囲、assertion の妥当性、固定しない内部詳細を test plan で選びます。

### 3.1 数値挙動の検証

通常の API に契約内入力を与え、独立した期待値と比較します。数理命題は前提からの導出か前提内の反例で判定し、数値試行・代入プログラムをその判定に使いません。

### 3.2 Contract-Only Wrapper Gate

`contract-only wrapper` は、既存の public contract を名前付け、型付け、設定化、
薄い adapter 化、または canonical command へ接続するだけの変更です。入力 schema、
型境界、設定 key、documented entrypoint、dependency header、routing marker、
checker command のような static contract validation が主な evidence になります。

実行テストの admission 条件は、新しい observable behavior、branch、parser error path、
state mutation、diagnostic key、serialization shape、external process contract のいずれかです。
該当する条件がある場合は、Contract Source、Behavior Contract、Observation Level、
Observable Outcome、Oracle、Input Space、Adequacy Evidence、Do Not Freeze を test plan に
固定してから最小の behavior example を作ります。

contract-only wrapper の validation evidence は次のように固定します。

- type checker、lint、formatter、docs check、dependency review、convention checker、
  tool catalog、route-surface check の canonical command。
- `static-analysis-duplicate-test` や `meaningless-generated-execution-test` の
  finding がある既存 test は、削除、behavior regression への置換、
  canonical checker validation への移行を repair route として扱います。
- pytest smoke、execution-only test、no-crash test、exit-code wrapper、数値 smoke は
  該当 checker command の直接実行を validation route に置きます。
- SOLID / OOP boundary assertion は checker-owned property として扱います。
  Single responsibility、Open/closed、Liskov substitution、Interface segregation、
  Dependency inversion の risk は `$oop-readability-check`、
  `tools/runtime/dispatch/agent-canon/src/oop/readability.rs` / `tools/runtime/dispatch/agent-canon/src/oop/readability.rs`、
  type checker と dependency review の evidence route に置きます。
  実行テストは observable behavior、shared behavior contract、または public API regression
  を固定する場合に限ります。

Validation repair scope は、changed contract、changed lines、または task plan が名指しした
checker-owned property に結び付く finding です。formatter、lint、
convention checker が既存 style debt や周辺 debt を表出した場合、その finding は residual
evidence として記録し、現在の diff は requested contract に沿った semantic change に保ちます。

検証の要否は、現在の公開挙動と残す保証から決めます。廃止が承認された機能・旧実装に
専用のテスト、fixture、CI、評価は一緒に削除します。必要な保証が残る場合は、
通常の入口でその保証を確認できる独立した検証だけを残します。既存の件数や文言は、
それ自体が契約でない限り維持しません。現行契約の失敗を通すためだけに保証を落としません。
[検証に失敗した場合の判断](../runtime/runtime-profiles-and-check-matrix.md#validation-failure-response)を参照します。

実装詳細に強く結合する test は、adapter 境界や protocol 境界を固定する場合だけ許可します。
private member、内部 call sequence、全文 error prose、stdout 全文一致を固定する場合は、
その対象が public contract である理由を test 名か test plan に残します。

parser、formatter、normalizer、serializer、graph builder、router、mapping では、
hand-picked example だけで終えず、契約に合う property / metamorphic relation を検討します。
例: round-trip、idempotence、ordering、preservation、equivalent-input relation。

必須方針:

- 新規 test を作る前に、その test が検証する性質を既存の static analysis、
  checker、formatter、dependency review、type checker、lint、docs check が
  既に所有していないか確認します。所有している場合は、test を生成せず、
  canonical command と evidence を validation に残します。
- 1 test は 1 behavior / 1 failure reason を主語にします。
- test 名は、対象 behavior と期待結果が読める名前にします。
- Arrange / Act / Assert を読み分けられる構造にします。
- expected value、exception class/category、documented public response shape、public state mutation、diagnostic key、public failure mode のどれを固定するかを明示します。
- test body で expected を計算する複雑な logic、loop、branch を増やしません。
  必要なら helper へ出し、非自明 helper は別途 test します。
- production と同じ bug を複製しうる derived expected は避け、literal、
  hand-computed value、small reference implementation、または domain invariant を
  expected として置きます。
- 乱数は固定 seed と bounded dimension を既定にします。
- どの順で実行しても通るようにし、前の test が残した state に依存しません。

許可される helper / fixture:

- 重複する Arrange を短くする helper。
- costly でない object construction を共有する pytest fixture。
- 同じ assertion shape で複数 explicit case を走らせる `pytest.mark.parametrize`。

禁止される helper / fixture:

- assertion の意味を隠す万能 fixture。
- production path と同じ計算で expected を作る helper。
- 1 つの test body に複数 behavior を混ぜるための branch / mode flag。

## 4. 実行方法

- **pytest を基本**にし、一括実行を標準とします。
- テストは `tests/` を対象に収集します。
- `if __name__ == "__main__":` による単体実行は **補助的に許可**します。
- 新規 test file に `_run_all_tests()` は要求しません。既存 file の補助実行を保つ場合だけ、
  `if __name__ == "__main__":` から pytest を呼ぶ薄い wrapper に留めます。

### 4.1 標準出力を表示する

- managed experiment native owner: `cargo test --manifest-path tools/runtime/dispatch/agent-canon/Cargo.toml --test managed_experiment_native`
- 全体: `pytest -q -s`

### 4.2 `python file.py` での補助実行

- どうしても単体で回したい場合は、`if __name__ == "__main__":` から `_run_all_tests()` を呼び出します。
- この補助実行で数値 experiment の結果を出す場合は、**計算結果は標準出力へ 1 行 JSON** で出力します。
- pytest fixture が必要な場合でも、`_run_all_tests()` から呼べる補助関数へ分離して両方から使えるようにします。

## 5. 想定解と標準出力ログ

- **想定解のあるテストは、必ず想定解を用意**します。
- unit test では、想定解は assertion に直接置きます。標準出力への出力は要求しません。
- experiment / benchmark / broad smoke では、想定解や結果を **標準出力に出力**し、
  結果と比較できるようにします。
- log を出す場合は、1 行 1 レコードの辞書出力を基本にします。

### 5.1 推奨キー

- `case`: テスト名
- `expected`: 想定値
- `actual`: 実測値
- `rel_err` / `abs_err`: 誤差
- `seed`: 乱数 seed
- `dim` / `m` / `s` / `g`: 条件

## 6. pytest Fixtures And Parametrization

- pytest fixture は、明示的に必要な test 関数の引数として使います。
- `autouse` fixture は、repo-wide 環境制御など明示的な理由がある場合だけ使います。
- fixture は Arrange を共有するためのものです。Act / Assert を fixture に隠しません。
- 同じ behavior を複数 input / expected で検証する場合は、
  copy-paste より `pytest.mark.parametrize` を優先します。
- case ごとに期待結果や failure mode が大きく違うなら、parametrize で分岐するより
  test を分けます。
- fixture や helper が非自明な計算を持つ場合は、その helper 自体を focused test で固定します。

## 7. 乱数・大規模テスト

- 乱数を使う場合は **固定 seed** を使用します。
- 悪条件・大規模ケースは **明示的に区別**し、ログに条件を出力します。
- unit test の既定 dimension は、failure を局所化できる最小サイズにします。
- GPU / long-running numerical validation は、unit test とは分けて profile と実行理由を記録します。
- 数値計算、solver、optimizer、JAX / XLA / IREE lowering、convergence、residual、
  benchmark、experiment validation の計算テストは GPU backend と slot evidence を
  validation record に残します。slot が得られない場合は `gpu_validation_blocker`
  を残します。CPU backend は明示 env / profile の時だけ validation target にします。

## 8. 禁止事項

- `test_runs`、`test_smoke`、`test_generated_*`、`test_can_run` などの名前で、
  process success、import success、no-crash、exit code 0 だけを見る generated
  placeholder test を追加しません。
- `py_compile`、`compileall`、`ruff`、`pyright`、`mypy`、`cargo check`、
  `cargo clippy`、`shellcheck`、AgentCanon checker、dependency/header check、
  docs check の成功を pytest で包むだけの static-analysis duplicate test を
  追加しません。必要な場合は該当 checker を validation route に直接入れます。
- 本体モジュール内の `if __name__ == "__main__":` にテストを書きません。
- 例外のみを根拠にせず、**既知解・残差・反復回数**で検証します。
- repo 固有の directory 例を正本扱いせず、実在する `tests/` 配下だけを案内します。
- test body に production と同等の algorithm を再実装して expected を作りません。
- private implementation detail だけに結合した brittle test を増やしません。
- skip、tolerance 緩和、expected 値の追従変更で数値 failure を緑化しません。
