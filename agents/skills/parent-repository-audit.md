# parent-repository-audit
<!--
@dependency-start
contract skill
responsibility Audits parent repositories against their own responsibility and evidence contracts.
upstream design ../../responsibility-scope.toml owns the tracked-path owner/class relation
upstream design ../skills/catalog.yaml owns capability discovery
upstream design ../skills/skill-dependencies.yaml owns prerequisite relations
downstream implementation ../../.codex/personal/skills/parent-repository-audit/SKILL.md exposes this source skill
@dependency-end
-->

## Capability And Routing

親リポジトリの指示と[実際の利用経路](repository-reading.md)から、提供する機能と期待される結果を捉えます。
全体監査では追跡ファイルを入口・実装・設定・成果物に対応付け、登録から漏れた経路も調べます。
部分監査では指定範囲とその影響を追います。別の checkout、サブモジュール、個人設定は許可された範囲で扱います。

## Audit And Repair Loop

複数の場所で同じ問題が起きるときは、[共通の原因](dependency-analysis.md#method)と
[担当](README.md#task-skill-sets)を特定します。親固有の変更は親に、共有の変更は
[AgentCanon](agent-canon-update.md)にまとめます。権限内で[修正](refactor-loop.md)し、
影響した入口を組み合わせて、監査の問いに答える結果が得られたかを確かめます。
報告には根拠、影響と確認範囲を示し、利用者の作業と非公開の情報を保護します。
