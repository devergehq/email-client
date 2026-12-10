#!/usr/bin/env python3
"""Riffle keymap check (docs/spec/09-keyboard-commands.md, REQ-KEY-02/03/04/05/17/20).

Parses the marked blocks in 09 and checks, for both presets and both platforms:
collisions, undeclared shadows, chord-prefix conflicts, unmodified keys reachable
from text contexts, reserved shortcuts, Kept shortcuts, the Windows mechanical
rule, the preset diff, and Send modifiers.

Usage: keymap-check.py <09-file> [--write] [--fixture] [--crossref]
  --write    replace the check-summary block (or, with --crossref, the
             crossref-summary block) in the file with this run's output
  --fixture  print the resolved default keymap as JSON (REQ-KEY-02 fixture)
  --crossref REQ-KEY-32: check the other spec files against 09 instead
             (command ids in docs/spec/*.md, keys in 11's menu tables)
"""
import glob
import json
import os
import re
import sys

MODS = ["ctrl", "alt", "shift", "cmd", "win"]
SEND_CMDS = {"riffle.send", "riffle.send_and_done", "riffle.send_later"}
# Contexts from which no Send command may be reachable, even through fallback
# (D34, REQ-CMP-35, REQ-KEY-29, REQ-KEY-33): the Agent Drafts queue and its editor.
NO_SEND_CTX = ("AgentDrafts", "AgentDraftEdit")


def block(text, name):
    m = re.search(r"<!-- %s:begin -->(.*?)<!-- %s:end -->" % (name, name), text, re.S)
    if not m:
        sys.exit("missing block: " + name)
    rows = []
    for line in m.group(1).splitlines():
        line = line.strip()
        if not line.startswith("|") or set(line) <= set("|-: "):
            continue
        cells = [c.strip() for c in line.strip("|").split("|")]
        rows.append(cells)
    return rows[1:]  # drop header


def unquote(s):
    s = s.strip()
    if s.startswith("``") and s.endswith("``"):
        return s[2:-2].strip()
    return s.strip("`").strip()


def cmds_in(cell):
    return set(re.findall(r"`([a-z_.]+)`", cell))


def norm_stroke(s):
    s = s.strip().lower()
    if s.endswith("--"):
        key, mods = "-", [m for m in s[:-2].split("-") if m]
    elif s == "-":
        key, mods = "-", []
    else:
        parts = s.split("-")
        key, mods = parts[-1], parts[:-1]
    for m in mods:
        if m not in MODS:
            raise ValueError("bad modifier %r in %r" % (m, s))
    mods = sorted(set(mods), key=MODS.index)
    return "-".join(mods + [key])


def norm(ks):
    return " ".join(norm_stroke(p) for p in ks.split(" ") if p)


RANGE = re.compile(r"\[(.)-(.)\]")


def expand(ks):
    m = RANGE.search(ks)
    if not m:
        return [ks]
    lo, hi = ord(m.group(1)), ord(m.group(2))
    return [ks[: m.start()] + chr(c) + ks[m.end():] for c in range(lo, hi + 1)]


def mods_of(stroke):
    parts = stroke.split("-")
    if stroke.endswith("--"):
        return set(p for p in stroke[:-2].split("-") if p), "-"
    return set(parts[:-1]), parts[-1]


def mechanical(mac):
    if mac == "—":
        return "—"
    out = []
    for st in mac.split(" "):
        mods, key = mods_of(st)
        wm = set()
        for m in mods:
            wm.add({"cmd": "ctrl", "alt": "alt", "shift": "shift", "ctrl": "ctrl"}[m])
        if "cmd" in mods and "ctrl" in mods:
            wm.add("ctrl#")  # ctrl-cmd has no mechanical form
        out.append(norm_stroke("-".join(sorted(wm - {"ctrl#"}, key=MODS.index) + [key])) + ("#" if "ctrl#" in wm else ""))
    return " ".join(out)


def is_printable_unmodified(ks):
    first = ks.split(" ")[0]
    mods, key = mods_of(first)
    if mods & {"cmd", "ctrl", "alt"}:
        return False
    return len(key) == 1 or key == "space"


# ---------------------------------------------------------------- --crossref
# REQ-KEY-32. Two checks, both mechanical:
#  A. every backticked `riffle.*` command id in docs/spec/*.md is a command in
#     09's binding table (file names such as `riffle.db` are not command ids);
#  B. every key in a menu table of 11 (tables headed "| Item | ⌘ shortcut | Key |")
#     resolves, on macOS, to a 09 binding whose action names the same thing as
#     the menu item (shared title word), or is a Kept/reserved system shortcut
#     with that meaning. A mismatch is "listed" when the item's title appears in
#     09's "### 11-menus.md" change list, and "unlisted" otherwise.
# RESULT=PASS when unknown_ids=0 and menu_mismatch_unlisted=0.

FILE_EXT = {"db", "json", "toml", "md", "log", "plist", "sqlite", "app", "txt"}
GLYPH_MODS = {"⌘": "cmd", "⌥": "alt", "⇧": "shift", "⌃": "ctrl"}
GLYPH_KEYS = {"⏎": "enter", "⌫": "delete", "→": "right", "←": "left", "↑": "up", "↓": "down",
              "+": "=", "−": "-", "esc": "escape", "space": "space", "tab": "tab"}
STOP = {"the", "a", "an", "to", "of", "in", "for", "as", "and", "or", "with", "from", "this",
        "riffle", "all", "message", "messages", "each", "is", "it", "menu", "n", "thread"}
# Menu words that name the same action as a different 09 word.
SYNONYM = {"top": "first", "bottom": "last", "delete": "trash"}


def glyph_stroke(tok):
    """'⇧⌘D' -> 'cmd-shift-d', '⌃1–⌃9' -> list of 9, 'G I' -> 'g i'."""
    tok = tok.strip().strip("`").strip()
    if not tok:
        return []
    m = re.fullmatch(r"(\W*)(\d)[–-]\1?(\d)", tok)
    if m:
        return [x for d in range(int(m.group(2)), int(m.group(3)) + 1) for x in glyph_stroke(m.group(1) + str(d))]
    strokes = []
    for part in tok.split(" "):
        mods, rest = [], part
        while rest and rest[0] in GLYPH_MODS:
            mods.append(GLYPH_MODS[rest[0]])
            rest = rest[1:]
        if not rest:
            return []
        key = GLYPH_KEYS.get(rest.lower(), rest.lower())
        strokes.append(norm_stroke("-".join(mods + [key])))
    return [" ".join(strokes)]


def words(s):
    s = re.sub(r"\*\\?<.*?\\?>\*|[…()]", " ", s.lower())
    out = set()
    for w in re.findall(r"[a-z]+", s):
        if w in STOP:
            continue
        for suf in ("ies", "s"):
            if w.endswith(suf) and len(w) > 3:
                w = w[: -len(suf)] + ("y" if suf == "ies" else "")
                break
        out.add(SYNONYM.get(w, w))
    return out


def crossref(path, text, args):
    spec_dir = os.path.dirname(os.path.abspath(path))
    km = block(text, "keymap")
    by_mac = {}
    cmds = set()
    for r in km:
        cmd, action, mac = unquote(r[1]), r[2], unquote(r[3])
        cmds.add(cmd)
        if mac == "—":
            continue
        for k in expand(mac):
            by_mac.setdefault(norm(k), []).append((r[0], cmd, action))
    system = {}
    for name in ("kept-mac", "reserved-mac"):
        for r in block(text, name):
            for k in expand(unquote(r[0])):
                system.setdefault(norm(k), []).append(("system", "", r[1]))

    # A. command ids
    unknown, ids = [], set()
    for f in sorted(glob.glob(os.path.join(spec_dir, "*.md"))):
        for cid in re.findall(r"`(riffle\.[a-z0-9_]+(?:\.[a-z0-9_]+)*)`", open(f, encoding="utf-8").read()):
            if cid.rsplit(".", 1)[-1] in FILE_EXT:
                continue
            ids.add(cid)
            if cid not in cmds:
                unknown.append("%s %s" % (os.path.basename(f), cid))

    # B. 11's menu tables
    mpath = os.path.join(spec_dir, "11-menus.md")
    mtext = open(mpath, encoding="utf-8").read()
    cl = re.search(r"### 11-menus\.md\n(.*?)(?=\n### |\n## )", text, re.S)
    change_words = words(cl.group(1)) if cl else set()
    rows, menu = [], None
    for line in mtext.splitlines():
        h = re.match(r"## (.+)", line)
        if h:
            menu = h.group(1).strip()
        if line.startswith("| Item | ⌘ shortcut | Key |"):
            in_tab = True
            continue
        if not line.startswith("|"):
            in_tab = False
            continue
        if not locals().get("in_tab") or set(line) <= set("|-: "):
            continue
        cells = [c.strip() for c in line.strip("|").split("|")]
        if len(cells) < 3 or cells[0] in ("—", ""):
            continue
        item, sc, key = cells[0], cells[1], cells[2]
        keys = []
        for cell in (sc, key):
            hint = "AgentDrafts" if "in Agent Drafts" in cell else None
            # backticked keys, or a bare glyph shortcut such as ⇧⌘D (never prose like "system")
            bare = [cell] if cell and cell[0] in GLYPH_MODS else []
            for tok in re.findall(r"`([^`]+)`", cell) or bare:
                for alt in tok.split(" / "):
                    keys += [(k, hint) for k in glyph_stroke(alt)]
        for k, hint in keys:
            rows.append((menu, item, k, hint))
    checked, mismatch = 0, []
    for menu, item, k, hint in rows:
        checked += 1
        iw = words(item.split("▸")[-1]) or words(item)
        cands = [c for c in by_mac.get(k, []) if not hint or c[0] == hint] + system.get(k, [])
        if any(iw & (words(a) | words(c.replace(".", " ").replace("_", " "))) for _, c, a in cands):
            continue
        got = ", ".join(sorted({c or a for _, c, a in cands})) or "nothing"
        title = words(re.split(r" / |▸", item)[0])
        listed = bool(title) and title <= change_words
        mismatch.append((listed, "%s › %s `%s` -> 09: %s" % (menu, item, k, got)))
    unl = [m for l, m in mismatch if not l]
    lst = [m for l, m in mismatch if l]
    for u in unknown:
        print("  unknown id %s" % u)
    for m in unl:
        print("  menu mismatch (unlisted) %s" % m)
    for m in lst:
        print("  menu mismatch (listed) %s" % m)
    ok = not unknown and not unl
    summary = ("CROSSREF ids=%d unknown_ids=%d menu_keys=%d menu_mismatch=%d listed=%d unlisted=%d RESULT=%s"
               % (len(ids), len(unknown), checked, len(mismatch), len(lst), len(unl), "PASS" if ok else "FAIL"))
    print(summary)
    if "--write" in args:
        new = re.sub(r"(<!-- crossref-summary:begin -->\n```\n).*?(\n```\n<!-- crossref-summary:end -->)",
                     lambda m: m.group(1) + summary + m.group(2), text, flags=re.S)
        open(path, "w", encoding="utf-8").write(new)
    return 0 if ok else 1


def main():
    args = sys.argv[1:]
    path = args[0]
    text = open(path, encoding="utf-8").read()
    if "--crossref" in args:
        return crossref(path, text, args)

    ctx_rows = block(text, "contexts")
    parent = {}
    textctx = set()
    for r in ctx_rows:
        c = unquote(r[0])
        parent[c] = None if r[1] in ("—", "") else unquote(r[1])
        if r[2] == "yes":
            textctx.add(c)

    km_rows = block(text, "keymap")
    # bindings[plat][ctx][key] = list of commands
    base = {"mac": {}, "win": {}}
    exceptions = 0
    mech_mismatch = []
    send_bad = []
    for r in km_rows:
        ctx, cmd, _action, mac, win, rule = r[0], unquote(r[1]), r[2], unquote(r[3]), unquote(r[4]), r[5]
        if ctx not in parent:
            sys.exit("unknown context %r" % ctx)
        macs = expand(mac) if mac != "—" else []
        wins = expand(win) if win != "—" else []
        mech = [mechanical(norm(m)) for m in macs] or ["—"]
        actual = [norm(w) for w in wins] or ["—"]
        if rule == "=":
            if mech != actual:
                mech_mismatch.append((ctx, cmd, mac, win))
        elif rule == "×":
            exceptions += 1
            if mech == actual:
                mech_mismatch.append((ctx, cmd, mac, win, "marked × but mechanical"))
        else:
            sys.exit("bad W rule %r" % rule)
        for plat, keys in (("mac", macs), ("win", wins)):
            for k in keys:
                nk = norm(k)
                base[plat].setdefault(ctx, {}).setdefault(nk, []).append(cmd)
                if cmd in SEND_CMDS:
                    mods, _ = mods_of(nk.split(" ")[0])
                    need = "cmd" if plat == "mac" else "ctrl"
                    if need not in mods:
                        send_bad.append((plat, ctx, nk, cmd))

    shadows = set()
    for r in block(text, "shadows"):
        plats = ["mac", "win"] if r[2] == "both" else (["mac"] if r[2] == "macOS" else ["win"])
        for p in plats:
            shadows.add((r[0], norm(unquote(r[1])), p, unquote(r[3])))

    presets = {"riffle": {}, "superhuman": {}}
    for r in block(text, "presets"):
        ctx, key = r[0], norm(unquote(r[1]))
        for name, cell in (("riffle", r[2]), ("superhuman", r[3])):
            cs = cmds_in(cell)
            presets[name][(ctx, key)] = next(iter(cs)) if cs else None

    def reserved(name):
        out = []
        for r in block(text, name):
            out.append(unquote(r[0]))
        return out

    res_mac = [norm(k) for p in reserved("reserved-mac") for k in expand(p)]
    res_win_rows = reserved("reserved-win")

    def kept(name):
        out = {}
        for r in block(text, name):
            for k in expand(unquote(r[0])):
                out[norm(k)] = cmds_in(r[2])
        return out

    kept_mac, kept_win = kept("kept-mac"), kept("kept-win")

    def apply_preset(plat, preset):
        b = {c: {k: list(v) for k, v in m.items()} for c, m in base[plat].items()}
        for (ctx, key), cmd in presets[preset].items():
            # preset table keys are unmodified letters; identical on both platforms
            m = b.setdefault(ctx, {})
            m.pop(key, None)
            if cmd:
                m[key] = [cmd]
        return b

    def chain(ctx):
        out = []
        while ctx:
            out.append(ctx)
            ctx = parent[ctx]
        return out

    def resolve(b, ctx, key):
        for c in chain(ctx):
            if key in b.get(c, {}):
                return c, b[c][key][0]
        return None, None

    def win_reserved(k):
        first = k.split(" ")[0]
        mods, key = mods_of(first)
        hits = []
        for pat in res_win_rows:
            if pat.endswith("-*"):
                pm = set(pat[:-2].split("-"))
                if pm <= mods:
                    hits.append(pat)
                continue
            for e in expand(pat):
                if norm(e) == first:
                    hits.append(pat)
        if "win" in mods:
            hits.append("win-*")
        return hits

    report = {}
    total = {"collisions": 0, "undeclared_shadows": 0, "chord_conflicts": 0, "text_leaks": 0,
             "reserved_hits": 0, "kept_violations": 0}
    details = []
    counts = {}
    send_reachable = []
    for plat in ("mac", "win"):
        for preset in ("riffle", "superhuman"):
            b = apply_preset(plat, preset)
            tag = "%s/%s" % (plat, preset)
            counts[tag] = sum(len(v) for v in b.values())
            for ctx, m in b.items():
                for key, cmds in m.items():
                    if len(set(cmds)) > 1:
                        total["collisions"] += 1
                        details.append("%s collision %s %s %s" % (tag, ctx, key, cmds))
                    # shadow
                    for anc in chain(ctx)[1:]:
                        if key in b.get(anc, {}):
                            pc = b[anc][key][0]
                            if pc != cmds[0] and (ctx, key, plat, cmds[0]) not in shadows:
                                total["undeclared_shadows"] += 1
                                details.append("%s shadow %s %s %s over %s.%s" % (tag, ctx, key, cmds[0], anc, pc))
                            break
                    # reserved
                    if plat == "mac":
                        if key.split(" ")[0] in res_mac or key in res_mac:
                            total["reserved_hits"] += 1
                            details.append("%s reserved %s %s" % (tag, ctx, key))
                    else:
                        h = win_reserved(key)
                        if h:
                            total["reserved_hits"] += 1
                            details.append("%s reserved %s %s (%s)" % (tag, ctx, key, h))
            for ctx in parent:
                eff = {}
                for c in reversed(chain(ctx)):
                    eff.update({k: v[0] for k, v in b.get(c, {}).items()})
                prefixes = {k.split(" ")[0] for k in eff if " " in k}
                for p in prefixes:
                    if p in eff:
                        total["chord_conflicts"] += 1
                        details.append("%s chord prefix %s also single in %s" % (tag, p, ctx))
                if ctx in textctx:
                    for k in eff:
                        if is_printable_unmodified(k):
                            total["text_leaks"] += 1
                            details.append("%s text leak %s %s" % (tag, ctx, k))
                if ctx in NO_SEND_CTX:
                    for k, c in eff.items():
                        if c in SEND_CMDS:
                            send_reachable.append((tag, ctx, k, c))
                kept_map = kept_mac if plat == "mac" else kept_win
                for k, allowed in kept_map.items():
                    _, cmd = resolve(b, ctx, k)
                    if cmd is not None and cmd not in allowed:
                        total["kept_violations"] += 1
                        details.append("%s kept %s in %s -> %s" % (tag, k, ctx, cmd))

    # preset diff (Mail context, both platforms identical for unmodified keys)
    rm, sm = apply_preset("mac", "riffle"), apply_preset("mac", "superhuman")
    diff = sorted(k for k in set(rm["Mail"]) | set(sm["Mail"]) if rm["Mail"].get(k) != sm["Mail"].get(k))
    preset_keys = sorted({k for (_, k) in presets["riffle"]})
    preset_ok = diff == preset_keys

    if "--fixture" in args:
        out = {p: {c: {k: v[0] for k, v in sorted(m.items())} for c, m in sorted(apply_preset(p, "riffle").items())}
               for p in ("mac", "win")}
        print(json.dumps(out, indent=1, ensure_ascii=False))
        return 0

    missing_ns = [c for c in NO_SEND_CTX if c not in parent]
    ok = (all(v == 0 for v in total.values()) and not mech_mismatch and not send_bad and preset_ok
          and not send_reachable and not missing_ns)
    lines = []
    lines.append("contexts=%d table_rows=%d" % (len(parent), len(km_rows)))
    for tag in sorted(counts):
        lines.append("bindings %s=%d" % (tag, counts[tag]))
    lines.append("reserved_mac=%d reserved_win_rules=%d kept_mac=%d kept_win=%d declared_overrides=%d"
                 % (len(res_mac), len(res_win_rows), len(kept_mac), len(kept_win), len(shadows)))
    lines.append("win_exceptions=%d win_mechanical_mismatch=%d" % (exceptions, len(mech_mismatch)))
    lines.append("preset_diff=%d keys %s (expected %s)" % (len(diff), " ".join(diff), " ".join(preset_keys)))
    lines.append("send_without_modifier=%d" % len(send_bad))
    lines.append("agent_draft_send_reachable=%d" % (len(send_reachable) + len(missing_ns)))
    lines.append("KEYMAP-CHECK collisions=%(collisions)d undeclared_shadows=%(undeclared_shadows)d "
                 "chord_conflicts=%(chord_conflicts)d text_leaks=%(text_leaks)d reserved_hits=%(reserved_hits)d "
                 "kept_violations=%(kept_violations)d" % total + " RESULT=%s" % ("PASS" if ok else "FAIL"))
    for d in details:
        print("  " + d)
    for m in mech_mismatch:
        print("  mechanical mismatch %s" % (m,))
    for s in send_bad:
        print("  send without modifier %s" % (s,))
    for s in send_reachable:
        print("  send reachable from agent-draft context %s" % (s,))
    for c in missing_ns:
        print("  missing context %s" % c)
    summary = "\n".join(lines)
    print(summary)
    if "--write" in args:
        new = re.sub(r"(<!-- check-summary:begin -->\n```\n).*?(\n```\n<!-- check-summary:end -->)",
                     lambda m: m.group(1) + summary + m.group(2), text, flags=re.S)
        open(path, "w", encoding="utf-8").write(new)
    return 0 if ok else 1


if __name__ == "__main__":
    sys.exit(main())
