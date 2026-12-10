#!/usr/bin/env sh
# Build Beans and open a Java project in a dedicated Neovim development config.
set -eu
ROOT=$(CDPATH= cd -- "$(dirname "$0")/.." && pwd)
PROJECT=$(CDPATH= cd -- "${1:-$ROOT/examples/playground}" && pwd)
cd "$ROOT"

# Use mise's selected JDK for indexing unless explicitly overridden (empty opts out).
BEANS_WORKSPACE_TOML_JAVA_HOME="${BEANS_WORKSPACE_TOML_JAVA_HOME-$(mise where java)}"
export BEANS_WORKSPACE_TOML_JAVA_HOME
if ! sidecar_jdk=$(mise where java@temurin-17); then
  printf '%s\n' 'The sidecar needs Temurin 17. Run mise install and retry.' >&2
  exit 1
fi

cargo build -p beans-lsp --features sidecar
(cd sidecar && ./gradlew "-Porg.gradle.java.installations.paths=$sidecar_jdk" assemble)

# The log includes document contents; keep it private.
export RUST_LOG="${RUST_LOG:-beans=debug}"
export BEANS_LSP_LOG_PATH="${BEANS_LSP_LOG_PATH:-$ROOT/target/beans-neovim.jsonl}"
export BEANS_REPO_ROOT="$ROOT"
printf 'Beans LSP traffic log: %s\n' "$BEANS_LSP_LOG_PATH"

cd "$PROJECT"
if [ "$PROJECT" = "$ROOT/examples/playground" ]; then
  exec nvim -u "$ROOT/extensions/neovim/dev.lua" src/demo/Demo.java
fi
exec nvim -u "$ROOT/extensions/neovim/dev.lua" .
