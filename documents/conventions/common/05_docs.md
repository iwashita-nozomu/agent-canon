<!--
@dependency-start
contract policy
responsibility Documents ドキュメント運用 for this repository.
upstream design ../../tools/formal_proof.md mathematical claim grounding policy
downstream design ../../../agents/skills/structure-planning.md applies responsibility and reading-activation split decisions
downstream design ../../../agents/skills/structure-refactor.md repairs overloaded document boundaries
downstream implementation ../../../tools/runtime/dispatch/agent-canon/src/docs.rs enforces Markdown math notation and fence rules
downstream implementation ../../../tools/runtime/dispatch/agent-canon/src/convention_compliance.rs validates document claim grounding
@dependency-end
-->

# ドキュメント運用

この章は、`documents/` の運用と Markdown の体裁に関する共通方針をまとめます。

## 規約

- 確定仕様・設計・挙動と根拠を同じ変更で正本に反映します。途中経過、未決事項、TODO は Issue、PR、会話の既存作業記録へ残します。
- 文書単体で責務、依存、概要、主要判断を読めるようにします。長い/分割読みされる文書には、読む条件と必要な節・誤用境界を短く示します。実行手順・具体条件を所有者から複製しません。
- reader-facing navigation は containing file から解決する標準 Markdown link と有効な anchor を使い、空白を `%20` にします。生成 template のリンクは展開先で解決します。コマンド・識別子・literal marker・例は code span/fence。wiki link や無効なリンクは使いません。
- タイトル、短い導入、本文付き見出し、空行一行、`-` のリストを基本とします。責務や依存、状態遷移、複数段の流れでは Mermaid を候補にし、使うなら fenced `mermaid` と本文の短い説明を残します。
- [Pandoc](../../design/formatting.md#markdown-execution)で整え、GitHub 向けは [Markdown style check](../../../agents/skills/md-style-check.md#procedure) に従います。[markdownlint 設定](../../../.markdownlint-cli2.jsonc)の例外は規約と同時に更新します。

## 数式の表記

- インライン数式は GitHub の `$...$` または Pandoc のGFM出力を使います。
- 別行立ての数式は `math` フェンスまたは独立した `$$` 行で囲みます。
- `text` / `plaintext` / `txt` / `plain` は文字列をそのまま見せる場合に使います。

## 文書構造の判断

責務・読者・読む契機・source map・検証経路・更新頻度・owner で配置を決め、量だけで分割しません。同じ責務はまず順序や見出しを直し、独立した契機や owner があれば別の正本、同じ契機で境界がなければ統合を選びます。path と本文の責務がずれた場合は正本 path を整理します。typo/link/format-only は構造変更ではありません。

## Claim Grounding

文書の主張は、仕様、実装、観測結果、論文などの根拠へつなぎます。
数理的な主張は結論の意味に必要な定義と仮定を示します。
検証用の入力、コマンド、判定は、対応するテストや実行記録を参照します。

## 検証

体裁とリンクは[既存の Markdown 検査](../../design/formatting.md#markdown-execution) で確認します。
