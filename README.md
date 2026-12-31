# agent-canon

<!--
@dependency-start
contract reference
responsibility Documents the standalone AgentCanon source repository and host installation entrypoint.
upstream design PHILOSOPHY.md design-time philosophy
upstream design AGENTS.md source-tree instruction entrypoint
upstream design documents/runtime/bootstrap-runtime.md bootstrap and tool-runtime user contract
downstream design CONTAINER_OPERATIONS.md container operation policy
@dependency-end
-->

AgentCanon は複数のリポジトリで使う Codex の共通指示、スキル、担当別の設定と CLI を配布します。
プロジェクト固有の設計や実行環境は各リポジトリで管理します。

## Quick install

Bash、Git、curl と [ホスト用ツール](documents/runtime/bootstrap-runtime.md#what-is-installed-and-where)がある環境で、
AgentCanon のチェックアウトから実行します。

```bash
./bootstrap.sh --control-parent-root "$HOME" install
```

個人導入では `~/.local/bin` を Codex の PATH に含めます。
[更新と削除](documents/runtime/bootstrap-runtime.md#one-command-family)も同じ入口を使います。

## Source and artifact boundary

導入先の `~/.agents/skills` は `~/agent-canon/.codex/personal/skills` を、
`~/.codex/agents/` の各設定は導入元の対応ファイルを参照します。
共通指示は [ROOT_AGENTS.md](ROOT_AGENTS.md) から個人用設定の
[`developer_instructions`](https://developers.openai.com/codex/config-reference/) に反映します。
利用者が設定した指示と [プロジェクト指示の検索順](https://developers.openai.com/codex/guides/agents-md/)を優先します。

ツールの書き込みは許可された範囲に限ります。ログや一時ファイルは外部の実行領域に置きます。

## Native CLI distribution

[GitHub Releases](https://github.com/iwashita-nozomu/agent-canon/releases) の配布物には
Rust の実行ファイル、ライセンス、ビルド情報を収録しています。単体導入では対象環境のアーカイブを
`.sha256` と照合して展開し、`bin/` を PATH に加えます。
Linux の x86_64 と arm64 向けバイナリは Ubuntu 22.04（glibc 2.35）でビルドします。

`agent-canon --help` でコマンドを確認できます。ソース版の [起動スクリプト](tools/bin/agent-canon) は
`AGENT_CANON_NATIVE_BIN` の指定を優先し、通常はワークスペース、個別パッケージ、PATH の順に実行ファイルを探します。

### Native CLI CI/CD

[リリース工程](tools/README.md#native-cli-release-workflow)は PR で対象環境のビルドを確認し、
`main` の更新ごとに検証済みの配布物を公開します。[同期](documents/runtime/bootstrap-runtime.md#install-source-transition)で
新版の起動を確認してから `~/.local/bin/agent-canon` の参照先を切り替えます。

## External Skills

個人導入と更新は[登録済みの配布元](agents/skills/README.md#external-skill-installation-and-updates)のスキルを対象の Codex に接続します。

## Notionまとめプラグイン（任意）

[Notionまとめ](plugins/notion-summary/skills/notion-summary/SKILL.md) と
[公式 MCP の接続設定](https://developers.notion.com/guides/mcp/get-started-with-mcp#codex-chatgpt)を追加する場合は、
利用する Codex の環境で次を実行します。

```bash
codex plugin marketplace add iwashita-nozomu/agent-canon
codex plugin add notion-summary@agent-canon-extras
```

Notion アカウントの認可は環境ごとに行います。
配布元の更新は `codex plugin marketplace upgrade agent-canon-extras`、
削除は `codex plugin remove notion-summary@agent-canon-extras` です。

## Codex plugin distribution

`codex-user` は指定したコミットから、スキルと参照文書を含む[プラグイン](https://developers.openai.com/plugins/build/plugins)を作ります。
出力先にはソース外の新規または空のディレクトリを指定します。

```bash
export AGENT_CANON_RUNTIME_ROOT="/path/outside-source/agent-canon-runtime"
BUNDLE="$AGENT_CANON_RUNTIME_ROOT/agent-canon-plugin"
agent-canon template-bundle export \
  --source-root . --source-ref HEAD --profile codex-user \
  --output "$BUNDLE"
codex plugin marketplace add "$BUNDLE"
codex plugin add agent-canon@agent-canon-user-bundle
```

登録したスキルは `agent-canon:` で始まります。共通指示と[担当別の設定](https://developers.openai.com/codex/subagents/)は個人導入が扱います。

## Evaluation and archive

`main` を対象に手動で起動した CI の Eval は[既存の配送経路](documents/runtime/runtime-log-archive.md)で
[agent-canon-log](https://github.com/iwashita-nozomu/agent-canon-log) へ保存します。

## Repository layout

| 目的 | 入口 |
| --- | --- |
| 基本方針と開発 | [設計原則](PHILOSOPHY.md)・[開発指示](AGENTS.md)・[更新の手引き](agents/skills/agent-canon-update.md) |
| 作業の進め方 | [ワークフロー](agents/TASK_WORKFLOWS.md)・[担当と分担](agents/canonical/CODEX_SUBAGENTS.md) |
| スキル | [用途別の一覧](agents/skills/README.md#task-skill-sets)・[カタログ](agents/skills/catalog.yaml)・[更新](agents/skills/README.md#updating-skills) |
| 実装と検証 | [ツール](tools/README.md)・[検査](documents/runtime/runtime-profiles-and-check-matrix.md)・[Eval](eval/README.md) |
| 設計と成果物 | [文書](documents/README.md)・[テンプレート](templates/README.md)・[保存先](agents/canonical/ARTIFACT_PLACEMENT.md) |

## License

[Apache License 2.0](LICENSE) を適用します。[ライセンスの方針](documents/agent-canon/agent-canon-licensing-policy.md)を参照してください。
