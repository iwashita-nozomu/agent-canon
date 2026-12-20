# Wiki Publication
<!--
@dependency-start
contract skill
responsibility Documents Wiki Publication Workflow for this repository.
upstream design ../canonical/CODEX_WORKFLOW.md skill and workflow registry
upstream design ../canonical/CODEX_WORKFLOW.md tool/skill composition contract
upstream design ./README.md runtime and repository separation contract
downstream implementation ../../.codex/personal/skills/wiki-publication/SKILL.md exposes the runtime skill shim
@dependency-end
-->

## 適用範囲

GitHub Wiki への公開を依頼された場合だけ使用する。Wiki は原本ではない。
書き手とレビュー担当を分け、準備と公開の承認を分ける。既存の Git と Quarto
（Pandoc）を使い、このためだけの CLI は設けない。

1. 公開先 `OWNER/REPO`、原本の完全なコミット ID、書き手・レビュー担当、
   明示されたリポジトリ外の作業領域を確定する。作業領域内にあることを実パスで
   確かめ、原本のコミットが存在することを `git cat-file -t` で確認する。
2. `git ls-remote --symref https://github.com/OWNER/REPO.wiki.git HEAD` で Wiki の
   既定ブランチと先端を解決する。未初期化なら停止する。指定領域にそのブランチの
   新しいクローンを作る。既存クローンを使う場合は実際の push 先、現在のブランチ、
   HEAD とリモート先端の一致、作業ツリーと index が空であることを確認する。
3. `Home.md`、`_Sidebar.md`、`_Footer.md` を含むトップレベル Markdown を
   [Pandoc GFM](../../documents/design/formatting.md#markdown-execution) で整形し、
   全ページを原本のコミットマーカー `<!-- AGENT_CANON_WIKI_SOURCE_COMMIT=SHA-->`
   に結び付ける。対象ページだけをファイル名指定で stage し、
   `git diff --cached` で対象外の変更がないことを確認する。差分がなければ終了。
4. `git write-tree` の ID と差分をレビューに渡す。公開は同じ tree、同じ基準 HEAD、
   同じ公開先に対する独立レビューと承認があるときだけ行う。承認後に読み戻して
   一致を確認し、対象だけをコミットする。コミットの `HEAD^{tree}` も照合する。
5. リモートの既定ブランチ先端が変わっていなければ、明示した Wiki URL に
   `git push <wiki-url> HEAD:refs/heads/<default-branch>` で通常 push する。
   強制 push、対象外ブランチへの push はしない。該当 ref を `git ls-remote`
   で読み戻し、公開したコミットと比較する。競合・応答不明・不一致なら停止し、
   観測した状態を報告する。再試行前にリモートを確認する。
