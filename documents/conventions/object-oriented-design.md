<!--
@dependency-start
contract design
responsibility Defines OOP and SOLID guidance for material object-contract changes.
upstream design ./README.md convention index
upstream design ./software-engineering-principles.md general engineering principles and precedence
upstream design ./coding-conventions-python.md Python projection
upstream design ./coding-conventions-cpp.md C++ projection
upstream design ../design/protocols.md Protocol and type-boundary placement
upstream design ../design/semantic-responsibility-contract.md semantic responsibility and verification owner
downstream implementation ../../bootstrap.sh standalone runtime entrypoint
@dependency-end
-->

# オブジェクト指向設計方針

整合性を保つ状態と、それを更新する操作を一緒に扱います。
[モジュールの境界](../../agents/skills/code-decomposition.md)は利用側の依存と変更理由から決めます。

## SOLID との対応

同じ理由で変わる処理をまとめ、利用側には必要な操作だけを公開します。
実装を差し替えるときも、呼び出し側が依存する保証を保ちます。
個別の仕組みを組み合わせるには合成を使い、置換可能な特殊化には継承が使えます。

## 3. Dataclass と値オブジェクト

設定や結果をひとまとまりの値として渡す場合は、既存の値型を優先します。
更新が必要な状態は、その寿命と更新を管理する対象に持たせます。

## 4. Protocol と抽象境界

[Protocol](../design/protocols.md) は利用側が求める操作を表します。
外部入力の検証と正規化は境界で行い、内部ではその保証を利用します。
[Python](coding-conventions-python.md) と [C++](coding-conventions-cpp.md) の表記は各言語の規約に従います。
