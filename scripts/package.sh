#!/bin/sh
# Build a standalone deployment folder that does not depend on system libraries.
set -eu

ROOT=$(cd "$(dirname "$0")/.." && pwd)
OUT=${1:-"$ROOT/dist"}

rm -rf "$OUT"
mkdir -p "$OUT/bin" "$OUT/lib" "$OUT/models" "$OUT/assets"

cp "$ROOT/rust/target/release/aimk" "$OUT/bin/aimk"
cp "$ROOT/lib/libvosk.so" "$OUT/lib/libvosk.so"
cp "$ROOT"/rust/assets/*.wav "$OUT/assets/"
cp "$ROOT/rust/README.md" "$OUT/README.md"

cat > "$OUT/aimk" <<'LAUNCHER'
#!/bin/sh
DIR=$(cd "$(dirname "$0")" && pwd)
exec "$DIR/bin/aimk" "$@"
LAUNCHER
chmod +x "$OUT/aimk"

echo "created $OUT"
echo "next: unzip the vosk model into $OUT/models"
