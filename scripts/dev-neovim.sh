#!/usr/bin/env sh
# Build Beans and open a Java project in a dedicated Neovim development config.
set -eu
LSP_LOG_NAME=beans-neovim
. "$(dirname "$0")/setup.sh"
export BEANS_REPO_ROOT="$ROOT"

cd "$PROJECT"
if [ "$PROJECT" = "$ROOT/examples/playground" ]; then
  exec nvim -u "$ROOT/extensions/neovim/dev.lua" src/demo/Demo.java
fi
exec nvim -u "$ROOT/extensions/neovim/dev.lua" .
