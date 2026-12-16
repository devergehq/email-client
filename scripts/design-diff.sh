#!/usr/bin/env bash
# Design-conformance loop: capture the real app in a scene and put it beside
# the design frame it must match.
#
#   bash scripts/design-diff.sh <scene> <frame-slug> [light|dark]
#   e.g. bash scripts/design-diff.sh inbox window-unified-inbox-light
#
# Writes target/design-diff/<frame-slug>.{app,side}.png and prints one line:
#   DESIGN-DIFF frame=<slug> size=<w>x<h> mean_abs_diff=<0..255> changed_px=<pct>%
# Reference frames: docs/design/frames (exported from ~/Documents/email-client.pen).
# This captures the screen, so it depends on the display (a 1024x768 CI runner
# clamps the window); the gate itself is scripts/design-gate.sh, which renders
# offscreen.
set -euo pipefail
cd "$(dirname "$0")/.."
scene=${1:?scene}; frame=${2:?frame slug}; appearance=${3:-light}
ref="docs/design/frames/$frame.png"
[ -f "$ref" ] || { echo "no reference $ref" >&2; exit 2; }
out=target/design-diff; mkdir -p "$out"
unset RUSTUP_TOOLCHAIN RUSTUP_TOOLCHAIN_SOURCE
cargo build -q -p fini-app --release
support=$(mktemp -d)
FINI_SUPPORT_DIR="$support" FINI_CAPTURE="$PWD/$out/$frame.app.png" FINI_SCENE="$scene" FINI_APPEARANCE="$appearance" \
  ./target/release/fini-app 2>&1 | grep -E 'fini: (captured|capture failed)' || true
rm -rf "$support"
python3 - "$ref" "$out/$frame.app.png" "$out/$frame.side.png" "$frame" <<'PY'
import sys
from PIL import Image, ImageChops, ImageDraw
ref, app, side, name = sys.argv[1:]
r = Image.open(ref).convert("RGB")
a = Image.open(app).convert("RGB")
a = a.resize(r.size, Image.LANCZOS)          # Retina capture (2x) down to the frame's 1x
d = ImageChops.difference(r, a).convert("L")
hist = d.histogram(); n = r.size[0] * r.size[1]
mean = sum(i * c for i, c in enumerate(hist)) / n
changed = sum(c for i, c in enumerate(hist) if i > 24) / n * 100
w, h = r.size
s = Image.new("RGB", (w * 2 + 20, h + 30), "white")
s.paste(r, (0, 30)); s.paste(a, (w + 20, 30))
g = ImageDraw.Draw(s); g.text((8, 8), "DESIGN", fill="black"); g.text((w + 28, 8), "APP", fill="black")
s.save(side)
print(f"DESIGN-DIFF frame={name} size={w}x{h} mean_abs_diff={mean:.1f} changed_px={changed:.1f}%")
PY
