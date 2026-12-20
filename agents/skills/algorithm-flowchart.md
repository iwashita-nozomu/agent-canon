<!--
@dependency-start
contract skill
responsibility Guides source-bound Mermaid views of implemented algorithms and available proof state.
upstream design algorithm-proof-exploration.md JIT-canonical IR and theorem-obligation workflow.
upstream design ../../documents/tools/formal_proof.md checker-backed proof status.
upstream design code-visualization.md visualization selection and Mermaid renderer route.
upstream design ../../documents/tools/jit_canonical_ir.md public JIT-canonical IR command and output.
upstream design ../../documents/tools/jit_ir_to_lean.md public generated Lean evidence command and boundary.
upstream implementation ../../tools/runtime/dispatch/agent-canon/src/jit_canonical_ir.rs produces JIT-canonical IR from Python/JAX roots.
upstream implementation ../../tools/runtime/dispatch/agent-canon/src/jit_ir_to_lean.rs lowers JIT-canonical IR to Lean operational evidence.
downstream implementation ../../tests/tools/test_fix_mermaid.py checks Mermaid through the docs command.
downstream implementation ../../.codex/personal/skills/algorithm-flowchart/SKILL.md exposes the skill to Codex.
@dependency-end
-->

# algorithm-flowchart

選択した実装の演算と制御フローを、同じソース版の JIT-canonical IR から Mermaid で図示します。
証明状態も求められたときは、同じ実装に対応する定理グラフまたは checker の結果を使います。

## 図の入力

対象は公開関数、入力を生成する関数、ソースの版で特定します。
[`jit-canonical-ir`](../../documents/tools/jit_canonical_ir.md) の出力から、公開入出力、演算、
分岐、ループ、呼び出しの関係を読みます。dtype やバックエンドも扱う場合は、
その実行で得たトレースを参照します。

Lean 上の計算と対応させる場合は、公開出力に `answer`、`state`、`info` を持つ IR を
[`jit-ir-to-lean`](../../documents/tools/jit_ir_to_lean.md) で変換します。
生成モジュールは計算を表し、定理の検証結果は
[the proof evidence contract](../../documents/tools/formal_proof.md#proof-evidence-contract) が扱います。

## 表示する内容

[code-visualization](code-visualization.md) に従い、質問に必要な演算・分岐・反復と
その接続を図に含めます。ノードには元の演算 ID やソース位置を対応付けます。
証明状態の表示には、同じ実装を参照する定理グラフの辺、記録された状態、根拠を使います。
証明との対応が得られた範囲を示すと、読者は実行経路と個々の保証をたどれます。

Markdown 内の図は `agent-canon docs check` で描画検査できます。SVG を成果物にする場合は、
共有コンテナ内で Mermaid CLI に入力と出力を渡します。以下の `puppeteer.json` は
同コンテナの Chromium 用の設定 `{"args":["--no-sandbox"]}` です。

```sh
mmdc -p puppeteer.json -i algorithm.mmd -o algorithm.svg
```

描画した図のノード名、辺、公開出力を元の IR と照合します。図を引用する文書には、
対応するソースの版と、表示した証明状態の根拠を添えます。
