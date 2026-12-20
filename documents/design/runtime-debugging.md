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

観測された症状に対応する節だけ読み、次の判断に必要な診断だけ選びます。全ツールの
起動や全文読取りを通常編集の前提にしません。

| 症状・必要な観測 | 選択する標準機能 |
| --- | --- |
| process / thread の状態、待機位置 | [System observation](#system-observation) の `ps` |
| 開いている file descriptor、socket | 同節の `lsof` |
| file / network / child-process の syscall と失敗理由 | 同節の `strace` |
| Python の停止位置、frame、変数、fatal signal の traceback | [Python debugging](#python-debugging) の `pdb` / `faulthandler` |
| C / C++ の crash、memory corruption、未初期化値、data race | [既存 C++ debugging](cpp-debugging.md) の GDB / Memcheck / sanitizer |

## Provisioning and execution boundary

共有 image の既存 apt が `strace`、`lsof`、`procps`、対象 interpreter が標準 Python 診断を提供します。wrapper、parser、tool ID、第二 installer や pin は増やしません。image 提供と製品側利用は別。対象 owner の runner、image、interpreter、入力、resource/rerun 制限を保ち、手段がなければ owner に戻します。成功時の preflight は不要です。既存 cap-drop、seccomp、read-only、network を維持し、ptrace 拒否を `--privileged`、`SYS_PTRACE`、`seccomp=unconfined` で回避しません。

## System observation

`PID` は同じ実行環境・PID namespace で確認した担当対象です。全ホストの無制限走査や
別 session の process への attach はしません。対象終了、PID 再利用、権限・namespace に
よる不可視を区別し、取得できない情報を「異常なし」と扱いません。

thread 状態を調べる場合は、procps の snapshot を使います。

```bash
ps -L -p "$PID" -o pid,tid,stat,wchan:32,comm
```

file descriptor を調べる場合は次を使います。`-nP` は名前・port 名の解決を省きます。

```bash
lsof -nP -p "$PID"
```

同じ PID の TCP socket だけ必要なら `lsof -nP -a -p "$PID" -iTCP` とします。
`-a` なしでは選択条件が OR になり得るため、別 process の socket を混ぜません。

syscall の調査が必要で attach が許可されている場合の file-operation 例です。
`TRACE` は既存 task storage owner が選んだ書込可能な出力先で、新しい設定項目ではありません。

```bash
strace -f -tt -T -e trace=%file -o "$TRACE" -p "$PID"
```

network は `%network`、process lifecycle は `%process`、futex wait は `futex` など、
対象症状に合わせて filter を選びます。`-f` は対象 thread と子 process も追跡します。
必要な観測が得られたら既存の時間・出力上限内で detach します。この attach 形式では
strace の Ctrl-C で対象を終了せず離脱できますが、起動形式の signal 動作と混同しません。
ptrace や計測負荷で timing が変わるため、非再現を解消証明や通常性能値にはしません。

## Python debugging

`PYTHON` は対象 runner の既存 interpreter、`MODULE` は実際の対象 module です。
元が script 起動なら `-m "$MODULE"` の代わりに元の script path を維持します。
例中の引数を元の値に置き換え、診断目的で別 Python や独立 runner を作りません。

停止位置や変数を対話調査するときは標準 pdb を使います。

```bash
"$PYTHON" -m pdb -m "$MODULE" <元のプログラム引数>
```

`where`、`up` / `down`、`break`、`next` / `step`、`p <変数>` で必要な frame を調べます。
pdb は終了後に再開可能な状態へ戻るため、追加実行が許可されていなければ `quit` で終了し、
そのまま `continue` して再実行しません。式評価や `.pdbrc` も実行を伴い得ます。

fatal signal 時の Python traceback が必要な許可済み実行では、標準機能を有効にします。

```bash
"$PYTHON" -X faulthandler -m "$MODULE" <元のプログラム引数>
```

この設定だけでは通常の hang に timeout dump は発生しません。hang の traceback は
対象が既に提供する `dump_traceback_later` / 登録済み signal handler などの診断機能を
使い、未登録 signal を送信しません。必要な機能がなければ対象 owner に不足を返します。
ユーザー主導 debugging の親直接実行と修正後検証の明示指示条件は、呼出元 skill に残します。

## Evidence and validation

静的導入/隔離は `python3 -m unittest discover -s tests/tools -p test_cpp_debug_tools.py -v`、実 image は `dpkg-query -W strace lsof procps` と各 version、製品は許可済み診断と回帰確認を別に記録。導入は ptrace・可視性を保証しません。Issue/PR に command、入力、環境、実際の exit/signal、秘匿済み根拠と未取得範囲を残します。trace/locals/path/引数の原本は既存 storage owner が保持します。tool 成功を対象の正常終了とは扱いません。

## References

- [strace](https://strace.io/) / [Ubuntu strace manual](https://manpages.ubuntu.com/manpages/noble/man1/strace.1.html)
- [lsof manual](https://man7.org/linux/man-pages/man8/lsof.8.html)
- [procps ps manual](https://man7.org/linux/man-pages/man1/ps.1.html)
- [Python 3.12 pdb](https://docs.python.org/3.12/library/pdb.html)
- [Python 3.12 faulthandler](https://docs.python.org/3.12/library/faulthandler.html)
