#!/bin/sh
# Download the xterm.js packages VS Code 1.150 ships (xterm 6.1.0-beta.337,
# addon-image 0.10.0-beta.335) into vendor/.
set -e
cd "$(dirname "$0")"
for spec in xterm/xterm-6.1.0-beta.337 addon-image/addon-image-0.10.0-beta.335 addon-webgl/addon-webgl-0.20.0-beta.333; do
  pkg=${spec%%/*}
  rm -rf "vendor/$pkg" && mkdir -p "vendor/$pkg"
  curl -sfL "https://registry.npmjs.org/@xterm/$pkg/-/${spec#*/}.tgz" | tar xz -C "vendor/$pkg" --strip-components=1
done
