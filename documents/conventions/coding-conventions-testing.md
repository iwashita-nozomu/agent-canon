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

新しいテストは、必要な保証について既存の根拠で区別できない失敗を捉えるために使います。
[手法の選択](../../references/test-design-flexibility.md)はその性質に合わせます。

## 配置

既存のテストと実行環境を使います。リポジトリのツールは `tests/tools/`、複数パッケージを通る場合は
`tests/integration/` が配置例です。C++ は対象の CMake プロファイルでテストを登録します。

## 不具合の再現

修正の前後を同じ入力と期待値で照合し、Issue から再現に必要な情報を参照できるようにします。
恒久的に残す例は機能側のテストへ統合し、一時的な再現物は片付けます。

## 3. Unit Test Contract

テストは前提を満たす入力を用意し、公開 API の作用によって目的の性質が成り立つかを観測します。
期待値は実装から独立した仕様や既知解から導きます。

入力の不足はテスト側で補い、有効な入力に対する機能の不足は API 側で直します。
検証目的や期待値を変える場合は[合意の範囲](../../agents/skills/agent-orchestration.md#decision-order)を確認します。
数理命題は[前提からの導出または反例](../../agents/skills/computational-optimization.md#mathematical-fidelity)で扱います。

## 参考資料

[pytest](https://docs.pytest.org/en/stable/)、[unittest](https://docs.python.org/3/library/unittest.html)、
[Software Engineering at Google](https://abseil.io/resources/swe-book/html/ch12.html)、
[Best Practices for Scientific Computing](https://doi.org/10.1371/journal.pbio.1001745)
