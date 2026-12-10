#!/usr/bin/env sh
# Build Beans and open a Java project in a dedicated Helix development config.
set -eu
if command -v hx >/dev/null 2>&1; then
  editor=hx
elif command -v helix >/dev/null 2>&1; then
  editor=helix
else
  printf '%s\n' 'Helix is required. Install it with your package manager.' >&2
  exit 1
fi
LSP_LOG_NAME=beans-helix
. "$(dirname "$0")/setup.sh"

# Use a generated languages.toml without touching the user's Helix configuration.
export XDG_CONFIG_HOME="$ROOT/target/helix-dev"
mkdir -p "$XDG_CONFIG_HOME/helix"
toml_root=$(printf '%s' "$ROOT" | sed 's/[\\"]/\\&/g')
tee "$XDG_CONFIG_HOME/helix/languages.toml" >/dev/null <<EOF
[language-server.beans]
command = "$toml_root/target/debug/beans-lsp"
config = { sidecarJar = "$toml_root/sidecar/build/libs/beans-sidecar.jar" }

[[language]]
name = "java"
roots = ["beans.toml"]
language-servers = ["beans"]
EOF

cd "$PROJECT"
if [ "$PROJECT" = "$ROOT/examples/playground" ]; then
  exec "$editor" src/demo/Demo.java
fi
exec "$editor" .
