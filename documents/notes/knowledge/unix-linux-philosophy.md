# UNIX / Linux の設計思想と実装判断

<!--
@dependency-start
contract reference
responsibility Records primary-source research, applicability limits, and rationale for UNIX/Linux-informed implementation decisions without owning coding policy.
downstream design ../../../agents/canonical/ROOT_IMPLEMENTATION.md source-side implementation decisions informed by this research
@dependency-end
-->

## 対象と読み方

調査日: 2026-10-03。対象はコードの設計・修正・レビューに使える判断であり、
Linux distribution の比較、ライセンス判断、全kernel subsystemの設計監査ではない。
古典UNIXの設計者の記述、Linux kernelの公式開発規則、実際のI/O仕様を分けて読む。
それらを一つの不変な「Linux公式哲学」として扱わない。

以下の「資料の主張」は原著の要約、「適用判断」はAgentCanonへの設計上の翻訳である。
一般原則の正本は [ソフトウェア工学原則](../../conventions/software-engineering-principles.md)、
実装時の具体的判断は [Implementation decisions](../../../agents/canonical/ROOT_IMPLEMENTATION.md#machine-facing-and-streaming-contracts)。
このnoteは任意の出典・反例資料であり、独立した実装義務やvalidation gateを追加しない。
必要な時だけ読み、常時読込や全項目checklistにしない。

## 一次資料と確認範囲

| ID | 資料・確認した節 | この調査で使う根拠 |
| --- | --- | --- |
| S1 | McIlroy, Pinson, Tague, [UNIX Time-Sharing System: Foreword](https://onlinelibrary.wiley.com/doi/10.1002/j.1538-7305.1978.tb02135.x) (1978)、Style。本文は[HTML transcription](https://danluu.com/mcilroy-unix/)で確認 | 小さな責務、次のprogramへの出力、非対話的な合成、道具による反復労力の削減 |
| S2 | Ritchie, [The Evolution of the Unix Time-sharing System](https://www.nokia.com/bell-labs/about/dennis-m-ritchie/hist.pdf)、Pipes (PDF印刷頁9–10) | 単独利用とpipelineで同じcommandを使うこと、記法と実装の改善 |
| S3 | Pike, [Notes on Programming in C](https://www.lysator.liu.se/c/pikestyle.html) (1989)、Introduction / Comments / Complexity / Programming with data。原著のHTML転載 | 読みやすさ、データ表現、測定と複雑化の費用、規則の機械的適用への警告 |
| S4 | Linux, [Coding style](https://docs.kernel.org/process/coding-style.html)、Functions / Centralized exiting / Commenting / Data structures / Function return values | 凝集した関数、理由と構造が分かる記述、解放と失敗経路、戻り値の意味 |
| S5 | Linux, [Getting the code right](https://docs.kernel.org/process/4.Coding.html)、Pitfalls / Code checking tools / Documentation | 過剰抽象化・未使用の将来機能・過剰inlineを避け、実際の欠陥と根拠に向ける |
| S6 | Linux, [The Linux Kernel Driver Interface](https://docs.kernel.org/process/stable-api-nonsense.html)、内部interfaceとStable APIの議論 | 利用者側境界とkernel内部APIの区別、内部変更時に同時に利用側を直すこと |
| S7 | Linux, [Adding a New System Call](https://docs.kernel.org/process/adding-syscalls.html)、System Call Alternatives / Designing the API | 新規公開APIより既存機構を先に検討し、既存のdescriptorや通知機構との合成を考える |
| S8 | Linux, [Handling regressions](https://docs.kernel.org/process/handling-regressions.html)、重要事項と引用集 | 形式上のABIより実際の利用を守る強い互換性方針。2026年1–2月の説明も確認 |
| S9 | Linux, [Submitting patches](https://docs.kernel.org/process/submitting-patches.html)、Describe your changes / Separate your changes | 原因・利用者への影響・理由の説明、一つの論理変更、性能主張の根拠 |
| S10 | Linux man-pages, [pipe(7)](https://man7.org/linux/man-pages/man7/pipe.7.html)、I/O on pipes and FIFOs / Pipe capacity | byte stream、EOF、SIGPIPE/EPIPE、descriptor lifetime、有限容量 |

公式Web文書は更新される。上のdateと節は確認対象を示し、kernel versionの固定や
新しい依存pinを要求するものではない。転載S1/S3は原著本文として読み、転載者や
検索結果の解説をLinux公式規則の根拠にはしていない。

## 調査結果と適用限界

### 1. 小ささの目的は、責務を理解して組み合わせられること

S1/S2: 再利用する command の出力を次の入力へ。既存 API・設定の合成を基準に、同じ責務の第二実装は作らない。分割の IPC・変換・同期コストを数え、microservice や一関数一ファイルを一律に選ばない。

### 2. 方針と機構を分けるが、将来のための階層を増やさない

S5/S7: 既存 interface・I/O・通知を使い、未使用の抽象を作らない。実行・環境・表示の方針は caller、計算は機構に置く（SEP-05）。必要な移植境界まで禁じない。

### 3. 制御分岐を増やす前に、データの形を見直す

S3/S4: 型・単位・状態・所有権を直接表す。小さい table や標準 collection で足りれば DSL は不要だが、意味の異なる条件は隠さない。C・時代固有の慣習は一括採用しない。

### 4. 出力は表示だけでなく、他のprogramとの契約

S1/S7: 既存 protocol を優先し、通常の機械向け CLI は stdout に結果、stderr に診断。encoding、framing、escaping、順序、終了、部分結果を必要範囲で定義。標準 parser を使い、表示の再 parse や未信頼入力の shell 文字列埋込み、精度や効率を壊す文字列化は避ける。

### 5. pipeの見た目が単純でも、容量・終了・所有権は消えない

S10: pipe は有限容量の byte stream。最後の writer が閉じると EOF、reader がなければ SIGPIPE（無視時 EPIPE）。framing、partial I/O、backpressure、取消と descriptor 所有権を設計する。固定容量・無制限 buffer・万能 retry は前提にせず、短く読む consumer と全件要求を区別する。

### 6. 明瞭な失敗と資源解放は、小さくする対象から除外しない

S4/S5: 取得済み資源だけを一貫して解放する。lifetime、借用、部分取得、取消、並行アクセスを明示し、RAII など既存の scoped cleanup を使う。元の失敗を保持し、ライブラリから process を終了しない。到達しない経路向けの guard は増やさない。

### 7. 利用者の互換性と、内部実装を変える自由を区別する

S6/S8: Linux の利用者互換性は ABI 署名以上であり、内部 API と区別する。不具合だったことだけでは破壊を正当化しない。AgentCanon では永久固定にせず、実 caller、契約、権限を確認し、認可された修正に必要な caller/test/doc を移行する。互換性との実際の衝突は報告する。

### 8. 実証的な単純さは、玩具入力向けの単純さと異なる

S3/S5/S9: 予想だけの最適化を避け、要求規模で成立する簡潔な方式を選ぶ。定数、I/O、copy、保持状態まで考慮。必要な性能主張は規定環境で比較し、実行不能なら未検証とする。一律に benchmark は追加しない。

### 9. 小さな変更単位は、必要な修正を途中で切ることではない

S1/S9: 一つの論理変更とし、原因・影響・理由、必要な caller・test・doc を揃える。独立した変更は分けるが stub/第二実装の温存には使わない。行数・checker 通過を品質の代替にせず、kernel 固有の書式も輸入しない。

## 既存規則との対応と限定的な追記

| 判断対象 | 既存の正本 | この調査の位置づけ |
| --- | --- | --- |
| 責務と再利用 | SEP-03/05/08、Simplest complete implementation | 既存正本の判断を参照する。新しい一般則は追加しない |
| 入力、出力、失敗、資源 | SEP-01/02/07/13/14、Contract and valid domain、Reachable abnormal conditions | 既存契約を維持する。機械向けCLI/streamの境界だけを次行で具体化する |
| 機械向けCLIとstream | [Machine-facing and streaming contracts](../../../agents/canonical/ROOT_IMPLEMENTATION.md#machine-facing-and-streaming-contracts) と実際のcaller契約 | 結果とdiagnosticの区別、framing/end-of-input、status、partial結果、streamのEOF/backpressure/cancelを必要な場合だけ扱う |
| API互換性、移行、検証 | Public API additions、SEP-09/10/11、RC-09 | 既存のAPI、移行、検証ownerが引き続き正本。研究noteは別のgateを作らない |

機械向けCLIと実際のstream境界に関する上記の条件付き判断だけを、既存のsource-side
implementation ownerへ接続する。その他の調査項目はSEPと既存ownerの根拠・適用限界を
説明するもので、新しいsource-free consumer要件、skill、checker、schema、配布adapter、
execution routeは作らない。

## 適用例と反例

以下は設計を比較する仮想例であり、実在APIの能力やtest成功を主張するものではない。

### 行単位の変換command

既存 parser → 変換 API → serializer。CLI が診断と終了を所有し、失敗を成功にせず、部分出力の有効性を決める。原子的な全件公開が必要なら既存 transaction を選ぶ。

### 数値計算libraryと表示

dtype・shape・精度を保持する計算 API を合成し、表示は caller に残す。subprocess 用に文字列化して再 parse する案は余計な契約を負う。

### 二段階の資源取得

A の後に B の取得が失敗したら A だけ解放。借用資源と未取得の B は解放しない。既存の scoped lifetime を使い、到達する部分取得と取消だけを検証する。

## 調査の限界

資料から得た設計上の根拠と反例であり、遵守率・欠陥率・行数の改善を測ったものではない。Linux 全体や原文 archive を代替せず、各 PR は変更契約を別に検証する。
