# Git Mirror Procedure
<!--
@dependency-start
contract reference
responsibility Documents Git Mirror Procedure for this repository.
upstream design README.md notes lifecycle index
@dependency-end
-->


この note は、`origin` 以外の mirror remote を使う host 固有運用を記録するためのテンプレです。
SSH key、remote URL、hook path は環境依存なので、repo の正本ではなく `documents/notes/` に置きます。

## 共通手順

共通の bare repo、hook、同期・認証確認は [Git Mirroring](knowledge/git_mirroring.md) を参照。

## 記録する項目

bare repo・remote 名/URL・hook の場所、認証の前提（秘密は記録しない）、手動同期と失敗時の確認コマンド。
