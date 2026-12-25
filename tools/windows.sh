#!/bin/sh
# Compila il programma e l'installer per Windows da Linux (Ubuntu): rustc-1.97, cargo-1.97, rust-1.97-src, mingw-w64, nsis.
set -e
cd "$(dirname "$0")/.."
export PATH=/usr/lib/rust-1.97/bin:$PATH RUSTC_BOOTSTRAP=1
# Ai sorgenti di Ubuntu manca una dipendenza che serve solo per Windows: la si rimette (richiede i permessi di root).
STD=$(rustc --print sysroot)/lib/rustlib/src/rust/library/std/Cargo.toml
grep -q windows-link "$STD" || sed -i 's|^\[dev-dependencies\]|[target."cfg(windows)".dependencies.windows-link]\npath = "../windows_link"\ndefault-features = false\n\n[dev-dependencies]|' "$STD"
GCC=$(dirname "$(x86_64-w64-mingw32-gcc-posix -print-libgcc-file-name)")
export CC_x86_64_pc_windows_gnu=x86_64-w64-mingw32-gcc-posix
export CARGO_TARGET_X86_64_PC_WINDOWS_GNU_LINKER=x86_64-w64-mingw32-gcc-posix
export RUSTFLAGS="-L native=$GCC -L native=/usr/x86_64-w64-mingw32/lib -C link-arg=-static-libgcc"
cargo build --release -Zbuild-std=std,panic_unwind --target x86_64-pc-windows-gnu --target-dir target/win "$@"
VER=$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml | head -1)
makensis -V2 -INPUTCHARSET UTF8 -DDLL -DVERSIONE="$VER" -DDA="$PWD/target/win/x86_64-pc-windows-gnu/release" installer/Flashpoint.nsi
