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
# REQ-KEY-32. Mechanical checks of the other spec files against 09:
#  A. every backticked `riffle.*` command id in docs/spec/*.md is a command in
#     09's binding table or in its registry of unbound commands (file names such
#     as `riffle.db` are not command ids);
#  R. every registry row has no key, is not also in the binding table, names the
#     files the id is actually used in, and is used by at least one other file;
#  B. every table in 11 with a Command column: each key 11 shows for a command
#     (⌘ shortcut and Key cells) is a macOS binding of that same command in 09;
#     a `system` item's key is in 09's Kept or reserved macOS lists; and in the
#     menu-bar tables (those with a ⌘ shortcut column) a blank cell means 09 has
#     no binding of that kind for the command (modifier vs single key / chord).
# RESULT=PASS when unknown_ids=0, registry_errors=0 and menu_mismatch=0.

FILE_EXT = {"db", "json", "toml", "md", "log", "plist", "sqlite", "app", "txt"}
GLYPH_MODS = {"⌘": "cmd", "⌥": "alt", "⇧": "shift", "⌃": "ctrl"}
GLYPH_KEYS = {"⏎": "enter", "⌫": "delete", "⌦": "delete", "→": "right", "←": "left", "↑": "up",
              "↓": "down", "+": "=", "−": "-", "esc": "escape", "space": "space", "tab": "tab",
              "enter": "enter", "return": "enter"}
ID_RE = re.compile(r"`(riffle\.[a-z0-9_]+(?:\.[a-z0-9_]+)*)`")


def glyph_stroke(tok):
    """'⇧⌘D' -> ['shift-cmd-d'], '⌘1–⌘9' -> nine strokes, 'G I' -> ['g i']."""
    tok = tok.strip().strip("`").strip()
    if not tok:
        return []
    m = re.fullmatch(r"(\W*)(\d)\s*[–-]\s*\1?(\d)", tok)
    if m:
        return [x for d in range(int(m.group(2)), int(m.group(3)) + 1) for x in glyph_stroke(m.group(1) + str(d))]
    strokes = []
    for part in tok.split():
        mods, rest = [], part
        while rest and rest[0] in GLYPH_MODS:
            mods.append(GLYPH_MODS[rest[0]])
            rest = rest[1:]
        if not rest:
            return []
        key = GLYPH_KEYS.get(rest.lower(), rest.lower())
        if len(key) > 1 and key not in GLYPH_KEYS.values() and not re.fullmatch(r"f\d+|pageup|pagedown|home|end", key):
            return []  # prose, not a key
        strokes.append(norm_stroke("-".join(mods + [key])))
    return [" ".join(strokes)]


def split_alts(cell):
    """Split a cell into its alternatives: 'R / A / F', 'Y, N' (never inside '⌘/' or '⌘,')."""
    return [a.strip() for a in re.split(r"\s+/\s+|,\s+", cell.strip())] if cell.strip() else []


def cell_keys(cell):
    """Keys in one alternative: backticked keys, or bare glyph shortcuts; 'X … Y' is a digit range."""
    cell = cell.strip()
    rng = re.fullmatch(r"`?(.*?)(\d)`?\s*…\s*`?(.*?)(\d)`?", cell)
    if rng and rng.group(1) == rng.group(3):
        return [k for d in range(int(rng.group(2)), int(rng.group(4)) + 1) for k in glyph_stroke(rng.group(1) + str(d))]
    toks = re.findall(r"`([^`]+)`", cell)
    if not toks and cell and cell[0] in GLYPH_MODS:
        toks = [cell]
    out = []
    for t in toks:
        out += glyph_stroke(t)
    return out


def is_modifier(stroke):
    mods, _ = mods_of(stroke.split(" ")[0])
    return bool(mods & {"cmd", "ctrl", "alt"})


def crossref(path, text, args):
    spec_dir = os.path.dirname(os.path.abspath(path))
    me = os.path.basename(path)
    bound = {}  # command -> set of normalised macOS keystrokes
    for r in block(text, "keymap"):
        cmd, mac = unquote(r[1]), unquote(r[3])
        bound.setdefault(cmd, set())
        if mac != "—":
            bound[cmd].update(norm(k) for k in expand(mac))
    system = set()
    for name in ("kept-mac", "reserved-mac"):
        for r in block(text, name):
            system.update(norm(k) for k in expand(unquote(r[0])))

    # A. command ids, and where each is used
    used = {}
    for f in sorted(glob.glob(os.path.join(spec_dir, "*.md"))):
        base = os.path.basename(f)
        for cid in ID_RE.findall(open(f, encoding="utf-8").read()):
            if cid.rsplit(".", 1)[-1] in FILE_EXT:
                continue
            used.setdefault(cid, set()).add(base[:2])

    # R. registry of unbound commands
    registry, reg_err = {}, []
    for r in block(text, "registry"):
        cid = unquote(r[0])
        registry[cid] = r
        if r[3].strip():
            reg_err.append("registry %s has a key %r" % (cid, r[3]))
        if cid in bound:
            reg_err.append("registry %s is also in the binding table" % cid)
        claimed = set(re.findall(r"\b(\d\d)\b", r[2]))
        actual = used.get(cid, set()) - {me[:2]}
        if not actual:
            reg_err.append("registry %s is used by no other spec file" % cid)
        elif claimed != actual:
            reg_err.append("registry %s Appears in %s, used in %s" % (cid, ",".join(sorted(claimed)), ",".join(sorted(actual))))
    unknown = sorted("%s %s" % (",".join(sorted(fs)), cid) for cid, fs in used.items()
                     if cid not in bound and cid not in registry)

    # B. 11's tables with a Command column
    mtext = open(os.path.join(spec_dir, "11-menus.md"), encoding="utf-8").read()
    head, menu, mismatch, checked, rows_seen = None, None, [], 0, 0
    shown, menu_cmds = {}, {}  # command -> keys 11 shows for it; command -> first menu-bar row
    for line in mtext.splitlines():
        h = re.match(r"#+ (.+)", line)
        if h:
            menu, head = h.group(1).strip(), None
            continue
        if not line.startswith("|"):
            head = None
            continue
        cells = [c.strip() for c in line.strip().strip("|").split("|")]
        if head is None:
            head = cells
            continue
        if set(line) <= set("|-: ") or "Command" not in head:
            continue
        row = dict(zip(head, cells))
        item = row.get("Item", cells[0])
        if item in ("—", ""):
            continue
        ccell = row["Command"]
        cmds = re.findall(r"`([^`]+)`", ccell)
        if not cmds:
            continue
        # `riffle.reply` / `reply_all` / `forward`: later names share the first's namespace
        ns = cmds[0].rsplit(".", 1)[0] + "." if "." in cmds[0] else ""
        cmds = [c if ("." in c or c == "system") else ns + c for c in cmds]
        daggers = ["†" in part for part in re.split(r",\s+|\s+/\s+", ccell) if "`" in part]
        rows_seen += 1

        def targets(c):
            if c.endswith(".*"):
                return [b for b in bound if b.startswith(c[:-1])]
            return [c] if c in bound else []

        def keys_for(colname):
            cell = row.get(colname, "")
            alts = split_alts(cell)
            if len(cmds) > 1 and len(alts) == len(cmds):  # positional: one alternative per command
                return [(cmds[i], cell_keys(a)) for i, a in enumerate(alts)]
            ks = [k for a in alts for k in cell_keys(a)] if len(cmds) > 1 else cell_keys(cell)
            return [(None, ks)]

        for colname in ("⌘ shortcut", "Key"):
            for c, ks in keys_for(colname):
                pool = [c] if c else cmds
                for k in ks:
                    checked += 1
                    where = "%s › %s (`%s`)" % (menu, item, c or " ".join(cmds))
                    if pool == ["system"]:
                        if k not in system:
                            mismatch.append("%s shows %s; not a Kept or reserved system key in 09" % (where, k))
                        continue
                    hit = [b for x in pool for b in targets(x) if k in bound[b]]
                    if hit:
                        for b in hit:
                            shown.setdefault(b, set()).add(k)
                        continue
                    have = sorted({kk for x in pool for b in targets(x) for kk in bound[b]})
                    if not have or (len(pool) == 1 and daggers and daggers[cmds.index(pool[0])]):
                        mismatch.append("%s shows %s; 09 gives the command no key" % (where, k))
                    else:
                        mismatch.append("%s shows %s; 09 binds %s" % (where, k, " ".join(have)))
        if "⌘ shortcut" in head:
            for c in cmds:
                if c in bound:
                    menu_cmds.setdefault(c, "%s › %s" % (menu, item))
    # a blank cell means 09 has no binding of that kind: each kind 09 binds must be shown somewhere
    for c, where in sorted(menu_cmds.items()):
        got = shown.get(c, set())
        for kind, sel in (("⌘ shortcut", True), ("Key", False)):
            have = sorted(k for k in bound[c] if is_modifier(k) == sel)
            if have and not (set(have) & got):
                mismatch.append("%s (`%s`) shows no %s; 09 binds %s" % (where, c, kind, " ".join(have)))

    for u in unknown:
        print("  unknown id %s" % u)
    for e in reg_err:
        print("  %s" % e)
    for m in mismatch:
        print("  menu mismatch %s" % m)
    ok = not unknown and not reg_err and not mismatch and checked > 0
    summary = ("CROSSREF ids=%d unknown_ids=%d registry=%d registry_errors=%d menu_rows=%d menu_keys=%d "
               "menu_mismatch=%d RESULT=%s" % (len(used), len(unknown), len(registry), len(reg_err), rows_seen,
                                              checked, len(mismatch), "PASS" if ok else "FAIL"))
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
