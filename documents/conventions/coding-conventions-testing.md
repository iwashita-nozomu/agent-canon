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

[pytest](https://docs.pytest.org/en/stable/), [unittest](https://docs.python.org/3/library/unittest.html), [Google testing](https://abseil.io/resources/swe-book/html/ch12.html) and [Best Practices for Scientific Computing](https://doi.org/10.1371/journal.pbio.1001745) inform this contract. [手法選択の一次資料](../../references/test-design-flexibility.md)。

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

型・名前・設定・薄い adapter で既存公開契約だけを配線する変更は、schema、型、entrypoint、header、marker、checker の静的検証を主とします。実行テストは、新規の観測挙動・branch・parser failure・mutation・診断キー・serialization・外部 process 契約に限り、同じ [独立 oracle](#3-unit-test-contract) を使います。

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
convention checker が示す既存 debt は residual evidence とし、廃止挙動専用の検証は削除、残す保証は通常の入口で独立に確認します。固定件数・非契約文言や内部 call sequence は維持せず、adapter/protocol の公開拘束で必要な場合のみ理由を記録します。実際の失敗は [validation failure](../runtime/runtime-profiles-and-check-matrix.md#validation-failure-response) に従い、通すために保証を下げません。

1 test は 1 behavior/failure、名前に観測結果を示し、Arrange/Act/Assert を分けます。期待値は literal、手計算、独立した小参照実装または invariant。production と同じロジック、隠れた分岐・順序依存を作らず、非自明な helper は独立検証します。parser/formatter/normalizer/serializer/graph/router/mapping は round-trip、idempotence、ordering、preservation、等価入力などの property/metamorphic も検討します。

## 4. 実行方法

テストは `tests/` を pytest で収集します。専用 `_run_all_tests()` を新規に要求せず、既存補助入口を保つときも `if __name__ == "__main__":` からの薄い pytest wrapper に留めます。

### 4.1 標準出力を表示する

pytest は `pytest -q -s`。native managed experiment は `cargo test --manifest-path tools/runtime/dispatch/agent-canon/Cargo.toml --test managed_experiment_native`。

### 4.2 `python file.py` での補助実行

既存 `_run_all_tests()` の補助実行で数値結果を出す場合は標準出力へ 1 行 JSON。必要な共通 setup は pytest fixture と補助入口から使える関数に分けます。

## 5. 想定解と標準出力ログ

既知の期待値は unit test の assertion に直接置き、標準出力は不要。experiment / benchmark / broad smoke は期待値と実測値を 1 行 1 record の stdout に出します。

### 5.1 推奨キー

`case`、`expected`、`actual`、`rel_err` / `abs_err`、`seed`、`dim` / `m` / `s` / `g`。

## 6. pytest Fixtures And Parametrization

明示引数の fixture は Arrange の共有だけに用い、`autouse` は repo 全体の環境制御等に限ります。共通 behavior の explicit cases は `pytest.mark.parametrize`、異なる失敗・契約は別テスト。万能 fixture、Act/Assert の隠蔽、production と同じ expected 計算、mode 分岐を避けます。

## 7. 乱数・大規模テスト

固定 seed と局所化できる最小 dimension を使い、悪条件・大規模ケースは区別してログに条件を出します。long GPU/数値検証は unit と分け、選択 profile、理由、GPU backend/slot evidence（不足時は `gpu_validation_blocker`）を記録します。CPU は明示 env/profile の時だけ target とします。

## 8. 禁止事項

- pytest で static checker 成功・単なる no-crash を包む generated placeholder、製品 module 内テスト、私的実装だけに結合する期待値は追加しません。
- 数値失敗を skip、tolerance 緩和、期待値追従で緑化しません。例外だけでなく適切な既知解・残差・反復回数で確認します。
- repo の例を普遍的な配置とはせず、実在する test の正本を案内します。
