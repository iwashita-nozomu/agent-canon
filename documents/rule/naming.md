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

呼び出し側で対象と役割を区別できる長さにします。モジュール、型、親 path が示す意味は繰り返さず、
同じ操作は動詞を揃え、状態は語で区別します（例: `jobs::list_queued`、`jobs::list_running`）。
名前に複数処理が並ぶなら責務・配置を見直します。永続名は main 統合後も意味が通り、必須 ID と互換名は保持します。

## 文書 filename

英語 lower-kebab-case が既定。`README.md`、[AGENTS.md](../../AGENTS.md)、schema や
manifest 等の固定名は例外です。既存の用語を使い、本文は日本語を基本に、専門用語・原典名と path、
identifier、ToolCall は原表記を保持します。不慣れな語は初出で説明します。
不確かな名前を alias/suffix で温存せず、一連の rename は設計で範囲を定めます。

## 識別子と生成物

公開 API・配布物は利用者の文脈で対象を区別します。Proof/生成物は探索手順でなく theorem profile、
public root、projection 等を名前にします。Python helper/local function は呼び出し側での目的を表します。

## 検証

レビューでは変更した名前を呼び出し側や同じ階層の既存名と並べ、役割を見分ける語が伝わるかを確認します。
設計上の判断になる命名は、採用名と区別の根拠を既存の設計または作業記録に記載します。
