#!/usr/bin/env bash
# Riffle spec gate. Prints per-area lines, then ONE summary line:
#   SPEC-CHECK files=X/16 reqs=N dup_ids=0 missing_acceptance=0 todo=0 reviews_pass=X/16 open_findings=0 manifest=X RESULT=PASS|FAIL
# Also writes the expanded design manifest to ~/Documents/email-client-manifest.txt for pen-check.
# Do not edit: its checksum is the /goal guard.
set -u
cd "$(dirname "$0")/.." || exit 2
SPEC=docs/spec; REV=docs/reviews; MIN=8
AREAS="01-user-and-principles:USR 02-accounts-providers:PRV 03-inbox-triage:TRI 04-reading-rendering:RDR 05-compose:CMP 06-attachments:ATT 07-search:SRC 08-agents-mcp:AGT 09-keyboard-commands:KEY 10-window-layout:WIN 11-menus:MNU 12-settings:SET 13-appearance:APP 14-platform-architecture:PLT 15-security-privacy:SEC 16-roadmap:MAP"
files=0; reqs=0; miss_acc=0; todo=0; rpass=0; open=0; fail=0
for a in $AREAS; do
  f="${a%%:*}"; p="${a##*:}"; path="$SPEC/$f.md"; r="$REV/$f.md"
  if [ ! -f "$path" ]; then echo "AREA $f MISSING"; fail=1; continue; fi
  files=$((files+1))
  n=$(grep -cE "^- \*\*REQ-$p-[0-9]+\*\*" "$path")
  acc=$(grep -cE "^  Acceptance: .{10,}" "$path")
  t=$(grep -ciE "\bTODO\b|\bTBD\b|FIXME|\?\?\?" "$path")
  reqs=$((reqs+n)); todo=$((todo+t))
  ma=$(( n > acc ? n-acc : 0 )); miss_acc=$((miss_acc+ma))
  rv="none"
  if [ -f "$r" ]; then
    o=$(grep -cE "^- Status: open" "$r"); open=$((open+o))
    if grep -qE "^Reviewer-session: [0-9a-f-]{36}" "$r" && grep -qE "^Verdict: PASS\s*$" "$r" && [ "$o" -eq 0 ]; then rv="PASS"; rpass=$((rpass+1)); else rv="open=$o"; fi
  fi
  [ "$n" -lt "$MIN" ] && fail=1
  echo "AREA $f reqs=$n acceptance=$acc todo=$t review=$rv"
done
dup=$(cat $SPEC/[0-9][0-9]-*.md 2>/dev/null | grep -oE "^- \*\*REQ-[A-Z]+-[0-9]+\*\*" | sort | uniq -d | wc -l | tr -d ' ')
# Expand manifest: "(L+D)" -> two frames.
man="$HOME/Documents/email-client-manifest.txt"
grep -E "^- " $SPEC/design-manifest.md | sed 's/^- //' | while IFS= read -r line; do
  if [[ "$line" == *"(L+D)"* ]]; then b="${line% (L+D)}"; echo "$b — Light"; echo "$b — Dark"; else echo "$line"; fi
done > "$man"
mcount=$(wc -l < "$man" | tr -d ' ')
[ "$files" -eq 16 ] && [ "$dup" -eq 0 ] && [ "$miss_acc" -eq 0 ] && [ "$todo" -eq 0 ] && [ "$rpass" -eq 16 ] && [ "$open" -eq 0 ] && [ "$fail" -eq 0 ] && res=PASS || res=FAIL
echo "SPEC-CHECK files=$files/16 reqs=$reqs dup_ids=$dup missing_acceptance=$miss_acc todo=$todo reviews_pass=$rpass/16 open_findings=$open manifest=$mcount RESULT=$res"
