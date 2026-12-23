"""Fetches the CC0 recordings named in assets_src/audio/sources.json into tmp/sound-src.

Each page must still say CC0, and each file must match its pinned SHA-256. `--pin` records the
hash of files that have none yet. Archives are unpacked (needs 7z) into one directory per pack.
"""
import hashlib, html, json, os, re, subprocess, sys, urllib.parse, urllib.request
from concurrent.futures import ThreadPoolExecutor

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
LIST = os.path.join(ROOT, "assets_src", "audio", "sources.json")
OUT = os.path.join(ROOT, "tmp", "sound-src")


def fetch(url):
    request = urllib.request.Request(url, headers={"User-Agent": "Mozilla/5.0 asset-fetch"})
    return urllib.request.urlopen(request, timeout=120).read()


def page(site, pack):
    text = fetch(site + pack["page"]).decode("utf8", "replace")
    names = re.findall(r"license-name[^>]*>(.*?)<", text)
    if "CC0" not in names:
        raise SystemExit(f"{pack['page']}: licence is {names}, not CC0")
    if not pack["author"]:
        found = re.search(r"field-name-author-submitter.*?<a [^>]*>(.*?)</a>", text, re.S)
        pack["author"] = html.unescape(found.group(1))
    if not pack["get"]:
        links = re.findall(r'href="https://opengameart.org/sites/default/files/([^"/]+\.(?:zip|wav|ogg|mp3|flac|7z))"', text)
        pack["get"] = sorted(set(links))


def main():
    pin = "--pin" in sys.argv
    book = json.load(open(LIST, encoding="utf8"))

    def one(pack):
        page(book["site"], pack)
        home = os.path.join(OUT, pack["id"])
        os.makedirs(home, exist_ok=True)
        for name in pack["get"]:
            path = os.path.join(home, urllib.parse.unquote(name))
            if not os.path.exists(path):
                open(path, "wb").write(fetch(book["files"] + name))
            digest = hashlib.sha256(open(path, "rb").read()).hexdigest()
            known = book["sha256"].get(name)
            if known is None and pin:
                book["sha256"][name] = digest
            elif known != digest:
                raise SystemExit(f"{name}: sha256 {digest}, expected {known}")
            if path.endswith((".zip", ".7z")):
                subprocess.run(["7z", "x", "-y", "-bso0", "-bsp0", "-o" + home, path], check=True, shell=os.name == "nt")
        return pack["id"]

    with ThreadPoolExecutor(4) as pool:
        print("fetched", *pool.map(one, book["packs"]))
    if pin:
        json.dump(book, open(LIST, "w", encoding="utf8", newline="\n"), indent=2)


main()
