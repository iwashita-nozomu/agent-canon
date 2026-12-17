# Wiki Publication
<!--
@dependency-start
contract skill
responsibility Documents Wiki Publication Workflow for this repository.
upstream design ../canonical/CODEX_WORKFLOW.md skill and workflow registry
upstream design ../canonical/CODEX_WORKFLOW.md tool/skill composition contract
upstream design ./README.md runtime and repository separation contract
upstream implementation ../../tools/runtime/dispatch/agent-canon/src/wiki_publish.rs wiki publication gate tool
downstream implementation ../../.codex/personal/skills/wiki-publication/SKILL.md exposes the runtime skill shim
@dependency-end
-->

## Use When

- user asks for publishing AgentCanon content to GitHub wiki with an explicit
  default-branch-only, source-bound workflow;
- branch-independent, sidecar-published, reader-projection wiki updates are needed
  (never canonical, never a local project `wiki` directory);
- publication is approved in two stages: prepare/check then publish with reviewer digest.

## Scope

This skill owns the wiki publication routing, not experiment pipelines or AgentCanon
submodule pinning. It must not infer keyword routing, branch heuristics, or parent
repo responsibilities.

## Procedure

1. Validate request metadata, writer/reviewer identity, and the explicit external
   runtime root. Resolve the wiki sidecar path inside that runtime before Git runs;
   missing or out-of-scope runtime configuration stops before remote reads or clone.
2. Read `agents/skills/catalog.yaml` entry for `wiki-publication` and the runtime
   skill instructions.
3. Resolve target wiki remote from `<repo>.wiki.git`. If it has no default branch
   refs, the tool returns `next_action=default_branch_unavailable` and does not
   mutate the wiki. Once initialized, clone the default branch when needed and
   require the checked-out branch to equal it. For an existing sidecar, require its
   `origin` to match the selected wiki, its local head to match the exact remote
   default-branch head, and its worktree to be clean.
4. Inventory all top-level `.md` pages in the selected wiki sidecar; require
   `Home.md`, `_Sidebar.md`, and `_Footer.md`.
5. Format each page with the [Pandoc GFM writer](../../documents/design/formatting.md#markdown-execution),
   bind the exact source commit marker,
   and compute deterministic SHA-256 over sorted page path+bytes.
6. In check mode, return digest and summary; publish requires
   `--expected-page-set-digest` to match exactly that digest. If no prepared page
   differs from the existing page set, return `NO_CHANGES` without write, commit,
   or push.
7. When changes exist, write and stage only changed prepared pages, commit them,
   push only `HEAD:<default branch>`, and read back exact remote branch head.

## Output Contract

`tools/runtime/dispatch/agent-canon/src/wiki_publish.rs` emits compact JSON including:

- action (`publish`)
- wiki remote URL
- default branch
- source repo commit
- page-set digest and page count
- local and remote head commit on publish
- `NO_CHANGES` when the approved page set already matches the sidecar
- typed blockers if any
