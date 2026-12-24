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

親レポの監査では依頼全体から対象責務を選び、対象の AGENTS・正本・実際の利用側を読みます。全体監査は全責務、部分監査は依頼と変更の影響範囲を対象とします。Git の tracked tree を根拠にし、必要なら `git ls-files -- <path>`、`git diff`、`rg` で対象を絞ります。親 root 外、別 checkout、submodule 内部、個人設定は許可された範囲でのみ調べます。

| 責務 | 調査・修正の正本 |
| --- | --- |
| 構造・path owner | [structure-refactor](structure-refactor.md)：存在/kind は structure contract、一般 path の一意な owner/class は responsibility scope。それ以外の判定表を作らない |
| AgentCanon・親の分離 | [agent-canon-update](agent-canon-update.md)：親固有の変更・共通 source の変更と公開先を区別。旧 vendor、root projection、親への共用 runtime を戻さない |
| 依存・header | [dependency-analysis](dependency-analysis.md)：実際の利用側・宣言・方向・欠落、必要な既存検査 |
| 型・コード | [oop-type-design](oop-type-design.md)、[cpp-review](cpp-review.md)、[python-review](python-review.md)：型、状態、数学/実装の契約、不要な helper・hardcode |
| 環境 | [environment-maintenance](environment-maintenance.md)：親の Dockerfile・Make/Compose、再現可能な依存、非 root、GPU/driver の host 境界、secret・mount の分離。変更に必要なときだけ親の build |
| 文書・設計 | [long-form-writing](long-form-writing.md)、[md-style-check](md-style-check.md)：正本、設計と実装の対応、参照・書式 |
| テスト | [test-design](test-design.md)：実際の保証に対応する独立 oracle と既存の project-native test。静的な根拠で足りれば追加 test は不要 |
| CI・Skill・Hook | [agent-orchestration](agent-orchestration.md)：正本と配布先の対応、親所有の CI、host native route。不要な gate・重複実行を増やさない |
| テンプレート・生成物 | [document-canon-cleanup](document-canon-cleanup.md)、[result-artifact-writeout](result-artifact-writeout.md)：固定テンプレートを守り、生成物や生結果を正本・Gitに重複保存しない |

## Audit And Repair Loop

各対象を実際の根拠で確認し、問題は共通原因をまとめて担当へ戻します。権限内で修正し、変更した実利用側と通常入口の必要最小の検証を行います。静的確認で十分なものに実行や全 CI を追加しません。未知の事項を推測せず、調査範囲、確認結果、修正、残る阻害条件を報告します。未確認・failed・deferred・blocked を完了として扱わず、独立した項目は続けます。親固有の変更は親、共通変更は AgentCanon が所有し、利用者の差分と非公開の証拠を保護します。
