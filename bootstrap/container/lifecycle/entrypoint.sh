#!/usr/bin/env bash
# @dependency-start
# contract environment
# responsibility Optional image tool verification and offline cache seeding.
# upstream design ../../../documents/design/agent-canon-bootstrap-tool-runtime.md optional tool environment
# downstream implementation ../image/Dockerfile optional tool image
# @dependency-end

set -euo pipefail

activate() {
    verify_tools
    exec /usr/local/bin/agent-canon-seed-cargo-cache
}

verify_tools() (
    local scratch
    local verifier=/usr/local/bin/agent-canon
    scratch=$(mktemp -d)
    trap 'rm -r -- "$scratch"' EXIT

    "$verifier" --version
    agent-canon-python-provider runtime
    CARGO_HOME=/usr/local/share/agent-canon/toolchains/cargo \
        "$verifier" environment-dependencies image-verify \
        --workspace /workspace \
        --manifest /usr/local/share/agent-canon/runtime/dependencies.toml \
        --format text

    cat > "$scratch/README.md" <<'EOF'
# Image smoke

Open the [linked fixture](target.txt). The formula is $x^2$.

```mermaid
flowchart LR
  A --> B
```
EOF
    printf 'Fixture\n' > "$scratch/target.txt"
    quarto pandoc --version >/dev/null
    "$verifier" docs check --root "$scratch" README.md
    printf '%s\n' 'q_{\rm model}' | katex --format mathml --output "$scratch/equation.xml"
    grep -q '<math' "$scratch/equation.xml"
)

case "${1:-}" in
    verify-tools)
        [[ "$#" -eq 1 ]] || {
            echo "usage: $0 verify-tools" >&2
            exit 64
        }
        verify_tools
        ;;
    activate)
        [[ "$#" -eq 1 ]] || {
            echo "usage: $0 activate" >&2
            exit 64
        }
        activate
        ;;
    *)
        echo "usage: $0 activate | verify-tools" >&2
        exit 64
        ;;
esac
