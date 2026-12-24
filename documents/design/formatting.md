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

共有設定は下表の各ツール固有ファイルです。実行条件は [Validation Routing](../../ROOT_AGENTS.md#validation-routing) が所有します。

| Surface | Configuration owner | Formatting operation |
|----|----|----|
| Editor whitespace | [`.editorconfig`](../../.editorconfig) | EditorConfig-aware editor; not a substitute for a language formatter |
| Python | [`ruff.toml`](../../ruff.toml) | `ruff format <edited Python paths...>` |
| C, C++, CUDA | [`.clang-format`](../../.clang-format) | `clang-format -i --style=file <edited paths...>` |
| Rust | [`rustfmt.toml`](../../rustfmt.toml) | Owning crate's existing formatting command, or `rustfmt` on edited files using its declared edition |
| Markdown | Quarto's Pandoc GFM writer | [Markdown execution](#markdown-execution) |
| VS Code integration | [Settings](../../.vscode/settings.json), [recommendations](../../.vscode/extensions.json) | Format on save for Python, C/C++/CUDA and Rust using the selected native formatter |

既存の作業場所で編集対象だけを指定します。Rust edition は crate manifest から取り、crate 全体の整形はその範囲が承認されたときだけ行います。

### Markdown execution

対象 Markdown は Quarto の Pandoc で、書き込み可能な作業場所に front matter 付き GFM 候補を出力します。

``` bash
quarto pandoc "$source" --from=gfm+tex_math_dollars+yaml_metadata_block \
  --to=gfm+yaml_metadata_block --standalone --wrap=preserve --output "$candidate"
```

Inspect the candidate's diff for changes to content or document metadata before
applying it to the work checkout. Update generated Markdown through its owning
generator. Use the configured native tools directly on edited Markdown. For changed links,
check local targets offline; validate changed math or diagrams in the actual renderer.

```bash
markdownlint-cli2 <edited-paths>
lychee --config tools/validation/documentation/config/lychee.toml <edited-paths>
```

Use the project's own link-check configuration where provided, or `lychee --offline` for local targets. For Mermaid, render the changed diagram with `mmdc -i diagram.mmd -o "$preview"`. For fixed experiment templates, resolve links in the intended generated topic layout rather than rewriting their relative targets. Check that local links are portable, stay within the authorized repository and resolve uniquely before repairing them.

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
