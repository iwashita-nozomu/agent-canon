<!--
@dependency-start
contract skill
responsibility Guides source-bound Mermaid views of implemented algorithms and available proof state.
upstream design algorithm-proof-exploration.md implementation and theorem-obligation workflow.
upstream design ../../documents/tools/formal_proof.md checker-backed proof status.
upstream design code-visualization.md visualization selection and Mermaid renderer route.
downstream implementation ../../tests/tools/test_fix_mermaid.py checks Mermaid through the docs command.
downstream implementation ../../.codex/personal/skills/algorithm-flowchart/SKILL.md exposes the skill to Codex.
@dependency-end
-->

# algorithm-flowchart

選択した実装の演算と制御フローを、同じソース版の実装から Mermaid で図示します。
証明状態も求められたときは、同じ実装に対応する定理グラフまたは checker の結果を使います。

## 図の入力

対象は公開関数、入力を生成する関数、ソースの版で特定します。
対象コードから公開入出力、演算、分岐、ループ、呼び出しを読みます。JAX で中間表現が必要な場合は、対象プロジェクトの環境で `jax.jit(fn).lower(*args).compiler_ir(dialect="stablehlo")` を確認します。証明結果は [証明の根拠](../../documents/tools/formal_proof.md#proof-evidence-contract) に従います。

## 表示する内容

[表示規約](code-visualization.md) に従い、必要な演算・分岐・反復をソースの位置や演算 ID に対応付けます。
証明を表示する場合は同じ実装版の定理グラフ・状態・証拠だけを使い、対応範囲を示します。

Markdown は `agent-canon docs check` で描画検査。SVG は共有コンテナの Mermaid CLI で描画します。
コンテナの Chromium 用 `puppeteer.json` は `{"args":["--no-sandbox"]}` です。

```sh
mmdc -p puppeteer.json -i algorithm.mmd -o algorithm.svg
```

図を実装・IR と照合し、引用先にソース版と証拠を添えます。
