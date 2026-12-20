# @dependency-start
# contract environment
# responsibility Defines the stable shared AgentCanon Python, Rust, LSP, document-rendering, and native diagnostic environment image.
# upstream design ../../../documents/design/agent-canon-bootstrap-tool-runtime.md shared tool runtime boundary
# upstream design ../../../documents/design/cpp-debugging.md native diagnostic provisioning and execution boundary
# upstream design ../../../documents/design/runtime-debugging.md system and Python diagnostic selection
# upstream implementation ../../../tools/runtime/container/seed-cargo-cache.sh offline Cargo cache setup
# downstream implementation ../lifecycle/entrypoint.sh resident liveness and dispatch
# @dependency-end

FROM ubuntu:24.04@sha256:33ceb71981b602c1a7443a53469e4dba065f7503eab3078a2d7a57a2ab987517

ARG TARGETOS
ARG TARGETARCH
ENV PYTHONDONTWRITEBYTECODE=1 \
    CARGO_HOME=/var/lib/agent-canon/cache/cargo \
    RUSTUP_HOME=/usr/local/share/agent-canon/toolchains/rustup \
    CARGO_TARGET_DIR=/var/lib/agent-canon/cache/cargo-target \
    AGENT_CANON_CARGO_TARGET_DIR=/var/lib/agent-canon/cache/cargo-target \
    AGENT_CANON_SOURCE_ROOT=/opt/agent-canon/source \
    AGENT_CANON_CACHE_ROOT=/var/lib/agent-canon/cache \
    AGENT_CANON_NATIVE_BIN=/usr/local/bin/agent-canon \
    PIPX_HOME=/usr/local/share/agent-canon/pipx \
    PIPX_BIN_DIR=/usr/local/bin \
    PIPX_MAN_DIR=/usr/local/share/man \
    AGENT_CANON_IMAGE_DEPENDENCIES_ROOT=/usr/local/share/agent-canon/image-dependencies \
    PUPPETEER_CACHE_DIR=/usr/local/share/agent-canon/puppeteer \
    PUPPETEER_CHROME_SKIP_DOWNLOAD=true \
    XDG_CACHE_HOME=/tmp/agent-canon-cache \
    OFFICECLI_NO_AUTO_INSTALL=1 \
    OFFICECLI_NO_AUTO_RESIDENT=1 \
    OFFICECLI_SKIP_UPDATE=1 \
    PATH=/usr/local/bin:/usr/local/share/agent-canon/toolchains/cargo/bin:/usr/bin:/bin

LABEL org.opencontainers.image.title="AgentCanon shared tool runtime" \
      org.opencontainers.image.version="24.04" \
      io.agent-canon.runtime="shared-v1" \
      io.agent-canon.container.max-instances="1" \
      io.agent-canon.run.read-only-rootfs="true" \
      io.agent-canon.run.network="none" \
      io.agent-canon.run.cap-drop="ALL" \
      io.agent-canon.run.no-new-privileges="true" \
      io.agent-canon.run.cpus="2" \
      io.agent-canon.run.memory="4g" \
      io.agent-canon.run.pids-limit="512" \
      io.agent-canon.run.tmpfs="/tmp"

# Build the executable tools and install their shared providers.
RUN --mount=type=bind,source=bootstrap/container/image/dependencies.toml,target=/opt/agent-canon/source/bootstrap/container/image/dependencies.toml,readonly \
    --mount=type=bind,source=bootstrap/container/image/rust-version.sh,target=/opt/agent-canon/source/bootstrap/container/image/rust-version.sh,readonly \
    --mount=type=bind,source=tools,target=/opt/agent-canon/source/tools,readonly \
    --mount=type=bind,source=.markdownlint-cli2.jsonc,target=/opt/agent-canon/source/.markdownlint-cli2.jsonc,readonly \
    --mount=type=bind,source=documents/experiments/gpu-admission-r5-ordered-integration-interface.json,target=/opt/agent-canon/source/documents/experiments/gpu-admission-r5-ordered-integration-interface.json,readonly \
    --mount=type=cache,target=/var/lib/agent-canon/cache/cargo-target,sharing=locked \
    set -eux; \
    export CARGO_HOME=/usr/local/share/agent-canon/toolchains/cargo; \
    export PATH="$CARGO_HOME/bin:$PATH"; \
    apt-get update; \
    DEBIAN_FRONTEND=noninteractive apt-get install -y --no-install-recommends \
      ca-certificates git \
      python3.12 python3.12-dev python3-packaging python3-yaml build-essential curl gdb valgrind \
      strace lsof procps util-linux; \
    case "$TARGETOS/$TARGETARCH" in \
      linux/amd64) rustup_target=x86_64-unknown-linux-gnu ;; \
      linux/arm64) rustup_target=aarch64-unknown-linux-gnu ;; \
      *) echo "unsupported_target_arch=$TARGETOS/$TARGETARCH" >&2; exit 2 ;; \
    esac; \
    curl --fail --silent --show-error --location --proto '=https' --tlsv1.2 --output /usr/local/bin/rustup-init "https://static.rust-lang.org/rustup/archive/1.28.2/${rustup_target}/rustup-init"; \
    chmod 0555 /usr/local/bin/rustup-init; \
    rust_version="$(sh /opt/agent-canon/source/bootstrap/container/image/rust-version.sh /opt/agent-canon/source/bootstrap/container/image/dependencies.toml)"; \
    rustup-init -y --no-modify-path --default-toolchain "$rust_version" --profile minimal; \
    cargo build --locked --release \
      --manifest-path /opt/agent-canon/source/tools/runtime/dispatch/agent-canon/Cargo.toml; \
    cargo build --locked --release \
      --manifest-path /opt/agent-canon/source/tools/runtime/python-provider/Cargo.toml; \
    install -m 0555 "$CARGO_TARGET_DIR/release/agent-canon" /usr/local/bin/agent-canon; \
    install -m 0555 "$CARGO_TARGET_DIR/release/agent-canon-python-provider" /usr/local/bin/agent-canon-python-provider; \
    agent-canon environment-dependencies \
      image-install --workspace /opt/agent-canon/source \
      --manifest /opt/agent-canon/source/bootstrap/container/image/dependencies.toml \
      --final-binary-dir /usr/local/bin --format text; \
    bash -ceu 'shopt -s globstar nullglob; for manifest in /opt/agent-canon/source/tools/**/Cargo.toml; do cargo fetch --locked --manifest-path "$manifest"; done'; \
    install -d -m 0755 /usr/local/share/agent-canon/runtime; \
    install -m 0444 /opt/agent-canon/source/bootstrap/container/image/dependencies.toml /usr/local/share/agent-canon/runtime/dependencies.toml; \
    install -m 0555 /opt/agent-canon/source/tools/runtime/container/seed-cargo-cache.sh /usr/local/bin/agent-canon-seed-cargo-cache; \
    printf 'agent-canon-tool-container/v1\n' > /usr/local/share/agent-canon/.agent-canon-tool-container; \
    chmod 0444 /usr/local/share/agent-canon/.agent-canon-tool-container; \
    printf 'agent-canon-runtime/v1\n' > /usr/local/share/agent-canon/runtime/.agent-canon-runtime; \
    chmod 0444 /usr/local/share/agent-canon/runtime/.agent-canon-runtime; \
    rm -rf "$CARGO_HOME/registry/src" /root/.npm /root/.cache /tmp/* /usr/local/bin/rustup-init /usr/local/share/agent-canon/pipx/shared; \
    DEBIAN_FRONTEND=noninteractive apt-get purge -y --auto-remove pipx; \
    gdb -nx --version; valgrind --version; strace -V; lsof -v; ps --version; \
    rm -rf /var/lib/apt/lists/*

# The host supplies the source checkout and registered project inputs at runtime.
RUN --mount=type=bind,source=bootstrap/container/lifecycle/entrypoint.sh,target=/src/entrypoint.sh,readonly \
    --mount=type=bind,source=bootstrap/container/dispatch/tool-wrapper.sh,target=/src/tool-wrapper.sh,readonly \
    set -eux; \
    install -m 0555 /src/entrypoint.sh /usr/local/bin/agent-canon-container-entrypoint; \
    install -m 0555 /src/tool-wrapper.sh /usr/local/bin/agent-canon-tool

ENV AGENT_CANON_CONTROL_PARENT_ROOT=/var/lib/agent-canon \
    AGENT_CANON_RUNTIME_ROOT=/var/lib/agent-canon/runtime \
    AGENT_CANON_IMAGE_ROOT=/usr/local/share/agent-canon \
    AGENT_CANON_RUNTIME_TOOLS_ROOT=/opt/agent-canon/source \
    AGENT_CANON_MOUNT_REGISTRY=/var/lib/agent-canon/mount-registry.toml \
    AGENT_CANON_IMAGE_MARKER_DIGEST=sha256:fa0a3ed734c6aa712c8446f5ea945470396df6427df761d75b78ed6ea146bcf9 \
    AGENT_CANON_RUNTIME_MARKER_DIGEST=sha256:86eded2c0e3aa36f3fe24e59a54f4eb18b0a152161d889617560a7553947ca13

WORKDIR /workspace
HEALTHCHECK --interval=30s --timeout=5s --start-period=10s --retries=3 CMD ["/usr/local/bin/agent-canon-container-entrypoint", "health"]
ENTRYPOINT ["/usr/local/bin/agent-canon-container-entrypoint"]
CMD ["resident"]
