<!--
@dependency-start
contract policy
responsibility Routes readers to individual rule owners without redefining their clauses.
upstream design ../README.md documents index
upstream design ../design/README.md design canon reader route
upstream design ../structure/repo-structure-contract.toml machine validator companion
downstream design naming.md naming policy owner
downstream design directory-structure.md document placement and authority owner
downstream design dependency-module-changes.md dependency identity and pin owner
downstream design repository-topic-clone.md generic checkout lifecycle owner
downstream implementation ../../tools/runtime/dispatch/agent-canon/src/convention_compliance.rs convention validation
downstream implementation ../../tools/runtime/dispatch/agent-canon/src/repo_structure_contract.rs structure validation
@dependency-end
-->

# 文書規約

## 読者の入口

- [命名・本文の言語](naming.md#文書-filename)
- [配置・分割・証拠境界](directory-structure.md#正本の境界)
- [依存の identity・pin](dependency-module-changes.md)
- [作業 checkout](repository-topic-clone.md)

## 所有境界

この索引は規則を追加しません。個別の設計と実装境界は [設計正本](../design/README.md)。
