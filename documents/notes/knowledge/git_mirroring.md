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

まず、local と `origin` が一致しているかを見ます。

```bash
git rev-parse HEAD
git rev-parse origin/main
```

次に、mirror 先の実際の先頭を見ます。fetch 済みの local tracking ref ではなく、remote 本体を見るのが安全です。

```bash
git ls-remote <mirror-remote> refs/heads/main
```

差分件数は、次で見られます。

```bash
git rev-list --count <mirror-remote>/main..origin/main
```

ただし、このコマンドは local の tracking ref を使うので、厳密に見たいときは先に `git fetch <mirror-remote>` するか、`ls-remote` の結果を優先します。

## mirror が遅れているときの通し方

### 1. remote 設定を確認する

```bash
git remote -v
git config --get-all remote.<mirror-remote>.pushurl
git --git-dir=/mnt/git/<repo>.git config --get remote.<mirror-remote>.url
```

少なくとも、local repo と bare repo の両方で mirror remote が正しい必要があります。

SSH を使うなら、どちらも次の形にそろえるのが分かりやすいです。

```text
git@<host>:<org>/<repo>.git
```

### 2. まずは direct push を試す

```bash
git push <mirror-remote> main
```

これで通れば、mirror 経路の問題ではなく bare repo hook 側の問題です。

### 3. bare repo mirror を確認する

```bash
sed -n '1,120p' /mnt/git/<repo>.git/hooks/post-receive
sed -n '1,120p' /mnt/git/<repo>.git/config
```

bare repo 側で `git push --mirror <mirror-remote>` を呼ぶ設計なら、hook と bare repo の remote 設定が一致している必要があります。

### 4. 認証方式を決める

この環境で一番詰まりやすいのは認証です。症状が

```text
fatal: could not read Username for 'https://<host>': terminal prompts disabled
```

であれば、HTTPS remote は見えていても資格情報が渡っていません。

対策は次のどちらかです。

- HTTPS token を credential helper 経由で渡す
- SSH remote に切り替えて、bare repo と local repo の両方で鍵を使う

SSH を使う場合は、次も確認します。

```bash
ssh -T git@<host>
```

ここで

```text
Permission denied (publickey)
```

が出るなら、鍵ファイルはあっても mirror 先への登録がまだです。

### 4.1 SSH 鍵を作る

```bash
ssh-keygen -t ed25519 -C "<email-or-label>" -f ~/.ssh/<mirror-key>
```

```bash
cat ~/.ssh/<mirror-key>.pub
```

この公開鍵を mirror 先に登録してから、再度 `ssh -T git@<host>` を試します。

### 4.2 SSH config をそろえる

```sshconfig
Host <host>
  HostName <host>
  User git
  IdentityFile ~/.ssh/<mirror-key>
  IdentitiesOnly yes
  StrictHostKeyChecking accept-new
```

この設定があると、local repo と bare repo の両方で同じ鍵を使いやすくなります。

### 5. 通ったあとに再確認する

```bash
git ls-remote <mirror-remote> refs/heads/main
git rev-parse HEAD
```

この 2 つが一致すれば、少なくとも `main` の mirror は完了です。
