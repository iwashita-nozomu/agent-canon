<!--
@dependency-start
contract policy
responsibility Defines public API traversal evidence and its repair-versus-preservation boundary.
upstream design ../../ROOT_AGENTS.md necessary API changes and consumer migration
upstream design ../../agents/skills/dependency-analysis.md requires cause and evidence before fixes.
upstream design ../conventions/coding-conventions-python.md defines helper and API-use discipline.
downstream implementation ../../eval/definitions/issue_eval_manifest.toml registers the API-surface eval case.
downstream design ../../agents/canonical/ROOT_IMPLEMENTATION.md applies traversal to necessary API changes
@dependency-end
-->

# API Surface Traversal Before Negative Conclusions

Fix the latest explicit user agreement under
[SEP-01](../conventions/software-engineering-principles.md#sep-01-contract-first),
then use the task-specific starting point in
[SEP-06](../conventions/software-engineering-principles.md#sep-06-kiss): composition
for new functionality, preservation review for the structure being repaired.
Traversal informs that target; it does not redesign the target around an existing
API or require deletion for every task. Before concluding that an API cannot
satisfy it, collect a bounded public-surface trail:

1. Public import/export surface, including `__all__` or documented exports.
1. Function/class signatures and constructor/config fields.
1. Nested public config fields and their public factory methods.
1. Examples, README snippets, and tests that show caller-side configuration.
1. The exact missing selector, method, field, or extension point if the
   conclusion remains negative.

This policy permits reading public surfaces needed to call the dependency
correctly. It does not authorize patching vendor internals, changing reusable
first-party APIs, or adding helper wrappers before the traversal is complete.

When planning a fix, record the public surfaces examined and the exact missing
capability when the conclusion is negative. Select the affected owner from that
evidence in the existing design rationale or task packet.

## After traversal: repair and migration

新機能は直接利用・設定・合成から始め、不足が明確な範囲だけ実装します。
依頼された修正では
[公開 API の境界](../../agents/canonical/ROOT_IMPLEMENTATION.md#public-api-additions) に従い、
必要な API 修正・置換と利用側、テスト、文書を同じ差分で整合し、旧経路を退役します。
[SEP-01](../conventions/software-engineering-principles.md#sep-01-contract-first) に従い必要な
互換性・権限を守ります。公開であることだけを変更禁止の根拠にせず、無関係な API や
新しい承認条件へ拡張しません。
