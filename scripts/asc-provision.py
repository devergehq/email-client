#!/usr/bin/env python3
"""Ensure Fini's bundle IDs and Developer ID provisioning profiles exist, and download them.

15 D1 and REQ-PLT-13/27: the app and the send helper share a Keychain access group, which
Apple grants only to code signed with a provisioning profile. This script makes those
profiles through the App Store Connect API, using the same API key that notarises the
build, so nobody has to click through the developer portal.

    asc-provision.py --out build/profiles          # create if missing, then download
    asc-provision.py --check                       # read-only: list what exists

Environment: ASC_KEY_P8 (path to the .p8 file), ASC_KEY_ID, ASC_ISSUER_ID.

Writes <out>/fini.provisionprofile and <out>/sendhelper.provisionprofile.
Standard library only, plus /usr/bin/openssl for the ES256 token signature.
"""
import argparse
import base64
import json
import os
import subprocess
import sys
import time
import urllib.error
import urllib.parse
import urllib.request

API = "https://api.appstoreconnect.apple.com/v1"
BUNDLES = [
    # (bundle identifier, App ID name, profile name, output file)
    ("au.com.deverge.fini", "Fini", "Fini Developer ID", "fini.provisionprofile"),
    ("au.com.deverge.fini.sendhelper", "Fini Send Helper", "Fini Send Helper Developer ID", "sendhelper.provisionprofile"),
]


def b64url(b: bytes) -> str:
    return base64.urlsafe_b64encode(b).rstrip(b"=").decode()


def der_to_raw(sig: bytes) -> bytes:
    """ECDSA DER (SEQUENCE{INTEGER r, INTEGER s}) to the 64-byte r||s JWS wants."""
    assert sig[0] == 0x30, "not a DER sequence"
    i = 2 if sig[1] < 0x80 else 2 + (sig[1] & 0x7F)
    out = b""
    for _ in range(2):
        assert sig[i] == 0x02, "not a DER integer"
        n = sig[i + 1]
        v = sig[i + 2 : i + 2 + n].lstrip(b"\x00")
        out += v.rjust(32, b"\x00")
        i += 2 + n
    return out


def token(key_path: str, key_id: str, issuer: str) -> str:
    now = int(time.time())
    head = b64url(json.dumps({"alg": "ES256", "kid": key_id, "typ": "JWT"}).encode())
    body = b64url(json.dumps({"iss": issuer, "iat": now, "exp": now + 1200, "aud": "appstoreconnect-v1"}).encode())
    signing_input = f"{head}.{body}".encode()
    der = subprocess.run(
        ["/usr/bin/openssl", "dgst", "-sha256", "-sign", key_path], input=signing_input, capture_output=True, check=True
    ).stdout
    return f"{head}.{body}.{b64url(der_to_raw(der))}"


class Asc:
    def __init__(self, tok: str):
        self.tok = tok

    def call(self, method: str, path: str, body=None, query=None):
        url = API + path + ("?" + urllib.parse.urlencode(query) if query else "")
        req = urllib.request.Request(url, method=method, data=json.dumps(body).encode() if body else None)
        req.add_header("Authorization", f"Bearer {self.tok}")
        req.add_header("Content-Type", "application/json")
        try:
            with urllib.request.urlopen(req, timeout=60) as r:
                raw = r.read()
                return json.loads(raw) if raw else {}
        except urllib.error.HTTPError as e:
            detail = e.read().decode(errors="replace")
            sys.exit(f"App Store Connect {method} {path} failed: HTTP {e.code}\n{detail}\n"
                     "A 403 on a POST means the key may read but not create (the Deverge team key "
                     "cannot): create the App ID or profile by hand as docs/RELEASING.md describes, "
                     "with exactly the name this script looks for, and rerun.")


def developer_id_certs(asc: Asc) -> list:
    """Every Developer ID Application certificate of the team. A profile lists the
    certificates it is valid for, and a bundle signed by an unlisted one will not launch,
    so profiles name them all: whichever one the CI .p12 holds then matches."""
    certs = asc.call("GET", "/certificates", query={"limit": "200"})["data"]
    devid = [c for c in certs if c["attributes"]["certificateType"].startswith("DEVELOPER_ID_APPLICATION")]
    if not devid:
        sys.exit("No Developer ID Application certificate found for this team")
    return devid


def bundle_id(asc: Asc, identifier: str, name: str, create: bool):
    found = asc.call("GET", "/bundleIds", query={"filter[identifier]": identifier, "limit": "200"})["data"]
    exact = [b for b in found if b["attributes"]["identifier"] == identifier]
    if exact:
        return exact[0]
    if not create:
        return None
    print(f"Creating App ID {identifier}")
    body = {"data": {"type": "bundleIds", "attributes": {"identifier": identifier, "name": name, "platform": "MAC_OS"}}}
    return asc.call("POST", "/bundleIds", body)["data"]


def profile(asc: Asc, bid: dict, certs: list, name: str, create: bool):
    want = {c["id"] for c in certs}
    # Documented filters: name and type; include=certificates fills relationships.certificates.
    found = asc.call(
        "GET",
        "/profiles",
        query={"filter[name]": name, "filter[profileType]": "MAC_APP_DIRECT", "include": "certificates,bundleId", "limit": "200"},
    )
    for p in found["data"]:
        a = p["attributes"]
        has = {c["id"] for c in p.get("relationships", {}).get("certificates", {}).get("data", [])}
        for_bundle = p.get("relationships", {}).get("bundleId", {}).get("data", {}).get("id") == bid["id"]
        if a["profileState"] == "ACTIVE" and for_bundle and want <= has:
            return p
    if not create:
        return None
    # A stale profile of the same name (expired, or missing a certificate) blocks creating
    # its replacement, because profile names are unique. These names are Fini's own.
    for p in found["data"]:
        print(f"Removing stale profile '{name}' ({p['attributes']['profileState']})")
        asc.call("DELETE", f"/profiles/{p['id']}")
    print(f"Creating Developer ID profile '{name}'")
    body = {
        "data": {
            "type": "profiles",
            "attributes": {"name": name, "profileType": "MAC_APP_DIRECT"},
            "relationships": {
                "bundleId": {"data": {"type": "bundleIds", "id": bid["id"]}},
                "certificates": {"data": [{"type": "certificates", "id": i} for i in sorted(want)]},
            },
        }
    }
    return asc.call("POST", "/profiles", body)["data"]


def main() -> None:
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("--out", help="directory for the downloaded profiles")
    ap.add_argument("--check", action="store_true", help="read-only: report what exists, create nothing")
    args = ap.parse_args()
    if not args.check and not args.out:
        ap.error("--out is required unless --check")
    try:
        key, kid, iss = os.environ["ASC_KEY_P8"], os.environ["ASC_KEY_ID"], os.environ["ASC_ISSUER_ID"]
    except KeyError as e:
        sys.exit(f"missing environment variable {e}")
    asc = Asc(token(key, kid, iss))
    certs = developer_id_certs(asc)
    for c in certs:
        a = c["attributes"]
        print(f"Developer ID certificate: {a['name']} serial {a['serialNumber']} (expires {a['expirationDate']})")
    for ident, app_name, prof_name, fname in BUNDLES:
        bid = bundle_id(asc, ident, app_name, create=not args.check)
        if bid is None:
            print(f"{ident}: no App ID yet (would be created)")
            continue
        p = profile(asc, bid, certs, prof_name, create=not args.check)
        if p is None:
            print(f"{ident}: App ID exists, no active Developer ID profile yet (would be created)")
            continue
        print(f"{ident}: profile '{p['attributes']['name']}' {p['attributes']['profileState']}, expires {p['attributes']['expirationDate']}")
        if args.out:
            os.makedirs(args.out, exist_ok=True)
            with open(os.path.join(args.out, fname), "wb") as f:
                f.write(base64.b64decode(p["attributes"]["profileContent"]))


if __name__ == "__main__":
    main()
