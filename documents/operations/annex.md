<!--
@dependency-start
contract workflow
responsibility Defines the generic boundary between Git branch metadata and git-annex payload operations.
upstream design BRANCH_SCOPE.md owns branch and commit scope.
upstream design ../experiments/result-log-retention-and-visualization.md owns experiment result retention.
upstream design ../runtime/private-feedback-knowledge.md owns private feedback storage.
downstream design README.md exposes the operations reader route.
@dependency-end
-->

# git-annex を使う作業の境界

共通の pointer/payload 境界です。具体的な配置・保持・転送は各 owner に従い、この文書から書き込みを自動開始しません。

## Reader map

[Branch](BRANCH_SCOPE.md)、[実験結果保持](../experiments/result-log-retention-and-visualization.md)、[private feedback](../runtime/private-feedback-knowledge.md)、[artifact writeout](../../agents/skills/result-artifact-writeout.md) が各手順の正本です。

## 操作前に固定すること

既存の storage policy を使い、repo/worktree、branch、exact path、payload owner、remote、metadata と転送/削除の範囲を固定します。既存の互換 branch や指定 PR branch を勝手に改名しません。Git の commit/ref と payload の availability/transfer は別に読み戻します。

## pointer と payload

Git tree に symlink/pointer、annex store に実体があります。locked/unlocked と payload の有無・annex 管理は別。unlock は書き込みでコピーを伴うことがあり、一律 lock に戻しません。symlink・pointer 対応・`.git/annex/objects/` を手で直さず、内部 `git-annex` tracking branch を通常 branch に merge しません。

## native operation の選び方

下表のコマンドは、owner が対象 path、remote、目的を指定したときだけ使います。引数を
省略した全体操作や `--force` による確認の迂回は、共通運用の既定にしません。

| 目的 | native operation | 書き込み・確認上の注意 |
| --- | --- | --- |
| path を annex 管理に入れる | `git annex add <path>` | pointer と annex metadata を作る。remote への転送ではない。 |
| この checkout に実体を得る | `git annex get <path>` | owner が許可した remote/config と exact path が必要。 |
| local から明示した remote へ実体を転送する | `git annex copy <path> --to=<remote>` | payload transfer と Git metadata の commit/push を別々に readback する。 |
| 明示した remote から local に実体を得る | `git annex copy <path> --from=<remote>` | payload transfer と Git metadata の commit/push を別々に readback する。 |
| 編集可能な表現にする | `git annex unlock <path>` | 表現変更を commit する書き込みで、copy による容量増加があり得る。 |
| commit、pull、push、内容同期をまとめて行う | `git annex sync` | read-only ではない。既定で local change を commit し、pull/push する。内容転送は設定・option に依存する。 |
| local payload を解放する | `git annex drop <path>` | native の安全な copy 検証に失敗したら保持する。`--force` で確認を迂回しない。 |

特に `git annex sync` を状態確認の代わりに実行しません。sync は commit と remote 更新を
伴い得るため、内容を同期するかどうかも設定や option に依存します。単なる調査には
read-only の status/info/whereis 等を使い、必要な場合だけその出力を記録します。

## failure semantics

git-annex、設定、remote、権限または payload が不足するときは推測で修復せず保持して owner に返します。pointer があっても実体は未確認。自動 get/copy、手動転送、host 変更、force drop は不可。drop の安全性と sync の metadata/payload 成功は別に確認。既存実験 route へ指定 `--annex-repo`、result dir、retention、checksum/readback を渡し、この文書で置換しません。

## 参照

- [git-annex](https://git-annex.branchable.com/)
- [git-annex copy](https://git-annex.branchable.com/git-annex-copy/)
- [git-annex sync](https://git-annex.branchable.com/git-annex-sync/)
- [git-annex unlock](https://git-annex.branchable.com/git-annex-unlock/)
- [git-annex drop](https://git-annex.branchable.com/git-annex-drop/)
- [git-annex internals](https://git-annex.branchable.com/internals/)
