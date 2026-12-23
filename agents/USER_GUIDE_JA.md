<!--
@dependency-start
contract reference
responsibility Documents the Japanese user journey for the standalone AgentCanon runtime.
upstream design ../documents/runtime/bootstrap-runtime.md shared runtime guide
upstream implementation ../bootstrap.sh Host lifecycle entrypoint
downstream design ../documents/runtime/runtime-log-archive.md eval archive route
@dependency-end
-->

# AgentCanon 利用ガイド

このガイドは、AgentCanon の source checkout を親レポに埋め込まずに、共有
tool runtime として使う人向けです。project のビルド、テスト、GPU、GitHub 操作は
project / host workflow の責務であり、AgentCanon の tool container に持ち込みません。

## 最初の一回

`<authorized-parent-root>` は明示的に許可された親レポの root、`<project-root>` は
解析対象の project root とします。通常の配布・更新はホスト上で完了し、コンテナを起動しません。既定 runtime は control root の
`.runtime/` です。これは bootstrap だけが所有する ignored directory で、一般の
eval/report/log output を source tree に置く許可ではありません。

```bash
ROOT=<authorized-parent-root>
BOOTSTRAP=/path/to/agent-canon/bootstrap.sh

"$BOOTSTRAP" --control-parent-root "$ROOT" install
```

control root は必須です。runtime root を指定した場合も control root の下でなければ
ならず、symlink を通した脱出も拒否されます。`$HOME/.cache`、`$HOME/.local`、global
`CODEX_HOME`、source tree の一般ディレクトリを暗黙の保存先にしません。

## Codex を起動する

標準の Codex CLI またはアプリを直接起動します。AgentCanon はスキル・共通指示・ロールを配布するだけで、セッションの起動を仲介しません。

control root に `$HOME` を明示した場合、install / update は次のリンクを管理します。

```text
~/.agents/skills               -> ~/agent-canon/.codex/personal/skills
~/.codex/agents/<role>.toml   -> ~/agent-canon/.codex/agents/<role>.toml
```

install / update は Git 追跡された `~/agent-canon/.codex/personal/skills/` を
`~/.agents/skills` へディレクトリ単位でリンクします。正常なリンクは維持し、通常のスキル更新は Git pull だけで反映します。
保守者は正本と catalog の変更に対応する adapter を同じ commit に含めます。利用時の生成・転送・全削除は行いません。uninstall が削除するのは
AgentCanon所有のディレクトリリンクだけです。

共通指示は `~/.codex/config.toml` の `developer_instructions` から渡します。
既存の個人設定を優先し、AgentCanonの既定値には `# AgentCanon` が付きます。
`~/.codex/AGENTS.md` はシンボリックリンクを含め、利用者が管理します。
Codexは各階層で `AGENTS.override.md`、`AGENTS.md`、`ROOT_AGENTS.md` の順に1件を選びます。
個人が設定した代替ファイル一覧を優先します。役割ごとのスキルは `~/.codex/agents/*.toml` が案内します。
標準のローカルプラグインを併用している環境では、プラグインがフックを、
上記のリンクがスキルを提供します。変更は新しいCodexセッションから有効です。
Codexの `/hooks` で更新されたフックの内容を確認し、実行を許可できます。

## Tool を呼ぶ

Rust の既存 first-class command は公開形を保ちます。

```bash
agent-canon docs check ...
agent-canon structured-analysis ...
```

外部ツールとプロジェクトのプログラムは、各実行環境で直接呼び出します。
AgentCanon の catalog はコマンドの案内であり、実行仲介ではありません。

## Eval と agent-canon-log

評価はネイティブ CLI で直接実行します。main の評価は標準 Actions runner と
artifact に保存し、既存 archive owner が検証・公開します。旧 volume に残る
未公開結果は消さず、旧版と正規 archive owner で回収します。

## 更新と削除

`bootstrap.sh ... update` と `sync` はホスト上で配布を更新します。
`uninstall` は所有するリンクとscheduler設定のみを外します。
旧常駐環境・volume・未公開spoolは自動で読取・移行・削除しません。
必要な旧データは別途、旧版と正規archive ownerで明示的に回収します。

## AgentCanon を編集する場合

Template や派生 repo の編集は、親レポが指定する repository-topic lifecycle の ignored
checkout `<anchor>/workspace/<topic>/agent-canon` で行います。parent/same-repository
branch は `linked-worktree`、dependency repository は `independent-clone` を選びます。親レポに
submodule、vendor checkout、source symlink、AgentCanon の tests や eval 名を追加しません。
AgentCanon を変更したら AgentCanon 側の branch/PR/main readback を完了し、親レポ側は
その後に必要な source revision だけを更新します。

Issue の責務を混ぜないでください。[#841](https://github.com/iwashita-nozomu/agent-canon/issues/841)
は local bootstrap、shared runtime、source side-effect、skill isolation、eval/archive
lifecycle、[#821](https://github.com/iwashita-nozomu/agent-canon/issues/821) は prebuilt
artifact の build/distribution です。

## 詳細な owner

- [Standalone Bootstrap And Shared Tool Runtime](../documents/runtime/bootstrap-runtime.md)
- [Container Operations](../CONTAINER_OPERATIONS.md)
- [Runtime Log Archive](../documents/runtime/runtime-log-archive.md)
- [Runtime Profiles And Check Matrix](../documents/runtime/runtime-profiles-and-check-matrix.md)
- [AgentCanon Update Skill](skills/agent-canon-update.md)
