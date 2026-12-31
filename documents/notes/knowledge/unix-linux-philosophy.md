# UNIX / Linux の設計思想と実装判断

<!--
@dependency-start
contract reference
responsibility Records primary-source research, applicability limits, and rationale for UNIX/Linux-informed implementation decisions without owning coding policy.
downstream design ../../../agents/canonical/ROOT_IMPLEMENTATION.md source-side implementation decisions informed by this research
@dependency-end
-->

2026年10月3日に調べた UNIX の設計資料と Linux の開発規則を、実装上の判断と関連付けます。
判断の原則は[設計規約](../../conventions/software-engineering-principles.md)にあります。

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

## 実装への適用

UNIX のプログラムを組み合わせる考え方は、利用者が出力を次の入力にできる設計に表れます。
例えばコマンドでは、処理結果を標準出力へ、診断を標準エラーへ送ります。
入力全体を保持する必要があるかは、行ごとに結果を確定できるかで判断できます。

ストリームには容量と寿命があります。受け手が遅いときの待機や途中終了は
[入出力の責務](../../../agents/canonical/ROOT_IMPLEMENTATION.md#machine-facing-and-streaming-contracts)です。
資源の確保が途中で失敗したら、確保できた分だけを解放します。

公開インターフェースでは既存の呼び出し側への影響が重要です。
内部構造は、同じ振る舞いを保ちながら責務を整理できる単位で変えられます。
