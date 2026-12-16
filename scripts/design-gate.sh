#!/usr/bin/env bash
# Pixel gate (docs/design/PARITY.md): capture the live offline app in every
# frame listed in docs/design/parity/thresholds.json and fail when a capture
# differs from its frame by more than the stored threshold.
#
#   bash scripts/design-gate.sh            # every frame
#   bash scripts/design-gate.sh <frame>    # one frame
#
# Thresholds only go down as the app converges on the design. Raising one is
# a change to thresholds.json, which the PR template flags for review.
set -euo pipefail
cd "$(dirname "$0")/.."
only=${1:-}
python3 -c 'import PIL' 2>/dev/null || { echo "design-gate: needs Pillow (pip3 install pillow)" >&2; exit 2; }
frames=$(python3 - "$only" <<'PY'
import json, sys
t = json.load(open("docs/design/parity/thresholds.json"))
for f, v in t.items():
    if f.startswith("_") or (sys.argv[1] and f != sys.argv[1]):
        continue
    print(f, v["scene"], v["appearance"], v["max_mean_abs_diff"], v["max_changed_px"])
PY
)
[ -n "$frames" ] || { echo "design-gate: no frame ${only:-in thresholds.json}" >&2; exit 2; }
fail=0
while read -r frame scene appearance max_mean max_changed; do
  line=$(bash scripts/design-diff.sh "$scene" "$frame" "$appearance" | grep '^DESIGN-DIFF' || true)
  if [ -z "$line" ] || [ ! -s "target/design-diff/$frame.app.png" ]; then
    echo "DESIGN-GATE frame=$frame FAIL: no capture (screen capture unavailable?)"
    fail=1; continue
  fi
  mean=$(sed -E 's/.*mean_abs_diff=([0-9.]+).*/\1/' <<<"$line")
  changed=$(sed -E 's/.*changed_px=([0-9.]+)%.*/\1/' <<<"$line")
  if python3 -c "import sys; sys.exit(0 if $mean <= $max_mean and $changed <= $max_changed else 1)"; then
    echo "DESIGN-GATE frame=$frame PASS mean_abs_diff=$mean (max $max_mean) changed_px=$changed% (max $max_changed%)"
  else
    echo "DESIGN-GATE frame=$frame FAIL mean_abs_diff=$mean (max $max_mean) changed_px=$changed% (max $max_changed%)"
    fail=1
  fi
done <<<"$frames"
exit $fail
