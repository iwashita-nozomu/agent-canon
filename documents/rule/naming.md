<!--
@dependency-start
contract policy
responsibility Documents 文書および識別子の命名規約。
upstream design ./README.md document rule canon index
downstream implementation ../../tools/runtime/dispatch/agent-canon/src/convention_compliance.rs convention validation
@dependency-end
-->

# 命名

この文書は、文書、実装、artifact、運用識別子に共通する命名の正本です。
言語や tool に固有の細則は、それぞれの owner 文書へ委ねます。

## 基本方針

- 名前は、呼び出し側やファイルを参照する側で対象と役割を見分けられる長さにします。モジュール、型、親ディレクトリが示す共通の意味は、その文脈に委ねます。
- 一緒に使う名前を並べ、見分けるために必要な違いを、既存の用語で表します。同じ操作では動詞をそろえ、対象や状態が違うならその語で区別します。例えば `jobs::list_queued` と `jobs::list_running` は、どちらもジョブの一覧を返し、対象の状態で区別できます。
- 一つのファイルや関数の名前には、安定した責務を一つ表します。複数の処理を表す長い名前が必要になったら、既存のモジュールや型が担う責務と、追加する処理の置き場所を見直します。
- 永続ファイルは、`main` 統合後のリポジトリとパスで意味が通じる名前にします。Issue 番号などの必須識別子と、互換性を保つ外部名は保持します。

## 文書 filename

- 文書 filename は英語にします。owner 指定のない prose 文書では、英語 lower-kebab-case を既定にします。
- `README.md`、[AGENTS.md](../../AGENTS.md)、external schema、tool、manifest など owner が固定する名前は例外です。
- 既存文書の名前や用語を参照し、読者が探す語を採用します。
- 本文の説明は日本語を基本とし、定着した専門用語や原典の名称は必要に応じて原語を保ちます。
  読者に馴染みのない用語は初出で意味や役割を短く説明し、不自然な訳語を作りません。
  path、identifier、ToolCall、外部で固定された名前は原表記を保ちます。
- 互換 alias や一時的な suffix を追加して不確かな名前を温存せず、既存 family と一緒に rename する必要がある場合は design で境界を固定します。

## 識別子と生成物

- 公開 API や単体で配布する生成物の名前には、利用者に見える文脈で対象を区別するための語を含めます。
- proof や generated artifact は探索手順ではなく、対象 theorem profile、public root、projection などの安定した対象を表します。
- Python helper / local function は、`tools/bin/agent-canon helper-function-inventory` が推定する role と整合する action token を含めます。

## 検証

レビューでは変更した名前を呼び出し側や同じ階層の既存名と並べ、役割を見分ける語が伝わるかを確認します。
設計上の判断になる命名は、採用名と区別の根拠を既存の設計または作業記録に記載します。
