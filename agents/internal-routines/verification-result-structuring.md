# Writing and verification results

<!--
@dependency-start
contract agent-runtime
responsibility Guides prose and ties verification conclusions to existing evidence.
upstream design ../../ROOT_AGENTS.md portable evidence and delivery boundary
upstream design ../skills/README.md internal skill visibility boundary
downstream design ../canonical/ROOT_DELIVERY.md general writing, chat, and handoff caller
downstream design ../skills/report-writing.md report drafting caller
downstream design ../skills/pr-processing.md Issue and PR publication caller
downstream design github-connected-work.md connected publication caller
downstream design README.md internal routine index
@dependency-end
-->

## Terms and translation

資料と既存の用語を照合し、初出で役割を説明します。同じ概念には同じ語を使い、意味が変わる場合は明記します。日本語は慣用語を使いつつ、検索可能な製品・API・コマンド・識別子を保ちます。反復参照には用語集、未解決の定義には [notation-definition review](notation-definition-review.md) を使います。

## Japanese revision

誰が何をしたかとその理由を、元の意味を保って伝えます。[日本語の推敲](https://zenn.dev/microsoft/articles/explain-before-shorten)では、事実と推測、依頼と決定の違いを保ちます。

## Structure before writeout

[回答と報告](../../ROOT_AGENTS.md#always-on-boundary)には、依頼への答えを支える事実を使います。変更案は対象の処理と内容を具体化します。

数値は何をどの尺度で測ったかが分かるようにします。比較は同じ条件で行い、ばらつきや実用上の意味に照らして差を解釈します。
