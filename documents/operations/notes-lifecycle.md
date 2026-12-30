# Notes Lifecycle
<!--
@dependency-start
contract reference
responsibility Owns topic-based recording, retrieval, and promotion of reusable observations and failed verification.
upstream design README.md durable document index
@dependency-end
-->

この文書は、`documents/notes/` の記録、再利用、昇格を所有します。
長期に再利用する知見を文書化する場合だけ使います。通常の作業・診断・短い試行とその計画、途中結果、未完了事項は会話または Git/Issue/PR に留め、独立したファイルを作りません。

## この文書の読み方

失敗分析は [記録欄](#failed-verification-record)、再発防止の参照は [再利用](#retrieve-before-deciding)、保存先は [昇格先](#promotion-rules)。

## Purpose

根拠と結論を一つの topic に置いて再利用するための手順。

## Default Flow

既存の設計・報告・知識を更新すれば足りる場合は、新規メモを作らずそこに統合します。

### 1. During Execution

判断は実 source・diff・tool 出力で行い、必要な方針と未完了事項はまず会話に保持します。

### Failed Verification Record

依頼された公開可能な失敗メモは既存 `documents/notes/failures/<topic>.md`（consumer ではその owner の配置）、private 知識は [private log](../runtime/private-feedback-knowledge.md) へ。保存先を二重化せず既存 topic を探し、目的/候補、判定基準と観測値/反例・証拠、確定原因と採否を残します。仮説と確認済み結果を分け、訂正は元メモから辿れるようにし、Issue/PR/設計/handoff に同じ locator を使います。

失敗 run の破棄は実験 owner に従い、必要な run/結果/summary/再現参照は保持します。破棄のたびに新規 topic は不要。保存先の公開範囲を守り、必要な記録だけ読み戻します。

### Retrieve Before Deciding

現在の判断に関係する先例だけ検索します。private 検索は [agent-learning](../../agents/skills/agent-learning.md)。記録の入力・source revision・設定・保証を現在と比較し、変わった前提だけ正規経路で再検証。再利用した根拠と結論を既存設計/task へ接続します。

### 2. At Review / Closeout

依頼・変更した記録だけ、根拠やリンク、昇格の必要性を確認します。

### 3. Optional Knowledge Outputs

長期利用する成果物だけ、下表の owner を選びます。

## Promotion Rules

| 保存先 | 内容 |
| --- | --- |
| `documents/notes/knowledge/` | 短い横断知識（command・path・環境・tool） |
| `documents/notes/themes/` | 複数 run・実験・文献の統合 |
| `documents/notes/failures/` | 失敗した検証と根拠 |
| private `agent-canon-log/{knowledge,feedback}/` | 非公開知識 |
| 正本 `documents/` | 恒久的な規約・workflow・契約 |

## Closeout Readback

実際の根拠で採否を確認し、訂正・昇格で参照を更新します。private 保存と同期は各操作の結果を区別します。

## Templates

- [documents/notes/branches/BRANCH_NOTE_TEMPLATE.md](../notes/branches/BRANCH_NOTE_TEMPLATE.md)
- [documents/notes/knowledge/KNOWLEDGE_NOTE_TEMPLATE.md](../notes/knowledge/KNOWLEDGE_NOTE_TEMPLATE.md)
- [documents/notes/themes/THEME_NOTE_TEMPLATE.md](../notes/themes/THEME_NOTE_TEMPLATE.md)
- private `agent-canon-log/knowledge/topics/<topic>/candidate.md`
- [documents/notes/failures/FAILURE_NOTE_TEMPLATE.md](../notes/failures/FAILURE_NOTE_TEMPLATE.md)
