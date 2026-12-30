<!--
@dependency-start
contract policy
responsibility Documents 文書の配置・分割・正本境界の規約。
upstream design ./README.md document rule canon index
upstream design ../design/README.md design canon reader route
upstream design ../structure/repo-structure-contract.toml machine validator companion
downstream implementation ../../tools/runtime/dispatch/agent-canon/src/repo_structure_contract.rs expected tree validation
downstream implementation ../../tools/runtime/dispatch/agent-canon/src/responsibility_scope.rs responsibility validation
@dependency-end
-->

# ディレクトリ構成

この文書は、文書をどこに置くか、どの責務で分割するか、どこを正本にするかを決める抽象規約です。
各プロジェクトの実際の構成は、そのプロジェクトの README と既存の正本が所有します。

## 配置と分割の判断軸

owner、reader、根拠、更新周期、検証責務、downstream consumer を比較します。まとまる責務は
一つの正本にし、異なる責務は分けます。長さや作業順だけでは分割しません。

## 正本の境界

| ファイル・場所 | 責務 |
| --- | --- |
| ルート `README.md` | 恒久的な目的、解く問題、核となるアイデア、対象・範囲、利用方法への入口。暫定計画、実行結果、操作の履歴は置かない。 |
| `InitialWorkflow.md` | 初回に行う具体的な作業（参照する既存資産、データ・依存、実装順、得る成果）。完了したら通常運用・後続作業の手順として再適用しない。 |
| `AGENTS.md` | プロジェクト固有の作業規則。導入済み共通指示・README を複製しない。 |
| `docker/README.md` 等 | 継続的な環境構築・実行方法。設定値の正本は実際の設定ファイル。 |
| `data/README.md` | 入力データの取得元・版・配置・固定リンク・参照方法。 |
| `documents/design/` | 現行のモデル・定式化・仮定・実装境界。作業順・実行結果は置かない。 |
| `experiments/<topic>/README.md` | 個別実験の問い、比較条件、入力・出力、設定・実行入口。実行ごとの観測結果は報告へ。 |
| 実験 report | 実施した条件、結果、根拠・解釈、限界、再現参照、AI の貢献。生データ・生成物は所定の外部保管先へ。 |
| 論文・テーマノート | 論文の論証、または複数成果から得た恒久的知見。 |
| Issue・PR・会話・Git 履歴 | 作業の経過、暫定案、個別変更、過去の状態。 |

必要な責務だけ既存のファイルに持たせます。表の全ファイルを機械的に作らず、小さなレポでは README だけでもよい。情報を移すときは元の重複を削除し、正本への参照に置き換えます。

- `documents/rule/` は、命名・配置・構成判断を再利用できる抽象規約として持ちます。
- `documents/design/` は、個別の target state、実装境界、前提、影響範囲を固定する設計正本として持ちます。ここには配置規則そのものを複製しません。
- reports、logs、raw evidence、generated artifacts、issues は、それぞれの evidence または運用 owner に置き、design の代替にしません。
- machine validator が必要とする expected directory/path は `documents/structure/repo-structure-contract.toml` に置き、人間向けの理由や規約をそこへ重複記載しません。

## 参照と到達性

追加・移動時は既存の読者の入口から必要な場面で正本に到達できるようにし、直接参照先の path
と anchor を確認します。索引だけでは適用の証拠になりません。孤立判定では相互リンクや
台帳の言及と、実際の参照・import・include・discovery・生成時利用を区別します。
名前検索 0 件だけを根拠に削除しません。

同じ責務の複製は既存正本へ統合し、固有情報も利用もないものは担当範囲で削除します。
未確認の外部・動的利用は Issue に残し、無関係な推移依存の全面移行は要求しません。
既存の Markdown、catalog、import を使い、接続のためだけの台帳・checker は追加しません。

## 更新と検証

責任境界、reader route、source/evidence、downstream consumer のいずれかが変わったときに、この規約と該当 directory README を見直します。
配置の整合性は `repo-structure-contract`、責任の重複は `tools/bin/agent-canon responsibility-scope` で確認します。
