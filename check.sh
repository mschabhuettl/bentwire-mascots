#!/usr/bin/env bash
# Checks of the pack (CI runs this).
#
#   BENTWIRE_BIN=<dir with bentwired and bentwire> ./check.sh [--regenerate]
#
# 1. Structure: pack.toml, the .bwc files, the licence files, the README licence table
#    and gallery agree; every .bwc is a well-formed character archive whose LICENSE is
#    the character's file in LICENSES/.
# 2. Sounds: every FLAC file passes `flac -t` without a warning.
# 3. Links: every relative link and picture in the Markdown files exists.
# 4. bentwire: the released daemon lists every character with its label and loads each one
#    without a warning (bentwired --headless on a private session bus); every character
#    has the animations of bentwire's own characters.
# 5. With --regenerate: `cargo run --release` writes the committed .bwc files byte for byte.
# 6. With BENTWIRE_GALLERY=<bentwire's target/release/examples/gallery>: gallery/ holds
#    exactly the pictures that example draws from the .bwc files (CI does not build it).
# Needs python3 (3.11 or later), flac, unzip, dbus-run-session and the bentwire binaries;
# --regenerate also needs Rust.
set -euo pipefail
here=$(cd "$(dirname "$0")" && pwd)
bin=${BENTWIRE_BIN:-}
if [ -n "$bin" ]; then
  bin=$(cd "$bin" && pwd)
else
  bin=$(dirname "$(command -v bentwired || true)")
fi
if [ ! -x "$bin/bentwired" ] || [ ! -x "$bin/bentwire" ]; then
  echo "error: bentwired and bentwire not found (set BENTWIRE_BIN or put them on PATH)" >&2
  exit 1
fi
tmp=$(mktemp -d)
trap 'rm -rf "${tmp:?}"' EXIT

echo "1. structure"
python3 -I - "$here" <<'PY'
import re, sys, tomllib, zipfile
from pathlib import Path

here = Path(sys.argv[1])
errors = []
err = errors.append
pack = tomllib.loads((here / "pack.toml").read_text())
for k in ("name", "licence", "provenance", "description"):
    if not pack.get(k):
        err(f"pack.toml: no {k}")
unknown = set(pack) - {"name", "licence", "provenance", "description", "products", "labels"}
if unknown:
    err(f"pack.toml: unknown keys {sorted(unknown)}")
ids = sorted(p.stem for p in here.glob("*.bwc"))
for i, label in pack.get("labels", {}).items():
    if i not in ids:
        err(f"pack.toml: labels.{i} has no {i}.bwc")
    if set(label) - {"name", "product"}:
        err(f"pack.toml: labels.{i} has unknown keys")
    if label.get("product") not in pack.get("products", []):
        err(f"pack.toml: product of {i} is not in products")
if not ids:
    err("no .bwc files")
mascots = sorted({i.removesuffix("-retro") for i in ids})
for m in mascots:
    for i in (m, f"{m}-retro"):
        if i not in ids:
            err(f"{i}.bwc missing (every mascot comes modern and retro)")
for i in ids:
    try:
        z = zipfile.ZipFile(here / f"{i}.bwc")
        names = z.namelist()
        manifest = tomllib.loads(z.read("character.toml").decode())
        lic = z.read("LICENSE").decode()
    except Exception as e:
        err(f"{i}.bwc: {e}")
        continue
    if manifest.get("id", i) != i and manifest.get("character", {}).get("id", i) != i:
        err(f"{i}.bwc: id in character.toml differs")
    want = (here / "LICENSES" / f"{i.removesuffix('-retro')}.txt")
    if not want.is_file():
        err(f"LICENSES/{want.name} missing")
    elif lic != want.read_text():
        err(f"{i}.bwc: LICENSE is not LICENSES/{want.name}")
    if not any(n.startswith("sheets/") for n in names):
        err(f"{i}.bwc: no sheets")
    labels = pack.get("labels", {})
    if i not in labels:
        err(f"pack.toml: no [labels.{i}]")
readme = (here / "README.md").read_text()
# Licence table: one row per mascot, each with a source link.
rows = re.findall(r"^\| \*\*([A-Za-z ]+)\*\* \(`([a-z0-9-]+)`\) \|(.*)$", readme, re.M)
table = sorted(r[1] for r in rows)
if table != mascots:
    err(f"README licence table and the mascots differ: {sorted(set(table) ^ set(mascots))}")
for name, mid, rest in rows:
    if "https://" not in rest:
        err(f"README licence table: {mid} has no source link")
gallery = sorted(p.stem for p in (here / "gallery").glob("*.png"))
if gallery != ids:
    err(f"gallery/ and the .bwc files differ: {sorted(set(gallery) ^ set(ids))}")
cells = sorted(re.findall(r'<img src="gallery/([a-z0-9-]+)\.png"', readme))
if cells != ids:
    err(f"README gallery table and the .bwc files differ: {sorted(set(cells) ^ set(ids))}")
for e in errors:
    print("  FAIL", e)
print(f"  {len(ids)} characters ({len(mascots)} mascots), {len(errors)} errors")
sys.exit(1 if errors else 0)
PY

echo "2. sounds"
mkdir "$tmp/sounds"
for f in "$here"/*.bwc; do
  id=$(basename "$f" .bwc)
  unzip -q "$f" 'sounds/*' -d "$tmp/sounds/$id" 2>/dev/null || true # a character without sounds
done
n=$(find "$tmp/sounds" -name '*.flac' | wc -l)
want=$(python3 -I -c 'import sys, zipfile; print(sum(n.startswith("sounds/") and n.endswith(".flac") for f in sys.argv[1:] for n in zipfile.ZipFile(f).namelist()))' "$here"/*.bwc)
[ "$n" = "$want" ] || { echo "  FAIL $n of $want FLAC files unpacked"; exit 1; }
find "$tmp/sounds" -name '*.flac' -print0 | xargs -0 -r -n 200 flac --test --totally-silent --warnings-as-errors
echo "  $n FLAC files pass flac --test without a warning"

echo "3. links"
python3 -I - "$here" <<'PY'
import re, sys
from pathlib import Path

here = Path(sys.argv[1])
bad = 0
for md in sorted(here.glob("*.md")):
    text = md.read_text()
    targets = re.findall(r"\]\(([^)\s]+)\)", text) + re.findall(r'(?:src|href)="([^"]+)"', text)
    anchors = {re.sub(r"[^a-z0-9 -]", "", h.lower()).replace(" ", "-") for h in re.findall(r"^#+ (.+)$", text, re.M)}
    for t in targets:
        if re.match(r"[a-z]+:", t):
            continue
        if t.startswith("#"):
            ok = t[1:] in anchors
        else:
            ok = (here / t.split("#")[0]).exists()
        if not ok:
            print(f"  FAIL {md.name}: {t}")
            bad += 1
print(f"  {bad} broken links")
sys.exit(1 if bad else 0)
PY

echo "4. bentwire"
mkdir -p "$tmp/root/characters" "$tmp/home" "$tmp/run"
chmod 700 "$tmp/run"
mkdir "$tmp/root/characters/mascots"
cp "$here"/pack.toml "$here"/*.bwc "$tmp/root/characters/mascots/"
cat > "$tmp/load.sh" <<'SH'
set -euo pipefail
"$BIN/bentwired" --headless --characters "$ROOT" > "$LOG" 2>&1 &
pid=$!
for _ in $(seq 300); do "$BIN/bentwire" status > /dev/null 2>&1 && break; sleep 0.2; done
"$BIN/bentwire" characters > "$LIST"
for id in $IDS; do
  "$BIN/bentwire" select "$id"
  "$BIN/bentwire" show --fast > /dev/null
  [ "$("$BIN/bentwire" status | sed -n 's/^character=//p')" = "$id" ] || { echo "  FAIL $id is not selected"; exit 1; }
done
"$BIN/bentwire" quit
wait "$pid"
SH
env -i PATH="$PATH" HOME="$tmp/home" XDG_RUNTIME_DIR="$tmp/run" XDG_DATA_DIRS="$tmp/none" \
  LANG=C.UTF-8 BIN="$bin" ROOT="$tmp/root" LOG="$tmp/daemon.log" LIST="$tmp/list.tsv" \
  IDS="$(find "$here" -maxdepth 1 -name '*.bwc' -printf '%f\n' | sed 's/\.bwc$//' | sort | tr '\n' ' ')" \
  dbus-run-session -- bash "$tmp/load.sh" || { cat "$tmp/daemon.log"; exit 1; }
# Every character has the animations of bentwire's own characters, no more and no fewer.
python3 -I - "$bin/characters/builtin/wire/character.toml" "$here"/*.bwc <<'PY'
import sys, tomllib, zipfile
names = lambda text: sorted(a["name"] for a in tomllib.loads(text)["animations"])
want = names(open(sys.argv[1]).read())
bad = 0
for f in sys.argv[2:]:
    got = names(zipfile.ZipFile(f).read("character.toml").decode())
    if got != want:
        print(f"  FAIL {f}: animations differ from the built-in set: {sorted(set(got) ^ set(want))}")
        bad += 1
print(f"  {len(sys.argv) - 2 - bad} of {len(sys.argv) - 2} characters have the {len(want)} animations of bentwire's own characters")
sys.exit(1 if bad else 0)
PY
want=$(find "$here" -maxdepth 1 -name '*.bwc' | wc -l)
got=$(cut -f1 "$tmp/list.tsv" | grep -c -x -F -f <(find "$here" -maxdepth 1 -name '*.bwc' -printf '%f\n' | sed 's/\.bwc$//') || true)
dup=$(cut -f2 "$tmp/list.tsv" | sort | uniq -d | wc -l)
warn=$(grep -c -v ' INFO ' "$tmp/daemon.log" || true)
echo "  $got of $want characters listed, $dup duplicate labels, $warn warnings in the daemon log"
if [ "$got" != "$want" ] || [ "$dup" != 0 ] || [ "$warn" != 0 ]; then
  grep -v ' INFO ' "$tmp/daemon.log" || true
  exit 1
fi

if [ "${1:-}" = --regenerate ]; then
  echo "5. regenerate"
  (cd "$here" && cargo run --release -q -- "$tmp/gen" > /dev/null)
  for f in "$here"/*.bwc; do
    cmp -s "$f" "$tmp/gen/$(basename "$f")" || { echo "  FAIL $(basename "$f") differs from a fresh run"; exit 1; }
  done
  [ "$(find "$tmp/gen" -name '*.bwc' | wc -l)" = "$want" ] || { echo "  FAIL a fresh run writes other files"; exit 1; }
  echo "  $want .bwc files byte-identical with a fresh run"
fi

if [ -n "${BENTWIRE_GALLERY:-}" ]; then
  echo "6. gallery"
  "$BENTWIRE_GALLERY" "$here" "$tmp/gallery" > /dev/null
  diff -r "$here/gallery" "$tmp/gallery" || { echo "  FAIL gallery/ is not what bentwire's gallery example draws from the .bwc files"; exit 1; }
  echo "  gallery/ is byte-identical with a fresh run of bentwire's gallery example"
else
  echo "6. gallery: not checked (set BENTWIRE_GALLERY to bentwire's gallery example)"
fi
echo "all checks passed"
