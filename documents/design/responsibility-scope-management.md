# Responsibility Scope Management

<!--
@dependency-start
contract reference
responsibility Documents the canonical total single-owner relation for tracked paths in each repository.
upstream design ../structure/repo-structure-contract.toml separate path existence and kind contract
upstream design ../../responsibility-scope.toml machine-readable repo-local ownership manifest
downstream design ../../templates/documents/responsibility-scope.template.toml starter manifest for template-derived repositories
upstream design ../../tools/catalog.yaml structured tool ownership
downstream implementation ../../tools/runtime/dispatch/agent-canon/src/responsibility_scope.rs validates total single ownership
@dependency-end
-->

Repository surfaces are managed by responsibility scope, not only by file path.
The source of truth is a top-level `responsibility-scope.toml` in the repository
being checked. AgentCanon owns the validator and starter template; it does not
own the responsibility map for template-derived repositories.

## Ownership Relation

全 tracked path（`git ls-files`）は `[[scope]]` の `paths` に一致し `exclude_paths` に除外されない owner を一つだけ持ちます。optional/retired pattern が空集合でも失敗ではありません。必要 path の存在/kind は structure contract、ヘッダ選択は dependency contract が所有し、この manifest で再定義しません。

各 scope は `owner`、`class`、`paths`、任意の `exclude_paths`、`protecting_tools`、repository-qualified な `github_issues` を宣言します。

## Owner Classes

- `agent-canon`: shared runtime, policy, tooling, memory, eval, and Issue routing
  maintained in the AgentCanon repository.
- `template`: template-local active contracts and parent-repo integration files.
- `derived-project`: project-owned implementation, experiments, reports, and
  durable project state.
- `github`: GitHub Actions, PR templates, GitHub automation, and GitHub Issue
  authority/transport behavior.
- `external-vendor`: third-party skills or agent components vendored into
  AgentCanon. GitHub-sourced external repositories stay below
  `vendor/<asset-class>/<github-owner>/<import-id>/` and are exposed through
  adapters or manifests rather than copied into canonical runtime paths.

## Tool Contract

`tools/bin/agent-canon responsibility-scope --root .` checks unique ownership, existing catalog tools and Issue identity. Planned path lookup repeats `--path <path>`, emitting JSON `path_owners` or text `RESPONSIBILITY_SCOPE_PATH_OWNER=<path>:<scope-ids>`; omission leaves the default report unchanged.

Use the consumer root's own manifest; the [starter](../../templates/documents/responsibility-scope.template.toml) is a starting point, not a parent ownership map. Ruff owns import findings and the separate task authority owns permissions to rewrite vendor code. Do not patch installed libraries in place: use an adapter, fork/upstream change, or manifest-backed import.

## GitHub Issue Authority

GitHub Issues are the sole durable Issue authority, and every reference uses a
repository-qualified URL or number. Responsibility-scope validation checks that
identity. Online/offline publication and readback behavior belong to
[issue_sync.rs](../../tools/runtime/dispatch/agent-canon/src/issue_sync.rs).

## Eval Evidence

Eval and hook results are AgentCanon-owned evidence. They live under
the mounted `.agent-canon/log-archive/` archive. The source tree must not
contain an `agents/evals/results/` result surface. They are validated by:

```bash
tools/bin/agent-canon eval-accumulation-check --root .
```

This gate checks structure, ignored-file status, JSONL readability, and unique
run identifiers. It does not delete or compact old results; retention is a
separate explicit maintenance task.
