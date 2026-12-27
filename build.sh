#!/bin/bash
# Compile CoverDock.exe depuis Ubuntu 24.04, en un seul fichier.
# Il faut rustc-1.97, cargo-1.97, rust-1.97-src et mingw-w64. Sous Windows : cargo build --release.
set -e
cd "$(dirname "$0")"
export PATH=/usr/lib/rust-1.97/bin:$PATH RUSTC=/usr/lib/rust-1.97/bin/rustc RUSTC_BOOTSTRAP=1
export CARGO_TARGET_X86_64_PC_WINDOWS_GNU_LINKER=x86_64-w64-mingw32-gcc
cargo fetch -q
# Le chargeur de WebView2 est embarqué dans l'exe : ses fonctions sont donc liées « à retardement »,
# pour qu'il ait le temps d'être posé et chargé (win.rs).
export COVERDOCK_LOADER=$(ls ${CARGO_HOME:-$HOME/.cargo}/registry/src/*/webview2-com-sys-*/x64/WebView2Loader.dll | tail -1)
L=$PWD/target/loader; mkdir -p "$L"
{ echo "LIBRARY WebView2Loader.dll"; echo EXPORTS; x86_64-w64-mingw32-objdump -p "$COVERDOCK_LOADER" | sed -n '/Ordinal.Name Pointer. Table/,/^$/p' | grep -oE '[A-Za-z]*WebView2[A-Za-z]*|CompareBrowserVersions|GetAvailable[A-Za-z0-9]*'; } | awk '!s[$0]++' > "$L/loader.def"
x86_64-w64-mingw32-dlltool -d "$L/loader.def" --output-delaylib "$L/libWebView2Loader.dll.a"
export CARGO_TARGET_X86_64_PC_WINDOWS_GNU_RUSTFLAGS="-L native=$L -C link-arg=-ldelayimp"
cargo build --release -Zbuild-std=std,panic_abort --target x86_64-pc-windows-gnu
