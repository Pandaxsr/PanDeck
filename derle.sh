#!/bin/bash
# Git Bash ile çalıştır. Gerekenler: Rust (x86_64-pc-windows-gnu) ve Python. Yalnızca testler için: ./derle.sh test
set -e
cd "$(dirname "$0")"
export PATH="$HOME/.cargo/bin:$PATH"
OUT="$(cygpath -m "$HOME")/.cargo"          # kısa yol: Windows'un 260 karakter sınırı için
[ -f "$OUT/dlltool/release/dlltool.exe" ] || (cd tools/dlltool && CARGO_TARGET_DIR="$OUT/dlltool" cargo build --release)
export RUSTFLAGS="-Cdlltool=$OUT/dlltool/release/dlltool.exe --remap-path-prefix=$(cygpath -w "$HOME/.cargo")=cargo --remap-path-prefix=$(cygpath -w "$PWD")=deckpanel" CARGO_TARGET_DIR="$OUT/dp-rel"
# Testler yayınlanan exe ile aynı ayarlarda çalışır; iyileştirmesiz derlemede import tablosu bozulabiliyor.
[ "$1" = test ] && exec cargo test --release
cargo build --release
python tools/iceaktar.py "$OUT/dp-rel/release/PanDeck.exe"
cp "$OUT/dp-rel/release/PanDeck.exe" PanDeck.exe
python tools/kaynak.py PanDeck.exe "$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml | head -1)"
