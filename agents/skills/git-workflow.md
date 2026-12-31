# git-workflow

<!--
@dependency-start
contract workflow
responsibility Uses standard Git to create, reuse, integrate, and remove task checkouts.
upstream design ../../documents/rule/repository-topic-clone.md standard Git procedure
upstream design ../../documents/operations/BRANCH_SCOPE.md branch scope and preservation
downstream implementation ./catalog.yaml public skill discovery
@dependency-end
-->

## 手順

[ブランチの規則](../../documents/operations/BRANCH_SCOPE.md)に従い、同じ作業の [Git checkout](../../documents/rule/repository-topic-clone.md) を利用します。
共有する作業場所では書き込みを順番に行います。

## 統合

[依存の提供側](dependency-module-change.md)から統合し、[競合を解消](../../documents/rule/repository-topic-clone.md#base-取込みと競合解消)した内容を
[対象の PR](pr-processing.md) で確認します。

## 片付け

必要な変更や成果を保存したら、利用を終えた[作業場所を整理](../../documents/rule/repository-topic-clone.md#クリーンアップ)します。
