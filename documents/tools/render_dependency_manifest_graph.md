# Dependency graph review

The dependency checker owns edges, target resolution, cycle classifications
and pass/fail status. Use only the required scope and store optional outputs in
the authorized runtime directory. Do not publish the repository inventory merely
to make an illustration.

- Choose an authorized runtime output directory in `review`. Run `bash tools/analysis/dependencies/check_dependency_graph.sh --root . --graph-tsv "$review/dependencies.tsv"`; add `--changed` only for a selected changed-scope review. Keep the exit status, broken-target findings and cycle findings. Use `--cycle-report-only` only under existing cycle-debt policy; it does not make invalid targets pass.
- For whole-graph isolation, use `tools/bin/agent-canon source-dependency-graph --root . --edges-out "$review/edges.tsv" --manifests-out "$review/manifests.txt"`. Its edge TSV has no header: direction, kind, source, target. A manifest absent from both endpoint columns is isolated. Use full topology, not the visible subset of a changed review, to make that claim.
- Use `grep -n -F -- '<tracked path>' "$review/dependencies.tsv"` to focus a path. For a Markdown summary, list relevant incoming/outgoing edges, fan-in/out, findings, scope and ownership. Read manifests with `git show <ref>:<path>` and apply the repository's shared versus consumer-local ownership rules; a filename alone does not establish ownership.
- For a Graphviz project, copy the selected relationships into a DOT file with Graphviz-quoted paths and labels for direction/kind. Cluster shared and consumer-local owners when helpful. Keep the checker output for cycle and invalid-target diagnostics; the diagram does not recompute them.

```bash
dot -Tsvg "$review/selected.dot" > "$review/selected.svg"
```

This route does not produce the former six-file bundle, Graph IR or interactive
HTML viewer. Existing outputs are not migrated or deleted.
