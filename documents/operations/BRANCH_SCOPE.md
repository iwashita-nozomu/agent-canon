<!--
@dependency-start
contract workflow
responsibility Documents Branch Scope と Git ワークフロー for this repository.
upstream design README.md durable document index
upstream design ../../agents/canonical/CODEX_COMPLETION.md selected completion route
upstream design ../rule/repository-topic-clone.md checkout lifecycle and writer scope
downstream design ../../agents/canonical/CODEX_WORKFLOW.md consumes commit correctness closeout contract
downstream design ../../agents/skills/agent-canon-update.md consumes branch, commit, and PR scope split contract
downstream design ../../agents/skills/codex-task-workflow.md exposes commit correctness workflow guidance
downstream design ../../.codex/personal/skills/codex-task-workflow/SKILL.md exposes commit correctness runtime guidance
downstream design ../../agents/skills/pr-processing.md exposes PR merge scope review
downstream design ../../.codex/personal/skills/pr-processing/SKILL.md exposes PR merge scope review
downstream design ../rule/dependency-module-changes.md consumes workspace dependency checkout readback
@dependency-end
-->

# Branch Scope と Git ワークフロー


この文書は、branch 名、branch の責務、commit / push、merge / rebase の判断をまとめた正本です。
checkout の作成・再利用は [repository-topic clone ルール](../rule/repository-topic-clone.md)、
legacy scope / action log の carry-over は [worktree-lifecycle.md](worktree-lifecycle.md) を参照します。

## この文書の読み方

branch・commit・PR の範囲や保全を判断するときに使います。checkout は [標準 Git](../rule/repository-topic-clone.md)、完了は [所定の完了経路](../../agents/canonical/CODEX_COMPLETION.md#completion-readiness) に従います。

## 1. 基本方針

独立した設計目的ごとに branch/PR を分けます。範囲が広がるときは追加編集前に branch 分割か会話・Issue の scope 更新を選びます。必要なら実装と長時間実験の生成物も分離します。`main` は統合先であり、実験の途中生成物や使い捨て診断コードは置きません。再利用 model/helper、共有の実行・回帰検証、完了 summary と archive 参照は残せます。通常の製品コードにはこの実験制限を課しません。

### Experiment topic branch scope

既存 README/plan/task record で基点 ref と exact commit、研究目的、差分を宣言します。最初の基点と main 更新後の比較基準を区別し、引継ぎ・再開時に diff と結果を照合します。新規台帳は不要。合意内は進め、未決の重大な方向変更だけ確認します。

実験コード・設定はその目的に限り、他の完了実験を混ぜません。既存の原稿 owner/path に研究課題、関連研究、方法、根拠と結果、限界、再現手順を持つ単独で読める arXiv 水準の原稿を整え、選択済み report と併せて完成させます。未観測・未検証を区別し、run ごとの論文新設や投稿は要求しません。[論文](../../agents/skills/paper-writing.md)・[report](../../agents/skills/report-writing.md) の既存手順に従います。

`main` には短い完了済み `summary.md` と論文・結果・archive への安定した参照を置き、閉じる branch の実行コミットのコード・設定を取得できるようにします。実験コードを削除する場合は同じ変更で [対応する結果も削除](../experiments/result-log-retention-and-visualization.md#withdraw-experiment-code-and-results) します。診断完了は active experiment と別 scope。[結果保持](../experiments/result-log-retention-and-visualization.md#experiment-archive-and-summary-retention) に従います。

### Git 状態の保全と整合性

整合性は clean と同義ではありません。既存差分と pin 用 detached HEAD は正常な場合があり、conflict marker がなくても操作は途中の場合があります。知らない差分を健全と仮定しません。

1. 開始/再開、Git 状態変更後、公開/引継ぎで、対象 checkout の branch/HEAD、staged/unstaged/untracked、未解決 index、merge/rebase/cherry-pick/revert/am 等を確認。通常の status/diff/ls-files と `git rev-parse --git-path <name>`（linked worktree 対応）、既存 Issue/PR の根拠で判定し、判定後は無関係な監査や command ごとの再走査をしません。
1. task-owned、他者、由来不明を区別し、混在 hunk、index、未公開 commit/ref を保存します。clean に見せるための reset/restore/clean/stash、`git add -A`、一括 commit、force push、管理 file/lock の手動削除はしません。
1. 自分が生じさせた不整合、または由来・復旧先・権限が分かる担当範囲を既存 owner で修復・読戻しします。未知の変更の採否、他者操作の continue/abort、履歴巻戻しは推測しません。他 writer と競合する状態は協調 owner へ、独立作業は安全な checkout へ分離し、元の未解決状態を隠しません。
1. 提出前に保持対象、残差分、branch、自分の途中操作の終了、index/commit tree と検証対象、公開した remote/PR head を照合。main を履歴だけ合わせません。また意図的な local-only を区別し、全 ref の同期や無関係な commit は要求しません。

残差がある場合は保持理由・修復結果・未解決事項を伝えます。未解決なら対象 repository/path/branch/HEAD、観測、実在する保全先、停止した操作、不足条件、次の owner/action（不明なら確認先）を示します。GitHub 読戻しだけで未観測の手元状態は保証できません。無関係な作業まで停止・終了条件化しません。

## 2. branch 名

`work/<topic>-YYYYMMDD` を基本とし、AgentCanon では [更新スキル](../../agents/skills/agent-canon-update.md) の Issue 番号付き branch を使います。結果 branch は `results/<topic>`。目的が読める英語句にします。metadata と payload を区別する操作は [annex owner](annex.md) に従います。

## 3. Scope の固定

branch の目的・範囲は会話/Issue、作業場所は [標準 checkout](../rule/repository-topic-clone.md) に従います。`WORKTREE_SCOPE.md` と旧 `scope_file` は権限源にせず、[legacy cleanup](worktree-lifecycle.md#legacy-scope-の確認) で扱います。継続実験は `experiments/registry.toml` の `active_branch` を更新。必要な branch 入口は `documents/notes/branches/<branch_topic>.md` に置きます。

### Workspace と依存 checkout の確認

既存の開始・状態変更・統合・実行・公開境界で、親だけでなく実際に解決された依存 inputs を確認します。workspace の実在 clone、ignored paths、`.git` file の worktree/submodule、外部 override、cache/install/生成物の由来を辿り、同じ repo の複数 clone を区別します。無関係な repo や全 toolchain は走査・更新しません。

各対象の実 path/Git root/remote/branch または detached/HEAD SHA、関連する staged/unstaged/untracked、consumer の宣言（gitlink・lock・pin・採用 PR/SHA）、実際の build/import/実行 input と override を確認。開発 clone と consumer checkout は別で、clean detached pin は正常。依存側を修正するなら最新 main または関連 Issue branch を起点にし、Issue 番号を名前に含めます。

既存 exact pin 契約には [PR → pin → consumer 実行](../rule/dependency-module-changes.md) を適用。pin と入力の不一致、dirty 入力、由来不明ならその実行を止め、path/SHA/未確認点を記録します。reset/clean/stash、別 clone/cache で隠しません。pin 不要の consumer は既存解決方式を使い、新たな pin/validator/台帳を要求しません。場所・HEAD・依存 PR・設定・mount 等が変わった対象だけを次の該当操作前に再確認します。

## 4. コミット・プッシュ

同一目的に必要な実装・呼出元・旧実装削除・文書・検証を一つの PR に揃え、独立採否できる変更は分離します。公開・統合の承認がある場合は PR 全体で受入条件と merge 後の反映を確認します。

### 範囲分割契約

[調査から導いた変更方針](../../agents/canonical/CODEX_IMPLEMENTATION.md#design-integrity-gate)に沿って、必要な移行・削除を含むレビュー可能な単位で commit します。AgentCanon と parent の変更は owner/公開先ごとに別 commit/PR にします。

### 依存から決めるコミット計画

完成状態から公開契約、利用側/API、宣言済み依存、入手経路、設定、生成物、テスト、文書を選び、依存順に移行します。小さな commit のための互換層・一時 API・仮実装は作らず、旧実装・参照・補助を退役させ、最終状態を一度に検証します。

### Commit Correctness Contract

検証は実際の最終 tree と入力に限り、未検証の中間 commit や未実行・失敗を成功扱いしません。必要な source/設定/schema/fixture/生成手順は提出物と宣言依存に揃え、手元だけの入力を使いません。競合解消等で意味が変わった部分だけ再検証し、SHA だけの変化や中間 commit のための再実行は不要です。

承認された公開は `git push -u origin <branch>` と既存 GitHub 接続で行い、最新 main との実差分と remote を読戻します。push が失敗しても commit を保持し、失敗した操作と次の対応を報告します。

## 5. Conflict 解決と merge / rebase

`git fetch origin main` と `git merge origin/main` で必要な統合を行い、文脈・状態保全を重視するときは merge を選びます。意図した削除との modify/delete は旧ファイルを復活させず、必要な修正を移行先へ反映。他 branch と同一ファイルなら現会話で衝突を確認します。

構成変更（追加・削除・移動・type・symlink）には [統合](../../agents/skills/git-workflow.md#統合) を適用。main 側でファイルを拾い直して閉じず、`git diff --name-status`、対象の `git diff` / `git ls-tree` で構成と旧呼出元の不復活を確認します。

## 6. 削除前チェック

作業用 checkout の利用終了時は [checkout cleanup](../rule/repository-topic-clone.md#クリーンアップ)、
legacy branch / worktree の削除判断は [legacy cleanup](worktree-lifecycle.md#cleanup前の確認) に従います。
branch の目的、持ち帰る知見・結果と保存先を既存 task / Issue / note から辿れるようにし、
削除対象の exact ref/path を確認します。checkout の回収と branch の削除は別の authority です。
