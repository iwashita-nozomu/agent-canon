# literature-survey
<!--
@dependency-start
contract skill
responsibility Documents literature-survey for this repository.
upstream design ../canonical/skills.md skill canon registry
upstream design prose-reasoning-graph.md prose graph claim and evidence handoff overlay
@dependency-end
-->


## Reader Map

- Purpose: structures paper search, prior-art mapping, contradictory-source
  hunting, and reusable bibliography output.
- Use When: a task needs external research, literature comparison, source
  reliability checks, or citation-ready survey evidence.
- Section path: Purpose, Use When, and Core References set scope; Mandatory
  Checklist and Canonical Flow are operational rules; Deliverable Shape and
  Boundary define output limits.
- Boundary: do not turn search notes into accepted claims without source
  evaluation and contradiction handling.

## Purpose

文献調査、先行研究整理、関連資料比較を、検索、選定、反証候補の抽出まで含めて扱います。

## Use When

- 研究や設計の前提になる外部資料を集めたい
- survey、代表論文、比較論文、仕様資料を整理したい
- ある主張を支える資料と弱める資料の両方を見たい
- baseline、評価指標、failure mode の根拠を文献ベースで決めたい
- `references/` や `documents/notes/` に残す索引を作りたい

## Core References

- [agents/skills/research-workflow.md](research-workflow.md)
- [agents/workflows/workflow-references.md](../workflows/workflow-references.md)
- [references/README.md](../../references/README.md)
- 必要なら対象 topic の既存 `documents/notes/themes/*.md`
- 必要なら対象 topic の既存 `documents/notes/experiments/*.md`

## Mandatory Checklist

- 外部検索、PDF取得、citation lookup の前に、同じ source / claim が既存の正本にないか確認します。
  保存先の定めがなければ、関連する `references/`、`documents/notes/`、`documents/`、topic report を見ます。
  既存 note がある場合は更新または参照し、並行する正本を増やしません。
- 問いに合う source mix を選び、使える場合は primary / official sources を優先します。
  source type（peer-reviewed paper、preprint、vendor doc、blog など）と関連性を確かめます。
  claim の位置づけに影響する制限・反証資料も探し、source の直接の記述と解釈を分けます。
  複数資料の一致を根拠にするときは、claimごとに転載・共通原典・同じdataや実験への依存を確認します。
  同じ根拠の再掲を独立した裏付けに数えず、結論に影響する依存関係と未確認の範囲を
  既存source noteに残します。
- 回答、report、design に使う source は、Notionが文献の正本なら[既存ページ・DB](../../plugins/notion-summary/skills/notion-summary/SKILL.md)、
  それ以外では既存の tracked note / packet に記録します。どちらでも URL / DOI、access date、
  利用した claim、limitation、保存 artifact の場所を残し、重要な claim は[原文位置](../../references/README.md#source-passages)へ結び付けます。
  query、探索日、採否理由は、探索範囲や除外判断を再現するのに
  必要な場合に残します。
- `prose-reasoning-graph` handoff がある場合は、その unsupported-claim や
  citation/evidence gaps を検索・採否判断の候補として使います。

## Canonical Flow

問いと必要な範囲を決め、既存 source record を調べてから検索します。資料の
信頼性・problem/data/hardware setting・主張への適用可能性を比較し、採用する claim と
それを弱める条件を区別します。必要なら `Known` / `Contested` / `Open` に整理し、
使った source を追跡できる形で記録します。query pack、除外一覧、全 source の要約は、
検索規模や依頼に必要な場合だけ作ります。

用語や探索先が未確定なら、問いに必要な資料へ探索を広げます。用語・人・venues・引用経路から原文へ
たどる必要がある場合は、[Imozuru handoff](README.md#installed-external-skill-handoffs) を source discovery に
使います。返された locator と原文はここで評価・記録し、結論を変え得る代替説明も確認します。
終了時には、必要な根拠が揃った、重要な未確認点が残る、追加探索で新しい資料が
得られなくなった、のどれが判断の根拠かを示します。未探索・アクセス不能・探索した
範囲で見つからなかった状態を区別します。

### Optional multi-route search

一度の検索では答えが揃わない深い調査では、問いから根拠がありそうな探索先を複数考え、
一回目に得た根拠、空振り、矛盾に応じて次の探索先を選び直せます。この選択肢は既存の
`literature-survey` の中で使い、通常の事実確認を増段せず、新しい Skill、台帳、固定カテゴリを
作りません。候補には原著本文・付録、引用・被引用、別分野の用語、公式実装や変更履歴などが
ありますが、毎回すべてを調べる必須枠ではありません。予算と問いに合わせて探索を区切り、
判断に必要な根拠が揃った、次の探索で判断に関わる根拠が増えない、または予算上限に達した
時点で止めます。

初回で近接概念しか見つからず、依頼の中心にある機構や条件を直接支える原著がない場合は、
その不足自体を次の探索の手掛かりにします。残り予算があれば、見つかった機構語・境界条件・
未対応の主張から別の原著や公式経路を選び、直接の支持か類似例かを確認してから止めます。
類似例だけを、依頼された機構の直接証拠として扱いません。

この反復的な探索先の見直しは [Grove の作者記事と実装](../workflows/workflow-references.md#research-experiment-and-reporting)
から着想を得た手法案です。AgentCanon はその Skill、子プロセス、モデル指定、並列数、出力先を
取り込みません。外部 worker を使えない場合は通常の逐次検索を続けます。外部 worker へ渡す場合は
公開 query に限り、非公開の会話・研究資料・認証情報を含めません。

引用・翻訳・要約・自分の解釈を区別し、引用の文字照合に加えて前後文脈・適用条件・
反証を評価します。ユーザーが求めた要約や結論を返し、探索資料を求められた場合は
未解決点と読む箇所を示します。

DOI が既知で書誌同定が必要なら、host shell から
[DOI metadata lookup](../../tools/analysis/documents/literature_metadata.sh) を使えます。標準経路は
doi.org の content negotiation で登録機関へ解決します。Crossref の登録 record に限定した取得には
`--provider crossref` を明示します。raw CSL JSON は metadata の差分確認や再現に役立つ場合だけ保存し、
通常は source URL、取得時刻、確認した原典・範囲を既存の source note に記録すれば十分です。
metadata は source identity の手掛かりであり、claim の根拠や採否を自動で決めるものではありません。
source の確認、contrary evidence、adoption/exclusion はこの Skill が引き続き扱います。

## Deliverable Shape

選んだ source と結論を読める最小の形で示します。`Question`、`Scope`、
`Adopted Source Claims`、`Known` / `Contested` / `Open` などは有用な例であり、
使っていない資料区分や主張のために空欄を作りません。検索・除外の詳細は、採否判断に
影響する場合だけ添えます。

## Boundary

- 研究全体の outer loop は `research-workflow` を使います
- 実験結果の批判的評価は critical review を使います
- reader-facing な report の確認は report review を使います
- repo-wide な workflow や review policy の外部根拠索引は [agents/workflows/workflow-references.md](../workflows/workflow-references.md) に残します。
  この索引は source bibliography であり、検索手順の正本ではありません。
