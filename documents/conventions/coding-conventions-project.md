<!--
@dependency-start
contract policy
responsibility Documents プロジェクト全体の運用規約 for this repository.
upstream design ../contracts/github-first-module-and-devcontainer-policy.md GitHub-first module and devcontainer boundary policy
upstream design ../../CONTAINER_OPERATIONS.md canonical container and devcontainer ownership boundary
@dependency-end
-->

# プロジェクト全体の運用規約

この文書は、テンプレート repo 全体に共通する高レベル方針をまとめます。

## この文書の読み方

設計判断の一般原則は [工学原則](software-engineering-principles.md) を参照し、ここではプロジェクト固有の配置と運用を扱います。

## 1. 対象

言語を問わず、実装・実験・文書・補助スクリプトに適用します。

## 2. ディレクトリの考え方

- 正本は `documents/`、知見・履歴は `documents/notes/`、共通エージェント運用は `agents/`。
- 共有ツールは `tools/`、repo 固有の初期化は `scripts/`、プロジェクトのコンテナは `docker/`。Python 実装は `python/` を所有元とします。
- AgentCanon のホスト導入は `bootstrap.sh` が担当し、親の実行環境・CIは親が所有します。
- 実験は `experiments/` の固定構造を使用し、実装言語によらず既存プロジェクトの入口から実行します。
- C++ は [ビルド配置](../design/cpp-build-layout.md) に従い、既存 root CMake と選択対象の個別 CMake を区別します。全 project に同じ source/test path や target を強制しません。

## 3. 文書運用

- 契約が変わるときは対応正本を更新します。判断の根拠と実装由来の公開入口、入力・前提・結果・検証を関連する文書に記します。
- 読者経路は [文書規約](common/05_docs.md)、担当は [Workflow contract owners](../../agents/TASK_WORKFLOWS.md#workflow-contract-owners) に従います。
- 変更 Markdown は [標準のformatter・検証](../design/formatting.md#markdown-execution) を使います。AIを用いた報告と Issue/PR は [AI Assistance](../../agents/skills/academic-writing.md#ai-assistance) に従います。

## 4. 開発環境

親の Make/Compose・Dockerfile・依存宣言・テストを正本とし、AgentCanon の [ホスト導入](../runtime/bootstrap-runtime.md) とは分離します。Agent/Codex tools は利用者環境の標準 package manager で導入し、既存の設定・認証を使います。変更した契約に必要な検証だけを所有者の入口で行います。

## 4.5 環境依存ツール導入提案のルール

必要な用途・既存代替・依存・実行入口・検証を確認し、採用先の宣言へ反映します。既存環境を優先し、post-create や checkout に独自 dependency installer を足しません。

## 4.6 Docker 更新時の扱い

- Dockerfile と Compose を project 正本とし、optional dependency pack は存在する場合にだけ用います。host driver、GPU、mount、安全な非 root 実行、secret の境界は [コンテナ運用](../../CONTAINER_OPERATIONS.md) に従います。
- Docker-in-Docker 等は必要時だけ明示し、既定のホスト Docker socket/CLI 依存を増やしません。
- host 前提は [server host contract](../contracts/server-host-contract.md) と実際の設定に従い、影響する案内を同じ変更で更新します。
- C++ は選択した profile の owner が header/source、target と out-of-source build/install の配置を決めます。任意の local JAX artifact は用途を区別した `.state/<project>/` に置きます。

### C++ command owner

project の既存 configure/build/test/install を直接呼び、別の既定 command・互換入口を設けません。

## 4.7 Legacy Forwarder Migration Rule

旧経路を廃止するときは実際の利用側を正本の入口へ移し、旧実装・登録・文書を除きます。判断が残る場合だけ根拠と阻害要因を記録します。

## 運用境界

個別 mirror は [Template](../contracts/template-github-remote.md) と [AgentCanon](../agent-canon/agent-canon-github-remote.md) の正本を参照します。認証・host tool・CIは既存の所有者の設定に従い、選択した CMake profile の外側を不要に configure しません。

## 5. テストとレビュー

実装の変更契約に対応する [検証](../../agents/canonical/CODEX_COMPLETION.md#6-validation) と project 必須CIを選びます。CTest 登録は選択profileに従い、production tree に test fallback を作りません。文書の根拠・リンク・入口を確認し、不要な全体検査は課しません。

## 6. 実験運用

`experiments/` に run/result/report を集約します。C++ build と run は分離し、各runはfresh実行とし、計画と採用条件を満たした実行を正式結果とします。複数runの知見は `documents/notes/experiments/` または `documents/notes/themes/` にまとめます。生結果は [保存規約](../experiments/result-log-retention-and-visualization.md) に従って Git に載せず、報告も既存の成果物配置規約に従います。

## 7. branch 方針

[branch scope](../operations/BRANCH_SCOPE.md) に従い、既定の統合先は main。分離はレビュー・切り分け・保護に必要な場合に限り、不要になった branch と checkout は保存確認後に整理します。

## 8. 規約文の書き方

必須・許可・任意・受入条件・例外を区別し、必要な条件と根拠を正本に一度だけ書きます。

## 9. Checker Contract Surface

標準・既存検査の実際の結果を使い、重要な不適合のみ対象・根拠・必要な対応を記録します。固定 marker や専用 closeout gate を追加しません。
