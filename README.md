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

AgentCanon は共通のルール・スキル・ロール・ツールの正本です。各プロジェクトの実装・実験・運用は各レポが所有します。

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

OS・アーキテクチャに合う配布物を [GitHub Releases](https://github.com/iwashita-nozomu/agent-canon/releases) から取得し、`.sha256` を照合して展開します。

```bash
tar -xzf agent-canon-<version>-<target>.tar.gz
export PATH="$PWD/agent-canon-<version>-<target>/bin:$PATH"
agent-canon --version
agent-canon --help
```

配布物には実行ファイル、ライセンス、チェックサム、ビルド来歴が含まれます。CLI単体はソース・Cargo・Docker不要です。
Linux GNU版（x86_64・arm64）は glibc 2.35（Ubuntu 22.04）を基準とします。
外部CLIを呼ぶコマンドは別途そのCLIを用意します。文書検査はプロジェクト側の設定を優先します。

ソース上の `tools/bin/agent-canon` は `AGENT_CANON_NATIVE_BIN` の明示指定を優先し、未指定時はローカルのビルド、次に `PATH` の順で探します。
管理下のインストールと自動更新は [Bootstrapの更新手順](documents/runtime/bootstrap-runtime.md#install-source-transition) を参照してください。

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

ホスト側の `CODEX_HOME`（既定は `$HOME/.codex`）を選びます。開発環境も準備する場合は `--with-setup` を追加します。

```bash
bash bootstrap.sh --control-parent-root "$HOME" codex lean-skills
```

実行時に [Lean公式リポジトリ](https://github.com/leanprover/skills)（[Apache-2.0](https://github.com/leanprover/skills/blob/main/LICENSE)）の最新 `main` を取得します。別経路で入れた同名スキルやローカル変更は上書きしません。
出力のリビジョンを確認し、新規セッションで `$lean:lean-proof` または `$lean:lean4-setup` を選びます。

標準起動・同期やコンテナ、配布バンドルには含めません。Lean・Mathlibの依存はプロジェクトで管理します。

## Notionまとめプラグイン（任意）

この配布は [Notionまとめスキル](plugins/notion-summary/skills/notion-summary/SKILL.md) と公式MCPの任意追加です。すでにNotionに接続できる場合はスキルだけ参照し、MCPは追加しません。
導入先の `CODEX_HOME`（分離起動ならその `codex-home/`）で実行します。

```bash
codex plugin marketplace add iwashita-nozomu/agent-canon
codex plugin add notion-summary@agent-canon-extras
```

CLIが未対応なら更新するか、デスクトップのPluginsで `AgentCanon Extras` の `Notion Summary` を選びます。
Notionのアカウント・ワークスペースは環境ごとに承認します。OAuth・データ・共有権限は同期しません。
新規セッションで指定ページを読めることを確認します。読み取り成功は書き込み権限を制限しません。認証先は `codex mcp list` で確認できます。
更新は `codex plugin marketplace upgrade agent-canon-extras`、削除は `codex plugin remove notion-summary@agent-canon-extras` です。

[Codexのプラグイン配布](https://developers.openai.com/plugins/build/plugins) ·
[Notion公式の接続手順](https://developers.notion.com/guides/mcp/get-started-with-mcp#codex-chatgpt)

## Codex plugin distribution

ソース不要の `codex-user` プラグインを、ソースチェックアウト・CLI・Gitで作成します。出力先は未作成または空の通常ディレクトリを指定します。Dockerは不要です。

```bash
export AGENT_CANON_RUNTIME_ROOT="/path/outside-source/agent-canon-runtime"
BUNDLE="$AGENT_CANON_RUNTIME_ROOT/agent-canon-plugin"
agent-canon template-bundle export \
  --source-root . --source-ref HEAD --profile codex-user \
  --output "$BUNDLE"
codex plugin marketplace add "$BUNDLE"
codex plugin add agent-canon@agent-canon-user-bundle
```

指定したコミットから配布物を作ります。スキルの名前空間は `agent-canon:`。プラグインの導入はスキルとhookを管理し、ロール・指示の反映は別です。hookは共有ランタイムを使います。

## Quick install

共有ツールランタイムの導入先、許可された管理ルート、対象プロジェクトを設定します。

```bash
INSTALL_ROOT=/absolute/path/to/agent-canon
CONTROL_ROOT=/absolute/path/to/authorized-control-root
PROJECT_ROOT=/absolute/path/to/project
BOOTSTRAP="$INSTALL_ROOT/bootstrap.sh"
COMMON=(--repository-root "$INSTALL_ROOT" --control-parent-root "$CONTROL_ROOT")
```

個人環境では `CONTROL_ROOT="$HOME"`、CodexのPATHに `$HOME/.local/bin` を指定します。RTKのhookは既存の無効化設定を尊重します。
初回のみインストールと対象登録を行います。

```bash
"$BOOTSTRAP" "${COMMON[@]}" install
"$BOOTSTRAP" "${COMMON[@]}" target add --root "$PROJECT_ROOT" --mode read-only
```

通常は次のコマンドだけで分離Codexを起動できます。

```bash
"$BOOTSTRAP" "${COMMON[@]}" codex launch --project-root "$PROJECT_ROOT"
```

診断・更新・巻き戻し・終了後の処理は [共有ランタイムの手順](documents/runtime/bootstrap-runtime.md) を参照してください。通常の開始・終了では掃除しません。
共有コンテナは管理ルートごとに最大1個です。プロジェクトのDocker・依存環境・テストとは分離します。
ホスト認証情報・Gitメタデータ・グローバルCodex設定はマウントしません。Docker導入と実行ユーザーの管理はホスト側の責務です。

## Source and artifact boundary

解析は読み取り専用です。書き込みには対象ルート・パス・目的・記録を明示し、ログやキャッシュなどのランタイム出力はソース外に置きます。

`codex prepare` は分離された `codex-home` に管理リンクを作り、`codex launch` は子プロセスだけに `CODEX_HOME` を設定します。
既存の競合パスは上書きせず、削除は管理リンクに限ります。共有・個人環境のリンクは [Bootstrapの手順](documents/runtime/bootstrap-runtime.md) を参照してください。
スキルの生成入口はカタログとセットで更新します。[skill shim materializer](documents/tools/agent-canon.md#commands)

共通指示は `~/.codex/config.toml` の [`developer_instructions`](https://developers.openai.com/codex/config-reference/) から渡します。個人設定を優先し、既存 `~/.codex/AGENTS.md` は変更しません。
`ROOT_AGENTS.md` は `AGENTS.override.md` と `AGENTS.md` のない場合の [project fallback](https://developers.openai.com/codex/guides/agents-md/) です。個人のfallback設定が優先されます。
[Custom agents](https://developers.openai.com/codex/subagents/) は `~/.codex/agents/*.toml` から該当ロールを読みます。個人バンドルを併用する場合、プラグインはhookのみ、スキルはソースリンクが供給します。

## Evaluation and archive

`eval collect` は外部spoolに記録します。`eval sync` は [agent-canon-log](https://github.com/iwashita-nozomu/agent-canon-log) に公開し、remoteのref・tree・blobを照合します。失敗時はspoolを残します。
保存と保守は [Runtime Log Archive](documents/runtime/runtime-log-archive.md) を参照してください。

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

ランタイムの状態・キャッシュ・ログは管理ルートの `.runtime/` に置きます。
親レポからAgentCanonを直す場合は、そのレポの無視対象 `<anchor>/workspace/<topic>/agent-canon` に作業用チェックアウトを置きます。submodule・vendorコピー・ソースのsymlink・`notes/` や `tests/` の投影は作りません。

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

Apache-2.0。 [LICENSE](LICENSE) と [ライセンスポリシー](documents/agent-canon/agent-canon-licensing-policy.md) を参照してください。
