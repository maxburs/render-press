#!/bin/sh
# The local rustup toolchain is x86_64-apple-darwin (runs under Rosetta), but the
# Command Line Tools' libxcrun is arm64-only, so the x86_64 `cc` shim fails.
# Run the native arm64 clang driver instead; it links whatever -arch rustc asks for.
exec /usr/bin/arch -arm64 /usr/bin/cc "$@"
