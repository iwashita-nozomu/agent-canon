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

## 要約

自明な処理の説明ではなく、変更の正しさに関わる前提と判断を、担当コードの近くに残します。

## 規約

### 責務コメント

名前・型・配置で責務を復元できない関数、メソッド、補助の直前に、担当する判断・変換・
状態遷移・境界を一行程度で示します。自明な property、stub、型宣言、小関数は不要です。

### 判断コメント

`needs_local_comment` は、重要な制約があり、その理由が名前・型・構造から復元できず、
将来の変更で壊れ得る判断です。三条件が揃えばコメントは必須です。対象は前提・事後条件・失敗時の
挙動、数式・誤差・安定化、並行・順序・原子性・リソース寿命・回復、安全・権限・データ公開、
外部契約・互換性など。守る条件と理由、誤変更時の影響を示します。

### 配置と参照

判断を所有する最も狭い安定した箇所に置きます。広域契約は文書 path と条項を示し、
Issue・PR だけに局所理由を預けません。長い説明が要るなら、まず名前・型・責務・API を簡素化します。

### 変更時の同期

説明する挙動、前提、式、順序、境界を変えた差分でコメントも更新または削除します。
削除時に必要な理由が失われるなら、名称・型・構造・正本文書・局所コメントへ残します。

## 検証

- 規約文書と実装・review 経路の wiring は `agent-canon check-convention-compliance --root . --format json` で検証します。
- 個々の差分に必要な判断コメントの有無、正確性、同一差分での同期は [agents/skills/change-review.md](../../../agents/skills/change-review.md) の concrete invariant / reachable maintenance failure 判定で検証します。
- comment count、行密度、逐語説明の数を機械判定する checker は追加しません。

## 禁止事項

逐語説明、コメント数や行密度を満たす記述、設計書や Issue の転載、曖昧または
複雑な実装の言い訳、実装と矛盾する記述を置きません。
