<!--
@dependency-start
contract design
responsibility Documents the JAX Util algorithm module and configuration ownership contract.
upstream design ../algorithm-implementation-boundary.md algorithm boundary policy
upstream design ../../conventions/coding-conventions-python.md Python implementation policy
@dependency-end
-->

# JAX Util Algorithm Module Contract

`algorithm_module_protocol` に従うモジュールは、
`InitializeConfig`、`SolveConfig`、`Problem`、`State`、`Answer`、
`Info`、呼び出し可能な `Algorithm`、`initialize` を公開する。

- `InitializeConfig` は初期化時に必要な入力とログ出力先を持つ。
  `SolveConfig` は実行時の数値設定・停止条件とその既定値を持つ。
  実行時の既定値を呼び出し側や実装中の暗黙のフォールバックに置かない。
- 親が子の設定値を受け渡すときは、親の対応する設定型にその依存を明示する。
  子の既定設定をその場で生成するだけなら、それを親の設定項目に追加しない。
- `Info` は対象モジュールで定義する具象型とする。親の `Info` は概要だけでもよく、
  子の詳細は run log に残せる。

公開型と親子の設定境界は、実装リポジトリ側の型チェックとテストで扱う。
共通環境で JAX Util 固有の Python ソース検査は実行しない。
