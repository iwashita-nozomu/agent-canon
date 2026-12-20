# Git Mirroring
<!--
@dependency-start
contract reference
responsibility Documents Git Mirroring for this repository.
upstream design README.md notes lifecycle index
@dependency-end
-->


この note は、template repo で Git mirror を組むときの確認観点をまとめたものです。
特定 repo の URL や bare path を正本にせず、再利用できる運用パターンだけを残します。

## この文書の読み方

`origin` と外部 mirror の差、bare hook と認証の切り分けに使います。

## 想定する構成

通常の push は `origin`。外部 mirror は別 remote、または bare repo の `post-receive` が担当します。

## どこを見るか

`git remote -v` と bare repo の `config`、`hooks/post-receive` を確認します。
SSH の参照先は利用ユーザーの SSH config と mirror 用公開鍵です。

## 典型的な失敗

`origin` だけ成功したら、hook 実行ユーザーの権限と mirror 側認証を確認します。
HTTPS の資格情報や SSH の鍵が interactive shell と同じとは限りません。

## 通すときの確認

次節の remote readback で停止箇所を特定してから、必要な mirror 手順だけ実行します。

## 実際の確認手順

```bash
git rev-parse HEAD origin/main
git ls-remote <mirror-remote> refs/heads/main
```

Remote 本体を優先します。差分件数は mirror を fetch した後
`git rev-list --count <mirror-remote>/main..origin/main`。

## mirror が遅れているときの通し方

### 1. remote 設定を確認する

`git remote -v` と `git config --get-all remote.<mirror-remote>.pushurl`、
bare repo の remote URL を照合。SSH URL は `git@<host>:<org>/<repo>.git`。

### 2. まずは direct push を試す

認可された更新なら `git push <mirror-remote> main`。Direct のみ成功するなら bare hook と実行ユーザーを調べます。

### 3. bare repo mirror を確認する

Bare 側の `hooks/post-receive` が使う remote と `config` を照合。既存の mirror 指令を見て、direct push と区別します。

### 4. 認証方式を決める

HTTPS の `terminal prompts disabled` は非対話資格情報を確認。既存 credential
helper か SSH を使い、`ssh -T git@<host>` は対象ユーザーで実行。公開鍵エラーは
鍵の選択と相手側の登録・権限を確認します。

### 4.1 SSH 鍵を作る

鍵が必要な場合は `ssh-keygen -t ed25519 -C "<email-or-label>" -f ~/.ssh/<mirror-key>`。相手側へ登録するのは `.pub` のみ。再度 SSH を確認。

### 4.2 SSH config をそろえる

```sshconfig
Host <host>
  HostName <host>
  User git
  IdentityFile ~/.ssh/<mirror-key>
  IdentitiesOnly yes
  StrictHostKeyChecking accept-new
```

Local と bare hook の SSH 実行環境で意図した設定を使います。

### 5. 通ったあとに再確認する

`git ls-remote <mirror-remote> refs/heads/main` が `git rev-parse HEAD` と一致すれば main が同期済み。
