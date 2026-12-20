# literature-survey
<!--
@dependency-start
contract skill
responsibility Documents literature-survey for this repository.
upstream design ../canonical/skills.md skill canon registry
upstream design prose-reasoning-graph.md prose graph claim and evidence handoff overlay
@dependency-end
-->

## Canonical Flow

問いと必要な根拠を整理し、既存の文献と参照先を確認します。
同じ主張を別の用語で扱う研究、原典、反証、適用条件を変える資料を探します。
調査結果から仮定や検索語を見直し、結論を左右する不足を追います。

書誌同定は[DOIメタデータ](../../tools/analysis/documents/literature_metadata.sh)、
引用の連鎖を追う調査は[既存の外部スキル](README.md#installed-external-skill-handoffs)
を利用できます。外部には公開可能な検索語だけを渡します。

## Deliverable Shape

原文の主張、引用・翻訳と自分の推論を区別し、研究対象の仮定を照合します。
重要な主張ごとに[原文位置](../../references/README.md#source-passages)、
適用範囲、判断を変える反証を示します。保存時はURLまたはDOI、参照日と利用箇所を
既存の文献記録にまとめます。Notionが正本なら[既存のページ](../../plugins/notion-summary/skills/notion-summary/SKILL.md)
を更新します。
