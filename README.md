# agent-canon

<!--
@dependency-start
contract reference
responsibility Documents the standalone AgentCanon source repository and its shared tool runtime entrypoint.
upstream design PHILOSOPHY.md design-time philosophy
upstream design AGENTS.md source-tree instruction entrypoint
upstream design documents/runtime/bootstrap-runtime.md bootstrap and tool-runtime user contract
downstream design CONTAINER_OPERATIONS.md container operation policy
@dependency-end
-->

この repository は AgentCanon の正本です。policy、workflow、skill、role、validation
contract、Python/Rust tool の source を所有します。project の domain code、project の
build/test、GitHub Issue/PR、GPU 実行は所有しません。AgentCanon は parent repository に
vendor するものではなく、必要な作業時に明示的な development clone を作成して扱います。

## 目的別の入口

順番に読む必要はありません。いま確認したいことから、担当する文書へ直接進みます。

| 目的 | 正本 |
| --- | --- |
| 導入・実行 | [Quick install](#quick-install) |
| 設計判断の原則 | [PHILOSOPHY.md](PHILOSOPHY.md) |
| Codex に適用される指示 | [AGENTS.md](AGENTS.md) |
| 担当が分かっている作業 | 担当文書、または指名されたスキル（例: [実験レビュー](agents/skills/experiment-review.md)） |
| 担当が分からない作業 | [Agent orchestration](agents/skills/agent-orchestration.md#decision-order) で候補を絞る |
| ワークフローの構成を調べる | [Workflow contract owners](agents/TASK_WORKFLOWS.md#workflow-contract-owners) |
| スキルの一覧・保守 | [Skill catalog](agents/skills/catalog.yaml)・[Skill source maintenance](agents/skills/README.md#updating-skills) |
| 引き継ぎ・役割・成果物の契約 | [Communication](agents/COMMUNICATION_PROTOCOL.md)、[Subagents](agents/canonical/CODEX_SUBAGENTS.md)、[Artifact placement](agents/canonical/ARTIFACT_PLACEMENT.md) |
| 設計・運用・ツールを調べる | [責務別の索引](documents/README.md) |

Codex は [AGENTS.md](AGENTS.md) と該当範囲の指示に従います。担当が既知なら
[担当へ直接進むルール](agents/skills/agent-orchestration.md#owner-first-read-trace) のとおり、
この README や一覧を回らず、選択した文書・登録済みスキルに進みます。

## Native CLI distribution

The Rust agent-canon executable is the primary route for first-class CLI
commands. Download the matching OS/architecture archive from
[GitHub Releases](https://github.com/iwashita-nozomu/agent-canon/releases),
verify its .sha256 sidecar, extract it, and add its bin/ directory to PATH:

```bash
tar -xzf agent-canon-<version>-<target>.tar.gz
export PATH="$PWD/agent-canon-<version>-<target>/bin:$PATH"
agent-canon --version
agent-canon --help
```

The archive contains the executable, LICENSE, per-file checksums, and
source/toolchain provenance. Running native Rust commands does not require an
AgentCanon checkout, Cargo, or Docker. codex-config is an example of a
standalone Rust operation; commands that call external tools keep their
command-specific requirements.

Linux GNU releases are built on Ubuntu 22.04 (glibc 2.35) for x86_64 and arm64.
The build host selects the glibc symbol baseline, including weak references
used by Rust's standard library. Building on that baseline keeps the published
CLI usable on Ubuntu 22.04 and newer glibc environments.

The archive supplies AgentCanon itself. Commands that invoke external CLIs need
those providers on PATH; the shared-runtime installation below supplies the
repository's configured providers through its `exec` and catalog routes.
Docs commands include their default Markdown/link settings. Existing project
settings take precedence, so a fresh project needs no AgentCanon config tree.

The shared-runtime sync timer also updates the managed native installation at
`~/.local/bin/agent-canon`, pointing into `~/.local/share/agent-canon/native/`.
It selects the latest stable release, verifies the archives through the existing
native package verifier, and atomically switches the link after the new CLI runs.
The [bootstrap lifecycle](documents/runtime/bootstrap-runtime.md#install-source-transition)
owns this automatic update.

The source checkout wrapper at tools/bin/agent-canon directly executes an
existing native binary from the crate's target/release or target/debug
directory, then uses the installed `agent-canon` on PATH. A normal native CLI
installation therefore also enables the source commands shown in this repository.
Set AGENT_CANON_NATIVE_BIN to select a particular executable; that explicit
selection takes precedence and is not replaced when it is unavailable.
The generic agent-canon tool run catalog route uses the native CLI and
continues to use its registered shared runtime.

Knowledge and feedback commands use the native executable to write and inspect
the private spool. The existing host/container sync publication lifecycle
remains owned by the shared runtime.

### Native CLI CI/CD

Pull requests and main updates run distribution contract tests, Rust formatting,
Clippy and Rust tests on all five supported host targets, followed by archive
verification and source-free command smoke. The `native-cli` check summarizes
that validation. Check output and built archives are retained for 14 days.

Windows uses MSVC's `/Brepro` linker option to derive link timestamps and debug
identifiers deterministically. CI repeats the release build in a fresh Cargo
target directory, packages it through the same producer, and requires the
executable, ZIP, tar.gz and checksum files to match byte for byte. This checks
reproducibility for the same source and build environment. Provenance records
the Rust/Cargo versions and compiler flags.

Every successful main update publishes a stable release, including documentation,
Skill, test and CI-only changes. The existing five-host validation completes
before publication. Pull requests build and test without publishing.

The crate's `package.version` is the release baseline. The patch number advances
by the first-parent commit distance from its matching baseline tag; before that
tag exists, the commit introducing the baseline is used. This assigns the same
version on retries and distinct versions to parallel main updates without
version-bump commits. A new major/minor baseline is set in
[Cargo.toml](tools/runtime/dispatch/agent-canon/Cargo.toml) and its lockfile.
CI compiles this release version into the CLI and uses it for archives,
provenance and `v<version>` tags. GitHub selects the latest semantic release.

Version tags and the explicit manual `publish_release=true`/`release_tag` route
remain available for commits on main's first-parent history; their tag must
match the version assigned to that source. This keeps branches from consuming
a main release's version.
Check the publication receipt and release assets after delivery.

If publication is interrupted, rerun the failed publication job in the same
workflow run to reuse its built archives. Matching uploaded assets are retained
and missing assets are added. A matching published release completes without
changes; conflicting assets or source references fail with their state preserved.
This keeps the source and artifact identity established by CI through publication.

## External Skills

外部スキルは[配布元ごとの導入・更新](agents/skills/README.md#external-skill-installation-and-updates)を参照してください。
本文をこのリポジトリに複製しません。

### Lean 4の公式スキル（任意）

ホストのCodexでLean 4の証明を書く場合、対象Codexの `CODEX_HOME`
（未設定時は `$HOME/.codex`）を選び、ソース版Bootstrapから導入します。
Leanの開発環境を準備するスキルも必要なら `--with-setup` を加えます。

```bash
bash bootstrap.sh --control-parent-root "$HOME" codex lean-skills
```

明示的に実行したときだけ、[Lean公式の配布元](https://github.com/leanprover/skills)
（[Apache-2.0](https://github.com/leanprover/skills/blob/main/LICENSE)）の最新 `main` を
`CODEX_HOME/.agent-canon-lean-skills/` に取得し、`lean-proof` と必要な
`lean-setup` をリンクします。再実行で更新します。別経路で導入した同名スキルや
ローカルで修正した取得内容は上書きしません。出力のリビジョンを確認し、新しい
Codexセッションで公式スキルを選択します（確認時の登録名は `$lean:lean-proof` と
`$lean:lean4-setup`）。

この操作はホストのCodex向けで、分離コンテナのCodex、標準の起動・同期、成果物の
バンドルには加えません。LeanとMathlibのバージョン・依存はプロジェクト側で管理します。

## Notionまとめプラグイン（任意）

調査・文献・会話をNotionに整理する[スキル](plugins/notion-summary/skills/notion-summary/SKILL.md)と、
公式Notion MCPの接続先を一緒に配布します。標準のAgentCanonプラグインや起動・同期には追加しません。

既存のNotion接続で作業できる環境は、上記スキル本文を参照し、MCPを二重に追加しません。
スキルと接続先をまとめて導入するときは、対象のCodexが使う `CODEX_HOME` で次を実行します。
AgentCanonの分離起動を使う場合は、その起動用に用意した `codex-home/` を選びます。

```bash
codex plugin marketplace add iwashita-nozomu/agent-canon
codex plugin add notion-summary@agent-canon-extras
```

`plugin add` がない版では、対応版へ更新するか、ChatGPTデスクトップのCodexで
Pluginsから `AgentCanon Extras` の `Notion Summary` を選びます。
環境ごとに使うNotionアカウント・ワークスペースを承認してください。
共有されるのは定義と指針であり、OAuth設定・トークン、ページや共有権限は同期しません。

導入後、新しいセッションでスキルを選び、指定した既存ページを読み取れることを確認します。
OAuthが必要な場合はクライアントの案内に従います。CLIで認証する場合のサーバー名は
`codex mcp list` で確認します。この読み取り確認は書き込み権限を制限する設定ではありません。
配布元の一覧を更新するには `codex plugin marketplace upgrade agent-canon-extras`、
導入済みプラグインを外すには `codex plugin remove notion-summary@agent-canon-extras` を使います。

[Codexのプラグイン配布](https://developers.openai.com/plugins/build/plugins) ·
[Notion公式の接続手順](https://developers.notion.com/guides/mcp/get-started-with-mcp#codex-chatgpt)

## Codex plugin distribution

The `codex-user` profile exports a source-free plugin with its local references
and LICENSE. Build it from an AgentCanon checkout with the native CLI and Git;
the export and Codex registration do not require Docker:

```bash
export AGENT_CANON_RUNTIME_ROOT="/path/outside-source/agent-canon-runtime"
BUNDLE="$AGENT_CANON_RUNTIME_ROOT/agent-canon-plugin"
agent-canon template-bundle export \
  --source-root . --source-ref HEAD --profile codex-user \
  --output "$BUNDLE"
codex plugin marketplace add "$BUNDLE"
codex plugin add agent-canon@agent-canon-user-bundle
```

The output must be missing or an empty regular directory. The package uses
`.agents/plugins/marketplace.json`; registered skill names have the
`agent-canon:` prefix. Export reads the selected commit. The plugin carries
its projected skills, roles, guidance, hooks, and linked documentation and
templates. Links to development resources point to the original commit.
Plugin installation manages
skills and hooks; optional agent/guidance projection remains separate. The
current hook integration still uses the shared runtime described below.

## Quick install

The commands below manage the shared tool runtime. The native Rust CLI and
Codex plugin use the separate distribution routes above. Set the paths to the
existing AgentCanon installation, authorized control root, and target project.

```bash
INSTALL_ROOT=/absolute/path/to/agent-canon
CONTROL_ROOT=/absolute/path/to/authorized-control-root
PROJECT_ROOT=/absolute/path/to/project
BOOTSTRAP="$INSTALL_ROOT/bootstrap.sh"
COMMON=(--repository-root "$INSTALL_ROOT" --control-parent-root "$CONTROL_ROOT")
```

The shared image includes RTK by default. For a personal installation, use
`CONTROL_ROOT="$HOME"` and put `$HOME/.local/bin` on the Codex PATH. Bootstrap
installs RTK there and registers its hook in the default Codex home.
Existing user decisions to disable the hook take precedence.

For a new runtime only, install it and register the target. Reuse both on
later sessions. Runtime state is under the control root's `.runtime/`.

```bash
"$BOOTSTRAP" "${COMMON[@]}" install
"$BOOTSTRAP" "${COMMON[@]}" target add --root "$PROJECT_ROOT" --mode read-only
```

For a normal Codex session, run only the launch command. It prepares and
exports the isolated Codex home itself.

```bash
"$BOOTSTRAP" "${COMMON[@]}" codex launch --project-root "$PROJECT_ROOT"
```

Choose other operations only for their purpose: `codex prepare` for preparation
without launching, `status` for diagnosis, `update` for an intentional update,
and `eval collect`/`eval sync` for selected evidence collection and delivery.
`stop`, `gc`, and `uninstall` are separate lifecycle actions. Use `gc --dry-run`
to inspect cleanup targets before an authorized cleanup; ordinary startup and
completion do not require cleanup.

The complete user journey, target modes, generation rollback, limits, failure
codes, cleanup, and archive handoff are in
[Standalone Bootstrap And Shared Tool Runtime](documents/runtime/bootstrap-runtime.md).

The shared-runtime route has one image and at most one resident AgentCanon tool
container per authorized control root. The image contains Python, Rust, and
language-server tools only. The project owns its own Docker/test runner; AgentCanon never mounts
project test directories into the tool runtime and does not create a project-
specific image, container, virtualenv, Cargo toolchain, or volume.

Bootstrap treats the Docker CLI/daemon as an available host capability and
reports Docker's exit code and stderr when a command fails. Container process
identity, UID/GID mapping, and root/rootless policy belong to the host and
caller environment; AgentCanon does not create a user, pass `--user`, or
validate those settings. Host state, credentials, Git metadata, and global
Codex configuration are not mounted into the container.

## Source and artifact boundary

The AgentCanon source tree is read-only for analysis. A write-capable operation
must name an exact target root, allowed paths, purpose, and receipt. Runtime
logs, evals, dashboards, summaries, reports, temporary files, caches, Cargo
targets, and SQLite state are external runtime artifacts and must not appear as
implicit writes beneath the source checkout. This includes `__pycache__` and
tool-generated report directories.

`codex prepare` installs verified skills, agents, hooks, and configuration as
manifest-managed links under the selected runtime root's isolated `codex-home`.
It remains separate from the global Codex links below; `codex launch` sets
`CODEX_HOME` only in the child process. Conflicting pre-existing paths fail
closed, and uninstall removes only links owned by this installation.

When the explicit control root is `$HOME`, `install` and `update` also converge
these user-facing links:

```text
~/.agents/skills               -> ~/agent-canon/.codex/personal/skills
~/.codex/agents/<role>.toml   -> ~/agent-canon/.codex/agents/<role>.toml
```

The catalog-owned `~/agent-canon/.codex/personal/skills/` adapters are tracked
in Git. A Git update refreshes them through the existing directory link.
`codex prepare` uses the same adapters through its isolated
`codex-home/skills/agent-canon` link. Maintainers commit changes to discovery
metadata and its generated adapters together using the native
[skill shim materializer](documents/tools/agent-canon.md#commands).

AgentCanon installs the common section of `ROOT_AGENTS.md` in `~/.codex/AGENTS.md`.
Updates replace the managed block and preserve personal instructions.
Repositories can add local guidance when needed.

AgentCanon keeps the user’s settings in `~/.codex/config.toml`. Install and
update migrate the former AgentCanon symlink to a regular file and supply
[`developer_instructions`](https://developers.openai.com/codex/config-reference/)
when the user has not set them. Codex uses `ROOT_AGENTS.md` as the default
[project fallback](https://developers.openai.com/codex/guides/agents-md/) after
`AGENTS.override.md` and `AGENTS.md`. A personal fallback list takes priority.
[Custom agents](https://developers.openai.com/codex/subagents/) get role-specific
skill guidance from `~/.codex/agents/*.toml` when selected.
When the local bundle at `~/.runtime/agent-canon-plugin` is also enabled,
Codex refreshes it as a hooks-only plugin. The source link supplies the skills.

## Evaluation and archive

`eval collect` writes a versioned collection and receipt to the external runtime
spool. `eval sync` publishes through the typed host Git adapter to the separate
[`iwashita-nozomu/agent-canon-log`](https://github.com/iwashita-nozomu/agent-canon-log)
repository. The log repository owns branch and retention policy; AgentCanon owns
the local spool and publication receipt. Archive or network failure preserves
the spool for retry and never dirties this source tree. Publication is complete
only after remote ref/tree/blob readback. See
[Runtime Log Archive](documents/runtime/runtime-log-archive.md).

## Compatibility and tool routing

Rust first-class commands keep their command names in the selected runtime.
The Markdown checker runs with Quarto, markdownlint-cli2, and lychee in the
[shared tool runtime](documents/design/formatting.md#markdown-execution).
Other native commands include:

```bash
agent-canon structured-analysis ...
```

Python tools are not exposed as a new collection of flat global executables.
Only catalog entries with schema-v2 parity evidence can use the bootstrap-owned route:

```bash
/absolute/path/to/agent-canon/bootstrap.sh \
  --repository-root /absolute/path/to/agent-canon \
  --control-parent-root <authorized-control-root> \
  tool run --root <project-root> <catalog-id> -- <args...>
```

Parity covers argv, cwd, stdin/stdout/stderr, exit and signal behavior, and
written paths. Unverified internal tools are not exposed through the public
bootstrap command family. The dispatcher rejects shell command strings and does
not infer public status for every internal Python file. See [tools/README.md](tools/README.md)
and [the tool catalog](tools/catalog.yaml).

## Repository layout

| Directory | Responsibility |
| --- | --- |
| [agents/](agents/) | Skills, workflows, roles, communication, and task contracts |
| [documents/](documents/README.md) | Design, runtime, tool, and responsibility contracts |
| [tools/](tools/README.md) | Host adapters, checkers, Python tools, and CLI wrappers |
| [templates/](templates/README.md) | Source templates and their materialization boundaries |
| [eval/](eval/README.md) | Evaluation definitions, implementations, and static fixtures |
| `tools/runtime/dispatch/agent-canon/` | Compiled AgentCanon tools |
| `tests/` | AgentCanon mechanism tests |
| `bootstrap/` | Shared image and lifecycle manifest used by `bootstrap.sh` |

The default runtime root is intentionally limited to the bootstrap-owned
ignored directory below the install checkout:

```text
<control-parent-root>/.runtime/
  current-generation  rollback-generation  lifecycle.lock  mounts.toml
  codex-home/  tasks/  spool/  archive/  container-runtime/
  cache/       # bounded bootstrap cache; other artifacts remain external
```

For an AgentCanon edit from Template or another parent repository, use that
parent's ignored repository-topic checkout at
`<anchor>/workspace/<topic>/agent-canon`, selecting the lifecycle mode from the
repository relationship. Do not add a submodule, vendor checkout, source symlink, or `notes/` /
`tests/` projection to the parent. The parent owns project tests and the user
workflow; AgentCanon owns only the shared runtime source.

## Operations and validation

Read [Container Operations](CONTAINER_OPERATIONS.md) before changing the image,
container limits, or host adapter. Read
[Runtime Profiles And Check Matrix](documents/runtime/runtime-profiles-and-check-matrix.md)
to select checks by changed responsibility. Read
[AgentCanon Update](agents/skills/agent-canon-update.md) for source branch,
review, publication, and main readback.

Issue ownership is explicit: [#841](https://github.com/iwashita-nozomu/agent-canon/issues/841)
owns local bootstrap, shared runtime, source side-effect, and eval lifecycle;
[#821](https://github.com/iwashita-nozomu/agent-canon/issues/821) owns prebuilt
artifact build/distribution only. Do not use #821 as the lifecycle issue.

The minimum focused checks for documentation changes are:

```bash
tools/bin/agent-canon docs check-bootstrap --root .
bash tools/validation/semantic/dependencies/check_dependency_header_format.sh --root . --changed
git diff --check
```

Use the canonical AgentCanon checks selected by the runtime profile for code,
container, bootstrap, or archive changes.

## License

AgentCanon is licensed under Apache License 2.0. See [LICENSE](LICENSE) and
[the licensing policy](documents/agent-canon/agent-canon-licensing-policy.md).
`install` and `update` own the AgentCanon skills directory link beneath the
explicit `<control-parent-root>/.agents` path, plus per-file agent and config
links beneath `.codex`. The skills directory is replaced as one AgentCanon
view; individual skills are not enumerated or expected-target checked. The
global Codex config is one managed link to the ignored personal source;
project-scoped hooks and settings remain project-owned.
