<!--
@dependency-start
contract policy
responsibility Documents コメント for this repository.
downstream design ../coding-conventions-python.md covers Python code
downstream design ../../../agents/skills/codex-task-workflow.md applies material decision comments during implementation
downstream design ../../../agents/skills/change-review.md reviews decision-comment lifecycle
@dependency-end
-->

# コメント

実装を変える人が知る必要のある理由を、判断が現れる箇所に書きます。
例えば、処理順を変えると未保存のデータを失うなら、どの書き込みを先に完了させる理由があるかを示します。
変更時はその理由が今も成り立つかを見直します。

利用側に必要な意味は [Docstring](../DOCSTRING_GUIDE.md#semantic-contract) が扱います。
