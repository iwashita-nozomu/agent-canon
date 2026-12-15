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

Read unfamiliar terms against the relevant definition or project usage. Use the
same term for the same concept and explain a necessary term's role at first use.
Make changes in meaning explicit.
In Japanese, use conventional terminology or the established original spelling;
preserve searchable product, API, command, and identifier names.
Use a glossary when repeated reference needs one, and
[notation-definition review](notation-definition-review.md) for an unresolved
definition or inconsistent meaning.

## Japanese revision

資料で確認した主体・動作・条件・理由から、読者に必要な説明を組み立てます。
意味が伝わる形を得てから重複や枝葉を削り、最終稿だけで内容を追えるか読み返します。
この着想は [Kazuki Ota「AI の謎な説明文を直すスキル」](https://zenn.dev/microsoft/articles/explain-before-shorten) によります。

説明と報告は、対象の作用・条件・結果を肯定形で述べます。失敗や保留には確認した原因と
現在の状態を示します。主体や対象が切り替わる文では、その名前を明示します。
例えば「成功しました」は「CIのLinux版起動試験が成功しました」と具体化します。

文の分割・統合では、接続、修飾、条件、因果の関係を保ちます。数値・対象・時制・主張の比重、
断定と可能性、許可と義務、説明・依頼・予定の区別を照合します。確認できた主体と因果を使い、
必要な専門用語や比喩、数理的意味、直接引用の原文と出典を保ちます。

| 原文 → 推敲例 | 保持する意味 |
|----|----|
| 「入力が妥当な場合、APIは結果を保存できる」→「入力が妥当なら、APIは結果を保存できる」 | 妥当性の条件と可能性 |
| 「設定変更後に処理が失敗。変更者は不明」→「設定変更後に処理が失敗しました。変更した担当者は不明です」 | 時間的な順序と、主体について確認できた範囲 |

## Structure before writeout

[共通の返答指針](../../ROOT_AGENTS.md#task-entry) と[日本語の説明](#japanese-revision) を、
検証結果、完了報告、IssueとPRにも適用します。

依頼全体の問いに対し、定義・仕様・実装・観測から根拠を示し、その事実から導ける判断を述べます。
原因は結果までの作用をたどり、変更案は担当する処理や項、変更内容、要求を満たす理由を示します。
結論が変わる前提は元の資料や実装で調べ、残る不足がどの判断に影響するかを明示します。

数値は判断に関係する量を選び、対象・量の意味・単位、無次元量なら定義を示します。
比較が必要な場合は量・単位・条件をそろえ、必須条件の成否から、依頼で重視する違いへ進みます。
数値差は、得られたばらつき・測定精度と、依頼で意味を持つ尺度に照らします。
観測順序と優劣の判断を分け、候補を区別する根拠が不足する指標は判断上同程度と示します。
採用は、依頼に沿う有効な根拠がある場合に決めます。
優先順位で結論が変わる場合は、判断を分ける条件を示します。
比較値が未取得なら観測できた状態を述べ、代理指標は調査の手掛かりとして使います。

結論と要約を本文の根拠に照らし、成立する条件と答えを確認します。理由・前提・反証・検証範囲は
判断に関わる箇所へ添えます。IssueとPRにもチャットと同程度の結論・根拠・限界を残します。

## Completion reports

依頼された結果と、その根拠を報告します。未完了の成果は理由と現在の状態を示します。
採用・棄却した方法や公開・適用の状態は、判断や次の対応に関わる場合に理由を添えます。
進捗報告では新しく判明した結果を伝えます。

## Choose the presentation

依頼全体への答えと根拠を追える構成にします。分類は依頼された場合か、区別が答えや対応を
変える場合に使い、全体の判断を支える事実と条件を残します。
