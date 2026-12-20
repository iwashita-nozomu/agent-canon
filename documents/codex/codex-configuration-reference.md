<!--
@dependency-start
contract reference
responsibility Documents Codex Configuration Reference for this repository.
upstream design ../../ROOT_AGENTS.md template-root Codex runtime entrypoint
upstream implementation ../../.codex/config.toml shared project-scoped Codex config
upstream implementation ../../.codex/hooks.json hook-based runtime startup context
@dependency-end
-->

# Codex Configuration Reference

Codex CLI の設定キー、優先順位、利用可能なフラグは上流の仕様です。
変更前に `$openai-docs` と対象機の `codex --version`、`codex --help`、
該当サブコマンドの `--help` を確認してください。
この文書では AgentCanon 固有の設定の所在とフックの運用だけを扱います。

| 変更対象 | 正本 |
| --- | --- |
| このリポジトリの Codex 設定・エージェント登録 | [`.codex/config.toml`](../../.codex/config.toml) |
| フック登録・実行方法 | [`.codex/hooks.json`](../../.codex/hooks.json)、[`.codex/README.md`](../../.codex/README.md) |
| エージェントへの共通指示 | [AGENTS.md](../../AGENTS.md)、[ROOT_AGENTS.md](../../ROOT_AGENTS.md) |
| スキルの配置と参照 | [Skill Paths](../../agents/canonical/skills.md#skill-paths) |
| 上流仕様・使用中の CLI が受け付ける引数 | `$openai-docs`、対象機の CLI ヘルプ |

ユーザーや端末固有の設定はプロジェクト設定に入れません。
変更した設定だけを、対象の Codex 実行経路で確認します。
フックのイベントと失敗時の挙動は
`tools/bin/agent-canon codex-hook --contract` で確認できます。
