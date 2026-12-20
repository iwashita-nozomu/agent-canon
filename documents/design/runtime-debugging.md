# Runtime debugging

<!--
@dependency-start
contract design
responsibility Selects standard system and Python diagnostics without creating another execution route.
upstream design ../../ROOT_AGENTS.md fixed execution and evidence boundaries
upstream design ../../CONTAINER_OPERATIONS.md shared image and product environment boundary
downstream design cpp-debugging.md selected native stack and memory diagnostics
downstream design ../../agents/skills/python-review.md conditional Python diagnostic reader
downstream design ../../agents/skills/user-guided-debugging.md conditional parent-executed diagnostic reader
downstream implementation ../../bootstrap/container/image/Dockerfile native utility provisioning
downstream implementation ../../tests/tools/test_cpp_debug_tools.py existing provisioning regression
@dependency-end
-->

## Tool selection

必要な観測だけ選びます。[System observation](#system-observation) は thread/pid に `ps`、FD/socket に `lsof`、syscall に `strace`。[Python](#python-debugging) はフレームと fatal trace、[C++](cpp-debugging.md) は crash・memory・race。全ツールの一律起動や全文読込は不要。

## Provisioning and execution boundary

共有 image の既存 apt が `strace`、`lsof`、`procps`、対象 interpreter が標準 Python 診断を提供します。wrapper、parser、tool ID、第二 installer や pin は増やしません。image 提供と製品側利用は別。対象 owner の runner、image、interpreter、入力、resource/rerun 制限を保ち、手段がなければ owner に戻します。成功時の preflight は不要です。既存 cap-drop、seccomp、read-only、network を維持し、ptrace 拒否を `--privileged`、`SYS_PTRACE`、`seccomp=unconfined` で回避しません。

## System observation

同じ環境・PID namespace で確認した担当 `PID` だけを対象にします。終了・再利用・不可視を区別し、取得不能は異常なしと見なしません。

| 観測 | 標準コマンド |
| --- | --- |
| thread 状態と待機先 | `ps -L -p "$PID" -o pid,tid,stat,wchan:32,comm` |
| FD / TCP のみ | `lsof -nP -p "$PID"` / `lsof -nP -a -p "$PID" -iTCP`（条件を AND） |
| 許可済み syscall attach | `strace -f -tt -T -e trace=%file -o "$TRACE" -p "$PID"`。既存 storage の書込先を使い、症状に応じて %network/%process/futex 等を選ぶ |

`strace -f` は thread/child も追います。範囲・時間・出力を絞り、attach 時は Ctrl-C で対象を止めずに detach（起動形式とは別）。ptrace で timing が変わり得るため、非再現は解消の証拠でも性能値でもありません。

## Python debugging

対象 runner と元の args/interpreter/module または script を保持します。対話は `"$PYTHON" -m pdb -m "$MODULE" <args>`、fatal traceback は `"$PYTHON" -X faulthandler -m "$MODULE" <args>`。pdb は `where`、`up/down`、`break`、`next/step`、`p` を必要分使い、追加実行の許可がなければ continue せず quit。式評価や `.pdbrc` も実行になります。

faulthandler を指定するだけでは hang dump は起きません。既存の `dump_traceback_later` / 登録済み handler を使用し、未登録 signal は送らず、機能がなければ owner に戻します。ユーザー主導の直接実行・修正後検証の承認条件は呼出元 Skill を参照。

## Evidence and validation

静的導入/隔離は `python3 -m unittest discover -s tests/tools -p test_cpp_debug_tools.py -v`、実 image は `dpkg-query -W strace lsof procps` と各 version、製品は許可済み診断と回帰確認を別に記録。導入は ptrace・可視性を保証しません。Issue/PR に command、入力、環境、実際の exit/signal、秘匿済み根拠と未取得範囲を残します。trace/locals/path/引数の原本は既存 storage owner が保持します。tool 成功を対象の正常終了とは扱いません。

## References

- [strace](https://strace.io/) / [Ubuntu strace manual](https://manpages.ubuntu.com/manpages/noble/man1/strace.1.html)
- [lsof manual](https://man7.org/linux/man-pages/man8/lsof.8.html)
- [procps ps manual](https://man7.org/linux/man-pages/man1/ps.1.html)
- [Python 3.12 pdb](https://docs.python.org/3.12/library/pdb.html)
- [Python 3.12 faulthandler](https://docs.python.org/3.12/library/faulthandler.html)
