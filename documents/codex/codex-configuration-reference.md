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

### Hook Severity Policy

Runtime hooks must not become the reason normal read-only inspection, validation,
repair, or PR evidence work cannot proceed. AgentCanon therefore uses these
severity rules:

- `block` is reserved for high-confidence public-accident prevention such as
  obvious API keys or private keys in a prompt. Add new runtime blockers only
  when the finding is deterministic, mechanically fixable, and safer to stop
  immediately than to continue.
- Process, search, reuse, planning, review completeness, style, OOP,
  module-boundary, helper-first, log-surface, notebook, and closeout discipline
  findings are warning/evidence by default. They should be fixed before
  closeout, but they must not require moving hook config aside or disabling
  hooks to keep working.
- Active dispatcher failures are fail-open except for the high-confidence
  secret and unauthorized destructive-Git decisions. Local spool failure never
  changes either safety decision. Retired analyzer findings are produced by
  their explicit owner command or skill, not downgraded child-hook output.
- GitHub publication, review, planning, style, OOP, log-surface, notebook, and
  closeout evidence remain owned by their explicit tools and workflow gates;
  they are not active hook work.
- AGENTS / ROOT_AGENTS policy prose should first ask whether a rule belongs in
  a checker, warning hook, closeout gate, role TOML, workflow eval, or PR gate
  before adding more prompt-only prohibitions.

Legacy forwarders and migration wrappers report migration evidence through
stable warning fields. A deprecated forwarder emits `*_FORWARDER=deprecated`,
`*_FORWARDER_SEVERITY=fix-now`, caller chain, and the canonical command route.
The tool implementation owns detailed fields such as `FORWARDER_CALLER`,
`FORWARDER_ACTION`, `FORWARDER_PROMPT`, and `caller_process_chain`; this
configuration reference owns the operator-facing routing policy.
