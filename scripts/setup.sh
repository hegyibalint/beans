# Sourced by the editor launchers. Resolve the project before changing directories.
ROOT=$(CDPATH= cd -- "$(dirname "$0")/.." && pwd)
PROJECT=$(CDPATH= cd -- "${1:-$ROOT/examples/playground}" && pwd)
cd "$ROOT"

# Use mise's selected JDK for indexing unless explicitly overridden (empty opts out).
export BEANS_WORKSPACE_TOML_JAVA_HOME="${BEANS_WORKSPACE_TOML_JAVA_HOME-$(mise where java)}"
if ! sidecar_jdk=$(mise where java@temurin-17); then
  printf '%s\n' 'The sidecar needs Temurin 17. Run mise install and retry.' >&2
  exit 1
fi

cargo build -p beans-lsp --features sidecar
(cd sidecar && ./gradlew "-Porg.gradle.java.installations.paths=$sidecar_jdk" assemble)

# These logs include document contents; keep them private.
export RUST_LOG="${RUST_LOG:-beans=debug}"
export BEANS_LSP_LOG_PATH="${BEANS_LSP_LOG_PATH:-$ROOT/target/${LSP_LOG_NAME:-beans-lsp}.jsonl}"
printf 'Beans LSP traffic log: %s\n' "$BEANS_LSP_LOG_PATH"
