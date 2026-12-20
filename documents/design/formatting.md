# Formatter settings

<!--
@dependency-start
contract reference
responsibility Owns AgentCanon's native formatter settings and their direct use.
upstream design ../../ROOT_AGENTS.md editing and validation boundary
downstream design ../../AGENTS.md source-specific reader map
downstream implementation ../../.editorconfig editor whitespace defaults
downstream implementation ../../ruff.toml Python formatting policy
downstream implementation ../../.clang-format C and C++ formatting policy
downstream implementation ../../rustfmt.toml Rust formatting policy
downstream implementation ../../.vscode/settings.json editor formatting adapter
@dependency-end
-->

## Ownership and purpose

AgentCanon keeps formatter settings as tracked, tool-native configuration at
its root. This page owns their location and direct use; the mandatory execution
boundary is [Validation Routing](../../ROOT_AGENTS.md#validation-routing).
Keep that boundary in the common root rather than copying a second formatter
checklist into every Skill.

| Surface | Configuration owner | Formatting operation |
|----|----|----|
| Editor whitespace | [`.editorconfig`](../../.editorconfig) | EditorConfig-aware editor; not a substitute for a language formatter |
| Python | [`ruff.toml`](../../ruff.toml) | `ruff format <edited Python paths...>` |
| C, C++, CUDA | [`.clang-format`](../../.clang-format) | `clang-format -i --style=file <edited paths...>` |
| Rust | [`rustfmt.toml`](../../rustfmt.toml) | Owning crate's existing formatting command, or `rustfmt` on edited files using its declared edition |
| Markdown | Quarto's Pandoc GFM writer | [Markdown execution](#markdown-execution) |
| VS Code integration | [Settings](../../.vscode/settings.json), [recommendations](../../.vscode/extensions.json) | Format on save for Python, C/C++/CUDA and Rust using the selected native formatter |

Run commands from the repository's existing working context and name the edited
files. Rust's language edition comes from the owning Cargo manifest and existing
command, not a new runtime selector or a value copied into the shared style.
A crate-wide command is appropriate only within the repository's accepted scope;
do not expand a bounded edit to a whole-workspace reformat.

### Markdown execution

For every Markdown file in the requested work, use Quarto's Pandoc in the shared
tool runtime to produce a GFM candidate in the writable task area. Emit YAML
front matter through the GFM writer.

``` bash
quarto pandoc "$source" --from=gfm+tex_math_dollars+yaml_metadata_block \
  --to=gfm+yaml_metadata_block --standalone --wrap=preserve --output "$candidate"
```

Inspect the candidate's diff for changes to content or document metadata before
applying it to the work checkout. Update generated Markdown through its owning
generator. Run the checker through the AgentCanon shared tool runtime:

```bash
BOOTSTRAP="$HOME/agent-canon/bootstrap.sh"
CONTROL_ROOT="$HOME"
TARGET_ROOT="$PWD"
"$BOOTSTRAP" --control-parent-root "$CONTROL_ROOT" exec --root "$TARGET_ROOT" -- \
  agent-canon docs check --root . <edited-paths>
```

For AgentCanon source work, `BOOTSTRAP` is that checkout's `bootstrap.sh`.
For a consuming project, it is the installed AgentCanon `bootstrap.sh`.
`TARGET_ROOT` is the edited checkout. The checker receives paths relative
to that root and checks their linked files.

### GitHub rendering

For a GitHub publication candidate, use the configured GitHub connection on the
host to render the final Markdown.

``` bash
gh api --method POST markdown -f mode=gfm -F text=@"$candidate" >"$preview"
```

Inspect the rendered content that matters to the change, such as tables,
checklists, code blocks, or equations. Use the GitHub page preview when a
client-rendered feature such as a particular TeX command is the subject of
verification.

## Engineering rationale

The editor and CLI share native settings; do not create a dispatcher, extra schema or sync layer. EditorConfig handles whitespace, including Markdown hard breaks; format on save cannot cover CLI, generated or conflict edits. Run the selected formatter on the final content, and capture the scope, command, result and limits in the existing validation record. Lint overlays stay independent.

## Consumer adoption boundary

Do not change consumer policy without requested adoption. Keep existing consumer settings and deliberate overrides in that project's native tracked config, with no live AgentCanon dependency, sync or unrelated migration.

## Native references

- [Ruff formatter configuration](https://docs.astral.sh/ruff/formatter/)
- [Clang-format style configuration](https://clang.llvm.org/docs/ClangFormatStyleOptions.html)
- [Rustfmt configuration](https://github.com/rust-lang/rustfmt#configuring-rustfmt)
- [EditorConfig properties](https://editorconfig.org/#supported-properties)
- [Ruff editor setup](https://docs.astral.sh/ruff/editors/setup/)
