# experiment-lifecycle
<!--
@dependency-start
contract skill
responsibility Owns experiment run identity, lifecycle state, reproducibility core, and explicit rerun/publication decisions without owning artifact files or report prose.
upstream design ../canonical/skills.md skill canon registry
upstream design structure-planning.md reusable experiment and report structure contract
upstream design prose-reasoning-graph.md prose graph experiment-plan diagnostics overlay
@dependency-end
-->

## Method

依頼のモデル・条件・更新数を揃え、最終判断を変える測定か、明示依頼された測定だけを追加します。既存結果を先に使い、採否を左右する曖昧さは着手前に解消します。長い実行は短時間で見えない量、その観測時点、所要時間の根拠を示します。合意した範囲・停止条件を保ち、[設定](computational-optimization.md#hyperparameter-selection)と[追加変更](computational-optimization.md#before-optional-changes)に根拠を置きます。

規定の実行経路で、ソース・設定・コマンド・結果を残します。投入時は受付と結果保存先を伝え、通知または公開日程で完了を確認します。再実行前に失敗原因と変更条件を明らかにします。

## Topic boundary

Keep orchestration, per-case logic, artifacts and rendering with their project
owners. For a managed experiment, use the registered command:

```bash
tools/bin/agent-canon run-managed-experiment \
  --topic <topic> --variant <variant> --skip-report-init -- <project run command>
```

Follow [result retention](retention.md) when removing code or invalidating results.
For an experiment branch, record its origin, purpose and difference and complete
the [paper-level report](report-writing.md).
