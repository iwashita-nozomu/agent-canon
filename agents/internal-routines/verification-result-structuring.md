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

資料で確かめた主体・動作・条件・理由から説明を組み、意味を伝えてから削ります（[Kazuki Ota「AI の謎な説明文を直すスキル」](https://zenn.dev/microsoft/articles/explain-before-shorten)）。成功は対象と試験、失敗・保留は確認した原因と現在の状態を明示します。主体・対象の切替を曖昧にしません。

分割・統合では、修飾・条件・因果、数値・対象・時制、確実性、許可と義務、説明・依頼・予定、必要な専門語・比喩・数理的意味・直接引用と出典を保ちます。

| 原文 → 推敲例 | 保持する意味 |
|----|----|
| 「入力が妥当な場合、APIは結果を保存できる」→「入力が妥当なら、APIは結果を保存できる」 | 妥当性の条件と可能性 |
| 「設定変更後に処理が失敗。変更者は不明」→「設定変更後に処理が失敗しました。変更した担当者は不明です」 | 時間的な順序と、主体について確認できた範囲 |

## Structure before writeout

[共通の返答指針](../../ROOT_AGENTS.md#always-on-boundary)と[日本語の説明](#japanese-revision)を検証結果・完了報告・Issue・PRにも適用します。

- 定義・仕様・実装・観測のうち、答えを決める事実から判断を導きます。根拠が十分なら結論を明言し、選択を求められたら採用案と理由を示します。変更案は担当処理と変更内容まで具体化します。
- 数値には対象・意味・単位（無次元なら定義）を付けます。比較は同じ量・単位・条件で、必須条件から優先する差へ進みます。差をばらつき・測定精度・実用上の尺度で判断し、区別を支持しない指標は判断上同程度とします。比較値がなければ観測状態を述べ、代理指標は手掛かりに留めます。
- 確認済みの前提は事実として扱います。留保は結論や行動が変わる点に絞ります。必須条件の確認が残る場合は、確定した結果を示し、その条件と判断を一緒に伝えます。

## Completion reports

結果と根拠、未完了の理由と状態を報告します。採否や公開・適用の状態は次の判断を変える場合に理由を添え、進捗では新たに判明した結果を伝えます。

## Choose the presentation

依頼全体への答えと根拠が追える構成にします。分類は依頼された場合か、答え・対応を変える場合に使います。
