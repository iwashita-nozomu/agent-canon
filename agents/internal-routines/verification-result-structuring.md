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

1. Read unfamiliar terms against the relevant specification, source definition,
   or existing project usage. Keep the same term for the same concept and make
   a changed meaning explicit. If the meaning is unresolved, state that gap.
2. At first use, briefly explain a necessary term's role in this task. An acronym's
   English expansion alone may leave that role unclear. When the reader has no
   reason to learn an internal name, describe the actual action or object instead.
3. In Japanese, use a conventional Japanese term or retain the established
   original spelling. Preserve searchable product, API, command, and identifier
   names. Explain them in ordinary Japanese instead of coining a Japanese name.

Apply these decisions while drafting and rereading. A brief inline explanation
usually suffices; a glossary is useful only when the document needs repeated
reference. Use [notation-definition review](notation-definition-review.md) for
an unresolved definition or inconsistent meaning that needs separate review.

## Japanese revision

説明は、確認した対象の作用・条件・結果を肯定形で述べます。説明のための否定表現は、
その文で伝えるべき実際の挙動や状態に言い直します。問いに含まれない解釈を打ち消すだけの文は
省きます。失敗や保留は、確認した原因と現在の状態を伝えます。
例えば「署名検証が失敗し、公開を保留しています」と書きます。

返答・進捗・完了報告では、各文から「誰・何が、何に対して、何をしたか」が
分かるように書きます。処理主体や対象が切り替わる文・箇条書きには、その名前を
明示します。完了・成功・失敗を報告するときは、処理名と対象を含めます。
例えば「取り込みました」は「私は修正PRをmainへマージしました」、
「成功しました」は「CIのLinux版起動試験が成功しました」と具体化します。
主体を確認できない場合は、その主体が未確認であることを明記します。

日本語の説明を作成・推敲するときは、読者が知るべきことを、資料で確認した主体・動作・
条件・理由の関係から組み立てます。意味が伝わる形を得てから、重複と主題に不要な補足を
削ります。説明は一つの最終稿にまとめ、その稿だけを読み、欠けた前提やつながりを補います。
説明を先に組み立てる着想は [Kazuki Ota「AI の謎な説明文を直すスキル」](https://zenn.dev/microsoft/articles/explain-before-shorten) によります。

操作や結果が追えない抽象語・比喩は、資料で確認できる内容へ具体化します。
文を分割・統合しても、接続、修飾、否定、条件が掛かる先を保ちます。主体と因果は
資料で確かめられたものを使います。直接引用は原文と出典を保ちます。
自然な表現、意味を担う比喩、必要な専門用語は活かします。

推敲前後で、数値・対象・時制・主張の比重、断定と可能性、許可と義務、説明・依頼・
予定の区別を照合します。次の例では、右欄の条件を維持します。

| 原文 → 推敲例 | 保持する意味・根拠 |
| --- | --- |
| 「APIが入力を整える」→「APIが入力の前後の空白を除去する」 | 空白除去が前後の説明や実装から確認できる場合の具体化 |
| 「入力が妥当な場合、APIは結果を保存できる」→「入力が妥当なら、APIは結果を保存できる」 | 妥当性の条件と可能性。「必ず保存する」へ変えない |
| 「実装は完了。検証は明日予定」→「実装は完了しました。検証は明日行う予定です」 | 実装の完了と検証の予定 |
| 「設定変更後に処理が失敗。変更者は不明」→「設定変更後に処理が失敗しました。変更した担当者は不明です」 | 時間的な順序と不明な主体。担当者や因果を創作しない |
| 「readbackする」→「保存した内容を読み直し、期待した内容と一致するか確認する」 | 実際の確認内容を説明する。内部の手順名を新しい日本語名へ置き換えない |
| 「SCIPで定義を探す」→「SCIP（ソースコードの索引を交換するプロトコル）で定義を探す」 | 原語を保ち、読者に必要な役割を初出で説明する |

## Structure before writeout

[共通の返答指針](../../ROOT_AGENTS.md#task-entry) と[日本語の説明を組み立てる指針](#japanese-revision) は、
検証結果、完了報告、IssueとPRの報告に適用します。

結論を作るときは、依頼の問いと対象範囲、求められた答えを確かめます。選択や採否を問われたら、
依頼や仕様の条件に照らして答えます。変更を問われたら、現在の挙動を生む処理や項、どこをどう
変更するか、その変更で要求を満たす理由を示します。

問いに答える根拠を、対象の定義、仕様、実装、観測から選びます。根拠を先に示し、
個々の事実がつながると、依頼全体について何が言えるかを述べます。
原因を問われた場合は、結果までの作用をたどります。
結論を変えうる事実があれば、該当する条件と元の根拠を確認します。根拠が不足する場合は、
該当する資料や実装を調べ、残る不足がどの判断に影響するかを示します。

数値は判断に関係する量に絞り、対象・量の意味と、単位または無次元量の定義を示します。
比較が答えに必要な場合は、対象と条件をそろえます。採否を決める必須条件を先に示し、
条件を満たす候補の違いを、依頼や仕様で重視する順に述べます。優先順位が未確定で結論が変わる場合は、
判断を分ける条件を述べます。数値を比較するときは、同じ量を同じ単位で示し、
選んだ対象や大小・増減が結果と一致するかを確かめます。比較値が未取得なら、
観測できた状態を述べます。代理指標は確認箇所を探す手掛かりに使います。

結論と要約を本文の根拠に照らして読み返し、述べた答えと成立する条件が一致するかを確かめます。
根拠と理由は結論の近くに置きます。
前提、反証、検証範囲は判断を左右する箇所に添えます。
IssueとPRにはチャットと同程度の結論・根拠・限界を記載します。進捗報告は新しく判明した結果を伝えます。

## Completion reports

依頼された結果を報告し、未完了の成果があればその理由を示します。試行や公開・適用の
状態は、結論や次の対応に影響する場合に、確認できた事実を添えます。

## Choose the presentation

依頼全体への答えと根拠を読み手が追える形にします。分類は、依頼された場合か、
区別によって答えや対応が変わる場合に使います。全体の判断を支えたり変えたりする細部を選びます。
判断に関係しない情報は、関係しない理由の説明も含めて省きます。
