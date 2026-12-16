#!/usr/bin/env python3
"""Build the design-parity manifests (docs/design/PARITY.md).

  python3 scripts/parity-manifest.py            # every map in docs/design/parity/maps
  python3 scripts/parity-manifest.py --check    # exit 1 when a manifest is stale
  python3 scripts/parity-manifest.py --import F # write docs/design/tree/<frame>.nodes.json
                                                # from scripts/parity-dump.js's output

Inputs, per frame:
  docs/design/tree/<frame>.nodes.json      every node of the .pen frame (pencil dump):
                                           path, name, type, x/y/w/h relative to the frame,
                                           and for text fontSize, fontWeight, fill.
  docs/design/parity/maps/<frame>.map.json the frame's scene, size and appearance, and
                                           which design nodes the gate checks: node name
                                           (or a " / "-separated path suffix when the name
                                           repeats) -> app debug selector, edges to check.
  docs/design/tree/variables.json          the .pen colour variables, light and dark.
Output:
  docs/design/parity/frames/<frame>.json   the manifest the gpui parity test reads.
"""
import json, os, sys

ROOT = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..")
D = lambda *p: os.path.join(ROOT, "docs", "design", *p)
WEIGHTS = {"normal": 400, "regular": 400, "medium": 500, "semibold": 600, "bold": 700}


def weight(w):
    if w is None:
        return 400
    w = str(w).lower()
    return WEIGHTS.get(w) or int(w)


def colour(fill, variables, mode):
    if not isinstance(fill, str):
        return None, None
    if not fill.startswith("$"):
        return None, fill.upper()
    var = variables.get(fill[1:])
    if not var:
        return fill[1:], None
    vals = var["value"]
    if isinstance(vals, str):
        return fill[1:], vals.upper()
    for v in vals:
        if v.get("theme", {}).get("mode") == mode:
            return fill[1:], v["value"].upper()
    return fill[1:], vals[0]["value"].upper()


def role(n):
    return {"text": "text", "icon": "icon", "ellipse": "shape", "rectangle": "shape"}.get(n["type"], "region")


def find(nodes, key):
    hits = [n for n in nodes if n["name"] == key and not n.get("hidden")]
    if len(hits) == 1:
        return hits[0]
    hits = [n for n in nodes if (n["path"] == key or n["path"].endswith(" / " + key)) and not n.get("hidden")]
    if len(hits) == 1:
        return hits[0]
    raise SystemExit(f"design node '{key}': {len(hits)} matches; use a longer path suffix")


def load_map(name):
    m = json.load(open(D("parity", "maps", name)))
    if "extends" in m:
        base = load_map(m["extends"])
        base_nodes = base.get("nodes", {})
        base.update({k: v for k, v in m.items() if k != "nodes"})
        base["nodes"] = {**base_nodes, **m.get("nodes", {})}
        for k in m.get("drop", []):
            base["nodes"].pop(k, None)
        m = base
    return m


def build(map_name):
    m = load_map(map_name)
    frame = map_name[: -len(".map.json")]
    tree = json.load(open(D("tree", f"{frame}.nodes.json")))
    variables = json.load(open(D("tree", "variables.json")))["variables"]
    mode = m["appearance"]
    out = []
    for key, spec in m["nodes"].items():
        if isinstance(spec, str):
            spec = {"selector": spec}
        n = find(tree["nodes"], key)
        r = role(n)
        entry = {
            "name": key,
            "path": n["path"],
            "role": spec.get("role", r),
            "bounds": [n["x"], n["y"], n["w"], n["h"]],
            "selector": spec["selector"],
            "check": spec.get("check", "xyh" if r == "text" else "xywh"),
        }
        if n["type"] == "text":
            token, hexv = colour(n.get("fill"), variables, mode)
            entry["text"] = {"content": n.get("content", ""), "size": n.get("fontSize"), "weight": weight(n.get("fontWeight")), "colour_token": token, "colour": hexv}
            entry["check_text"] = spec.get("check_text", "size,weight,colour")
        out.append(entry)
    return {
        "frame": frame,
        "pen_id": tree["pen_id"],
        "scene": m["scene"],
        "appearance": mode,
        "window": m.get("window", "main"),
        "size": m["size"],
        "generated_by": "scripts/parity-manifest.py",
        "nodes": out,
    }


def main():
    if "--import" in sys.argv:
        src = open(sys.argv[sys.argv.index("--import") + 1]).read().splitlines()
        for k, line in enumerate(src):
            if line.startswith("@@FRAME "):
                _, slug, pen_id, _n = line.split(" ", 3)
                nodes = json.loads(src[k + 1])
                with open(D("tree", f"{slug}.nodes.json"), "w") as f:
                    json.dump({"frame": slug, "pen_id": pen_id, "nodes": nodes}, f, indent=1, ensure_ascii=False)
                    f.write("\n")
                print(f"imported {slug} ({len(nodes)} nodes)")
            elif line.startswith("@@VARIABLES"):
                with open(D("tree", "variables.json"), "w") as f:
                    f.write(json.dumps(json.loads(src[k + 1]), separators=(",", ":"), ensure_ascii=False))
                print("imported variables")
        return
    check = "--check" in sys.argv
    stale = []
    for name in sorted(os.listdir(D("parity", "maps"))):
        if not name.endswith(".map.json"):
            continue
        man = build(name)
        path = D("parity", "frames", f"{man['frame']}.json")
        text = json.dumps(man, indent=1, ensure_ascii=False) + "\n"
        if check:
            if not os.path.exists(path) or open(path).read() != text:
                stale.append(path)
        else:
            open(path, "w").write(text)
            print(f"PARITY-MANIFEST {man['frame']} nodes={len(man['nodes'])}")
    if stale:
        print("stale manifests (run scripts/parity-manifest.py):", *stale, sep="\n  ")
        sys.exit(1)


if __name__ == "__main__":
    main()
