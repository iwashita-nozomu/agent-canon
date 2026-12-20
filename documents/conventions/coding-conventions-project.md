<!--
@dependency-start
contract policy
responsibility Documents プロジェクト全体の運用規約 for this repository.
upstream design ../contracts/github-first-module-and-devcontainer-policy.md GitHub-first module and devcontainer boundary policy
upstream design ../../CONTAINER_OPERATIONS.md canonical container and devcontainer ownership boundary
downstream implementation ../../tools/runtime/dispatch/agent-canon/src/convention_compliance.rs validates legacy forwarder warning policy
downstream implementation ../../tools/validation/semantic/convention/convention_compliance_contracts.toml declares convention marker contracts
@dependency-end
-->

# プロジェクト全体の運用規約

この文書は、テンプレート repo 全体に共通する高レベル方針をまとめます。

## この文書の読み方

一般の設計判断は[ソフトウェア工学原則](software-engineering-principles.md)、ここではリポジトリ固有の運用を扱う。

## 1. 対象

実装、実験、文書、補助スクリプトを含むリポジトリ全体に適用します。

## 2. ディレクトリの考え方

- 正本は `documents/`、補助・履歴は `documents/notes/`、エージェント運用は `agents/` に置きます。
- 共有自動化とそのBashは `tools/`。テンプレート固有の初期化・slug置換・bare remote初期化は `scripts/` に限ります。
- 親の実行コンテナ・依存パックは `docker/`、AgentCanonの共有Python/Rust/LSPランタイムは `bootstrap.sh` / `bootstrap/` が所有します。親の `.devcontainer/` は後者を導入しません。
- Python実装は `python/`、実験レジストリ・実行・結果・報告は `experiments/`。共通コマンドは言語に依存させません。
- C++は [ビルド配置](../design/cpp-build-layout.md) に従い、既存root CMakeを使う `root-aggregate` と選択対象だけを構成する `consumer-local` を区別します。固定の `cpp/` やテストパスを強制しません。

## 3. 文書運用

- ルール・設計の変更と同じ差分で正本を更新し、途中報告は `documents/notes/` に分離します。
- 主張の根拠は実装・設定・検証出力・証明義務・外部資料・実行計画のどれかを示します。実装由来の `program contract` には公開入口・入力・実行プロファイル・戻り値・観測可能な効果・前提・検証コマンドを記します。
- 読者案内は [文書規約](common/05_docs.md)、役割と手順は [Workflow Contract Owners](../../agents/TASK_WORKFLOWS.md#workflow-contract-owners) に従います。
- ディレクトリを問わず、変更した正本Markdownにformatterを適用し、`tools/bin/agent-canon docs check` を実行します。

## 4. 開発環境

- [共有ランタイム](../runtime/bootstrap-runtime.md) と、親レポのコンテナ・テストを分離します。親Python依存は `pyproject.toml` のextrasと親イメージ、Agent/Codexツールは `bootstrap/` manifestと共有イメージで管理・照合します。post-createやチェックアウトで依存を導入しません。
- 環境変更は対応するcontainer checker・image/runtime検証を実行し、必要な案内も更新します。共有post-createはマウントされたworkspaceを確認してsafe-directoryを管理します。個別登録をimage buildやhostで行いません。
- コンテナ内でDockerを使う手順は任意の `docker-host` profileにsocket bindまたは別daemonを明記します。既定のライフサイクルにhost Docker CLI/socketを追加しません。
- Codex CLI、agent用npm/Node、`gh`、認証、host mount、例外・検証は [コンテナ運用](../../CONTAINER_OPERATIONS.md) に従います。

## 4.5 環境依存ツール導入提案のルール

- repo-wide の環境依存ツールを新たに導入する提案には、理由、影響する host/container/CI、検証、rollback を既存の設計・Issue・PR に記録します。独立した提案書は依頼や既存の承認手順で必要な場合だけ [提案書テンプレート](../../templates/agents/environment_change_proposal.md) を使います。
- CI や製品実行が必要とする依存は、選択された依存正本と image build に反映します。post-create で package を変更しません。
- 一時的な調査だけに使う場合は、既存の container と依存を優先します。

## 4.6 Docker 更新時の扱い

- Dockerfileの変更で影響する案内だけを同時更新し、新規ツールの用途・入口・廃止条件を記します。
- プロジェクトの正本は `docker/Dockerfile`、存在する `docker/packs/*.toml` とPython実行ルールは親の上書きです。AgentCanonツールは [共有ランタイム](../runtime/bootstrap-runtime.md) 側で更新し、親devcontainerはimage-verify/readbackに限ります。[nested-Codex profile](../runtime/runtime-profiles-and-check-matrix.md) と対応checkerを使います。
- メインサーバーのパス・マウント・builderは [server-host contract](../contracts/server-host-contract.md) と `templates/documents/server_runtime_layout.template.toml` に従い、実行経路を記録します。
- テンプレートに既定のC++実装はありません。選択したprofileの所有者が公開ヘッダー・ソース・成果物を管理します。`root-aggregate` は既存root `CMakeLists.txt` と `include/` / `src/` を使用できます。`cpp-core` は全体の既定にしません。
- C++はout-of-source build、binary/install先は親所有です。任意のlocal `jax.export` は用途名を含む `.state/<project>/...` に分離します。

### C++ command owner

選択した CMake profile の所有者がproject identity、configure、build/test/install、binary directory、install prefixを決めます。親は既存コマンドを直接呼び、互換入口や別の既定パスを設けません。

## 4.7 Legacy Forwarder Migration Rule

- legacy forwarder / migration wrapper は `LEGACY_FORWARDER_WARNING_REQUIRED` marker を持ちます。
- legacy forwarder / migration wrapper は実処理へ進む前に stderr へ caller chain、canonical command、`fix-now` severity、移行後に元 task へ戻る prompt message を出します。
- agent は `*_FORWARDER=deprecated`、`*_FORWARDER_SEVERITY=fix-now`、または caller chain 付きの移行警告を見たら、先に呼び出し元を canonical command へ移行します。
- 移行に追加判断が要る場合は、警告の caller chain と移行先 command を run bundle、issue、または PR body に blocker として残します。

## 運用境界

- 個別mirror pathは [Template](../contracts/template-github-remote.md) と [AgentCanon](../agent-canon/agent-canon-github-remote.md) の正本へ、host-globalとCIのツールは [コンテナ運用](../../CONTAINER_OPERATIONS.md) と共有ルートへ反映します。
- nested CMakeは選択profileの責務に従い、`consumer-local` では他のconsumerをconfigureしません。`fix-now` の未決事項は [Legacy Forwarder Migration Rule](#47-legacy-forwarder-migration-rule) の記録を残してから再開します。

## 5. テストとレビュー

- 実装と対応テストを同じ変更に含め、[検証経路](../../agents/canonical/CODEX_COMPLETION.md#6-validation) と必須CIを使います。CTest登録は選択profileに従い、production treeにtest fallbackを作りません。
- 文書のリンク・入口と、legacy forwarder の警告（`agent-canon check-convention-compliance`）を検証します。

## 6. 実験運用

- Python実験は `experiments/`、C++実験は選択profileでbuildとrunを分けます。run/config/result/report/retentionは既存の所有者に残します。
- 実行は毎回fresh。計画と採用条件を満たす実行のみ正式結果にし、複数runの知見は `documents/notes/experiments/` または `documents/notes/themes/`、報告は成果物配置規約に従います。

## 7. branch 方針

統合先は `main`。短期レビュー・切り分け・保護対象の調整に必要な場合だけbranchを分け、統合後は削除します。運用知識は `documents/` か `documents/notes/` に残します。

## 8. 規約文の書き方

- 規約の分類は `必須`、`許可`、`任意`、`受け入れ条件`、`完了条件`、`例外` で明示します。
- 必須事項は `必須`、`必要です`、`実行します` などの肯定形で書きます。
- 運用ルールは具体的な実行条件、検証条件、記録先で表します。

## 9. Checker Contract Surface

- checker が文書、skill、workflow の marker contract を検査する場合、marker
  一覧は `tools/validation/semantic/convention/convention_compliance_contracts.toml` に置きます。
- Python checker 本体は contract manifest の読み込み、path 解決、finding
  出力を担当します。
- tool、hook、checker の warning は、free-form note ではなく
  `tool_warning_ledger`、`warning_id`、`source_tool`、`severity`、
  `repair_command`、`tool_warning_exit_status` を持つ closeout obligation として
  記録します。
