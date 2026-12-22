<!--
@dependency-start
contract policy
responsibility Documents コメント for this repository.
downstream design ../coding-conventions-house-style.md projects Python responsibility-comment syntax
downstream design ../../../agents/skills/comprehensive-development.md applies material decision comments during implementation
downstream design ../../../agents/skills/change-review.md reviews decision-comment lifecycle
downstream implementation ../../../tools/runtime/dispatch/agent-canon/src/convention_compliance.rs verifies convention wiring
@dependency-end
-->

# コメント

この章は、コード上のコメントが保存する情報と、その更新条件を定めます。
コメント量を増やすことではなく、コードだけでは復元できない実装判断を、将来の変更者が誤って壊さない形で残すことを目的にします。

## 規約

### 責務コメント

名前・型・配置から読めない関数/メソッドの責務は定義直前の一行で説明します。処理の逐語説明でなく、担当する判断・変換・遷移・境界を示します。自明な property、stub、型宣言、小関数は不要です。

### 判断コメント

```text
needs_local_comment(decision)
  := material_constraint(decision)
     and rationale_not_recoverable_from_names_types_or_structure(decision)
     and plausible_change_can_violate_the_invariant(decision)
```

`material_constraint` は契約条件と失敗、数理・数値上の制約、並行性・順序・寿命・rollback、安全/権限/露出/外部 protocol、互換性や禁止代替を含みます。何が必ず成り立つか、現行手段の理由、変えた場合の失敗や禁止手段のうち適用するものだけ書きます。

### 配置と参照

判断を所有する最も狭い安定箇所に置き、共通契約は canonical path/clause を指します。Issue/PR だけへ安全な変更理由を退避しません。長くなるならまず名前・型・責務・API を簡潔にします。

### 変更時の同期

logic/式/順序/境界/failure を変更した差分でコメントも更新・削除します。stale・misleading は欠陥です。削除前に必要な判断根拠をコード・正本・別の局所コメントへ移します。

## 検証

- 規約文書と実装・review 経路の wiring は `agent-canon check-convention-compliance --root . --format json` で検証します。
- 個々の差分に必要な判断コメントの有無、正確性、同一差分での同期は [agents/skills/change-review.md](../../../agents/skills/change-review.md) の concrete invariant / reachable maintenance failure 判定で検証します。
- comment count、行密度、逐語説明の数を機械判定する checker は追加しません。

## 禁止事項

逐語説明、quota/行密度/関数数目的の水増し、文書の長文コピー、複雑な実装・重複責務・曖昧な名前の埋め合わせ、変更後に矛盾するコメントは禁止です。
