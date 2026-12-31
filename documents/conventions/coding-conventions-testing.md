<!--
@dependency-start
contract policy
responsibility Documents テスト規約（共通） for this repository.
upstream design ../design/semantic-responsibility-contract.md semantic responsibility and verification ownership
downstream design ../../agents/skills/test-design.md selects useful cases without widening scope
downstream design ../../agents/skills/pr-processing.md consumes Issue-linked reproduction evidence
@dependency-end
-->

# テスト規約（共通）

`tests/` の配置と選択、独立した期待値、バグ再現の証拠を定めます。

## この文書の読み方

新規テストは [配置](#2-配置と分類) と [独立 oracle](#3-unit-test-contract)、バグは [再現証拠](#22-bug-reproduction-evidence)、wrapper は [静的検証](#32-contract-only-wrapper-gate) を参照します。

## Source Basis

[pytest](https://docs.pytest.org/en/stable/)、[unittest](https://docs.python.org/3/library/unittest.html)、[Google testing](https://abseil.io/resources/swe-book/html/ch12.html)、[Best Practices for Scientific Computing](https://doi.org/10.1371/journal.pbio.1001745)、および[手法選択の一次資料](../../references/test-design-flexibility.md)を参考にします。

## 1. 対象と目的

契約上重要な挙動を、適切な独立 oracle と選択した validation で確認します。静的解析、実行テスト、形式証明は異なる性質の証拠です。

## 2. 配置と分類

テストは対象 package の近くに置きます。repository tool は `tests/tools/`、package 横断の確認は `tests/integration/`、外部 process や長時間実行は適切な integration、smoke、experiment の owner に置きます。

### 2.1 C++ test ownership

CMake の選択 profile が test path、target、CTest、build tree を所有します。AgentCanon と cppdev のテストはそれぞれの owner に置き、production tree に別の互換コピーを作りません。

### 2.2 Bug reproduction evidence

再現記録と恒久回帰テストの採用は別の判断です。既存の入口とテストで足りる場合は、それを Issue から参照します。

#### 保存先の選択

回帰テストは機能 owner の既存 test に置きます。特殊環境でのみ必要な最小再現 source は通常 discovery の外に置き、既存コマンドで十分ならコマンドだけを記録します。

#### 再現・判定と Issue evidence

修正前後に同じ入力と独立 oracle を使い、対象 repository の Issue に対象 revision、command、期待値、観測値、修正後 revision を残します。必要な再現 source は対象 branch から参照できるようにします。環境不足や別の失敗を対象 bug の再現として扱わず、秘密、個人情報、大型実データ、生ログは commit しません。

#### 修正後の整理

恒久テストは機能 owner へ統合し、再利用しない standalone 再現物を削除します。未検証を検証済みと扱わず、根拠のない skip や tolerance 変更で失敗を隠しません。

### Test classification axes

Scope、目的、手法、実行条件は必要に応じて選びます。新しい case は独立して観測できる保証や失敗を増やすときに追加します。no-crash だけでは契約の証拠になりません。

### 2.5 Semantic responsibility test ownership

意味上の変更では、既存の責務と最も適した検証 owner を使います。異なる性質を確かめる必要がある場合だけ追加の test を設けます。

## 3. Unit Test Contract

契約内の入力で owning API を実行し、production と独立した期待値で観測結果を判定します。fixture や環境が前提を満たさない場合と、契約を満たす入力で挙動が欠ける場合を区別します。要求や仮定を変更する場合は [Decision Order](../../agents/skills/agent-orchestration.md#decision-order) に従います。

一つの観測可能な挙動を対象にし、契約にない内部 call order、private helper、全文 diagnostic は固定しません。静的 checker の成功を実行 test で包まず、checker を直接実行します。

### 3.1 数値挙動の検証

通常の API に契約内入力を与え、独立した期待値と比較します。数理命題は前提からの導出または前提内の反例で判定し、数値試行だけで証明としません。

### 3.2 Contract-Only Wrapper Gate

既存公開契約を配線するだけの wrapper は、変更された schema、型、entrypoint、header、marker、checker の静的検証を主にします。実行 test は、新しい観測挙動や失敗契約がある場合に限って追加します。

Validation repair は変更された契約・行、または計画が指定した checker-owned property に結び付けます。既存 debt や廃止挙動にだけ関係する確認を新しい完了条件にしません。実際の失敗を緑にするため契約を弱めません。

## 4. 実行方法

既存 project の test runner と validation profile を使います。test wrapper、独自 runner、全 suite 実行は具体的な契約が必要とする場合に限ります。

### 4.1 標準出力を表示する

標準出力の観測が必要な実行では、project の既存 test command を使います。

### 4.2 `python file.py` での補助実行

補助入口は既存利用者が必要とする場合に限り、test と共通 setup を重複させません。

## 5. 想定解と標準出力ログ

既知の期待値は test assertion に置きます。実験・benchmark では、比較に必要な期待値と観測値を producer の規定形式で記録します。

### 5.1 推奨キー

固定のログ schema はここでは定めません。producer の既存契約を使います。

## 6. pytest Fixtures And Parametrization

fixture は共通 setup を表し、parametrize は同じ契約の異なる入力に使います。Act や assertion を隠す共通化は避けます。

## 7. 乱数・大規模テスト

再現性が必要な test は seed を固定します。高コストな test は通常の unit test と分け、project の選択 profile に従います。

## 8. 禁止事項

static checker の成功だけを確かめる test、no-crash だけの test、production と同じ計算で expected を作る test は追加しません。数値失敗を skip や期待値追従で隠しません。
