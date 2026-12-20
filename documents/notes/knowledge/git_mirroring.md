# Git Mirroring
<!--
@dependency-start
contract reference
responsibility Documents Git Mirroring for this repository.
upstream design README.md notes lifecycle index
@dependency-end
-->

## 同期の切り分け

通常の push は `origin`、外部 mirror は別 remote または bare repo の `post-receive`。
[ホスト固有の手順](../github-mirror-procedure.md) と分けて扱います。

```bash
git rev-parse HEAD origin/main
git ls-remote <mirror-remote> refs/heads/main
```

最新値は remote 本体を優先します。差分件数は mirror を fetch してから
`git rev-list --count <mirror-remote>/main..origin/main` で確認。

## Mirror 側だけ遅れたら

1. `git remote -v`、`remote.<mirror-remote>.pushurl` と bare repo の remote URL を照合。
2. 認可済みの `git push <mirror-remote> main` が直接だけ通るなら、hook の command、
   実行ユーザーとその認証を確認。既存の bare mirror 設定を direct push と混同しない。
3. HTTPS の非対話認証エラーは credential helper、SSH は対象ユーザーの
   `ssh -T git@<host>` と鍵の選択・公開鍵登録・権限を確認。鍵が必要なら
   `ssh-keygen -t ed25519 -f ~/.ssh/<mirror-key>`。相手側に渡すのは公開鍵だけ。
   Local と hook で同じ意図の SSH config（利用者と `IdentityFile`）を使う。
4. `git ls-remote` と送った commit を照合して完了。
