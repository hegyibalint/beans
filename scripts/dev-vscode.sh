#!/usr/bin/env sh
# Build Beans and open its VS Code extension-development host on a Java project.
set -eu
. "$(dirname "$0")/setup.sh"

if [ ! -d extensions/vscode/node_modules ]; then
  npm --prefix extensions/vscode ci
fi
npm --prefix extensions/vscode run compile

# Isolate the dev instance so it inherits this script's environment.
if [ "$PROJECT" = "$PWD/examples/playground" ]; then
  code --new-window --disable-extensions --user-data-dir "$PWD/target/vscode-dev" \
    --extensionDevelopmentPath="$PWD/extensions/vscode" \
    "$PROJECT" "$PROJECT/src/demo/Demo.java"
else
  code --new-window --disable-extensions --user-data-dir "$PWD/target/vscode-dev" \
    --extensionDevelopmentPath="$PWD/extensions/vscode" "$PROJECT"
fi
