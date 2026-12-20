# C++ debugging

<!--
@dependency-start
contract design
responsibility Defines native C++ debugging tool choice, image provisioning, and evidence boundaries.
upstream design ../../CONTAINER_OPERATIONS.md shared image and project execution boundary
upstream design ../conventions/coding-conventions-cpp.md C++ implementation conventions
downstream implementation ../../bootstrap/container/image/Dockerfile installs native diagnostic utilities
downstream design ../../agents/skills/cpp-review.md selects debugging evidence when relevant
downstream implementation ../../tests/tools/test_cpp_debug_tools.py verifies image additions and unchanged isolation
@dependency-end
-->

## 必要性と配置

共有イメージの既存 apt transaction が標準 `gdb` と `valgrind` を提供します。通常の Ubuntu package 解決を使い、lock/integrity、installer や wrapper を追加・変更しません。導入は bootstrap install/update が担当し、実際の version は image 検証で記録します。

## 実行境界と選択

製品 binary の再実行、live debugging、sanitizer build は、その製品の既存 runner / image
が所有します。共有 resident を製品 test runner に変えず、追加 package の存在を理由に
未登録の `tool run` ID や任意実行経路を増やしません。既存プロジェクトで必要な package
が欠ける場合も、無断の host install や別 image への切替ではなく、その環境 owner に
導入箇所を返します。共有イメージの提供と製品環境での利用確認は別の成果です。

crash / hang には GDB、再コンパイルできるメモリ破壊には ASan、言語上の未定義動作には
UBSan、未初期化値の由来や非 sanitizer binary のメモリ診断には Memcheck を使います。
並行処理の data race が問題なら TSan を別 build で使います。全ツールを一律に起動せず、
観測された問題または明示された調査に必要なものだけを選びます。

既存の実行許可、resource limit、再実行禁止を守ります。共有 resident の cap-drop、
seccomp、read-only root、network 制限は変更しません。ptrace が拒否された場合に
`--privileged`、`SYS_PTRACE`、`seccomp=unconfined` を自動追加しません。
対応する core が既にあれば再実行なしの解析を使えますが、core の取得を普遍要件に
しません。未実施の診断は未検証と記し、無関係な編集や既存の検証を止めません。

## GDB: 停止位置、変数、core

対象と対応する binary/symbol/library、元の入力と引数を使います。`gdb --nx --args "$BINARY" <args>` で `run`、`thread apply all bt full`、`frame 0`、`info locals` 等を選びます。既存 core は `gdb --nx --batch -ex 'thread apply all bt full' "$BINARY" "$CORE"`。許可された hang では interrupt して stack を確認します。GDB の exit と対象 signal/exit を分け、最適化依存の不具合を Debug build での非再現だけでは解消としません。

## Memcheck: 不正アクセス、未初期化値、leak

sanitizer なしの同じ入力で `valgrind --tool=memcheck --leak-check=full --show-leak-kinds=all --track-origins=yes --error-exitcode=1 "$BINARY" <args>`。未初期化値の由来と native leak 分類を読み、全表示を全種の exit failure と混同しません。計測負荷を通常性能と比較せず、資源上限を緩めません。

## Sanitizer: 既存 build への計測追加

既存 compiler と project-owned diagnostic target / build 設定を使います。ASan / UBSan
の例では、対象の compile と最終 link の両方に `-fsanitize=address,undefined` を渡し、
compile に `-g -O1 -fno-omit-frame-pointer -fno-sanitize-recover=undefined` を加えます。
既存 target の依存関係に沿って計測し、無関係な全 target へ global flag を注入しません。
必要な runtime library は対象 compiler の環境 owner が提供します。

UBSan は既定で診断後に継続する検査があるため、診断を test failure にする実行では
non-recovering 設定を使います。既存 program の原本出力を破棄する理由にはしません。
TSan は compile / link に `-fsanitize=thread` を使う別 build とし、ASan と同じ binary に
混在させません。Memcheck と sanitizer も別実行にします。

## 検証と結果

静的導入/隔離は `python3 -m unittest discover -s tests/tools -p test_cpp_debug_tools.py -v`。実 image の version と package 解決、許可された既存正常試験/対象不具合の native 観測とは区別します。Issue/PR に command、入力、対象 exit/signal、秘匿済み stack/診断、修正後の回帰と未実施範囲を記録します。core/locals はそのまま公開せず、診断なしを一般の正しさとは扱いません。

## 一次資料

- [GDB manual](https://sourceware.org/gdb/current/onlinedocs/gdb/)
- [Valgrind Memcheck manual](https://valgrind.org/docs/manual/mc-manual.html)
- [Valgrind core options](https://valgrind.org/docs/manual/manual-core.html)
- [Clang AddressSanitizer](https://clang.llvm.org/docs/AddressSanitizer.html)
- [Clang UndefinedBehaviorSanitizer](https://clang.llvm.org/docs/UndefinedBehaviorSanitizer.html)
- [Clang ThreadSanitizer](https://clang.llvm.org/docs/ThreadSanitizer.html)
