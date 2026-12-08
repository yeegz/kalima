#!/usr/bin/env python3
"""Builds the language and Mac-speed data the Models page and Settings ›
Languages read, from the study files:

- src/lib/languages/registry.json: every language in
  docs/study/06-language-registry.json (7,038), slimmed to what the
  Languages sheet shows, keyed by the app's language code. Tagalog and
  Filipino share a code, so they appear as one choice.
- src/lib/languages/varieties.json: docs/design-drafts/onb_varieties.json
  (dialects, accents and scripts for 101 languages), compacted. Rust reads
  it too (language_routing.rs).
- src/lib/models/macSpeed.json: seconds to transcribe 10 s of speech on the
  benchmark Mac (docs/study/local-model-speed.csv: Metal, the `dots` sample,
  pass 1, median of 5 timed runs).

Run from the repo root: python3 scripts/build-kalima-language-data.py
"""

import csv
import json
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent

# Same as languageIdentity in @handy-computer/models.
ALIASES = {"tl": "fil", "no": "nb", "iw": "he", "jw": "jv"}


def app_code(entry):
    code = entry.get("iso639_1") or entry["code"]
    code = code.lower().split("-", 1)[0]
    return ALIASES.get(code, code)


def build_registry():
    registry = json.loads(
        (ROOT / "docs/study/06-language-registry.json").read_text(encoding="utf-8")
    )
    catalog = json.loads(
        (ROOT / "src-tauri/src/catalog/catalog.json").read_text(encoding="utf-8")
    )
    catalog_ids = {m["id"] for m in catalog["models"] if m["role"] == "asr"}
    rows = {}
    order = []
    for entry in registry:
        code = app_code(entry)
        tier = entry.get("tier") or 5
        local = entry.get("best_local") or {}
        model = local.get("model") if tier == 1 else None
        if model not in catalog_ids:
            model = None
        fallback = (entry.get("fallback_suggestion") or {}).get("name") or ""
        row = [
            code,
            entry["name_en"],
            entry.get("name_native") or "",
            tier,
            model or "",
            fallback,
        ]
        if code in rows:
            # Two registry entries share an app code (tgl and fil): keep the
            # better covered one.
            if tier < rows[code][3]:
                rows[code] = row
            continue
        rows[code] = row
        order.append(code)
    out = [rows[c] for c in order]
    out.sort(key=lambda r: (r[3], r[1].lower()))
    path = ROOT / "src/lib/languages/registry.json"
    path.write_text(
        json.dumps(out, ensure_ascii=False, separators=(",", ":")) + "\n",
        encoding="utf-8",
    )
    print(f"{path.relative_to(ROOT)}: {len(out)} languages")


def build_varieties():
    varieties = json.loads(
        (ROOT / "docs/design-drafts/onb_varieties.json").read_text(encoding="utf-8")
    )
    path = ROOT / "src/lib/languages/varieties.json"
    path.write_text(
        json.dumps(varieties, ensure_ascii=False, separators=(",", ":")) + "\n",
        encoding="utf-8",
    )
    print(f"{path.relative_to(ROOT)}: {len(varieties)} languages")


def build_mac_speed():
    seconds = {}
    with open(ROOT / "docs/study/local-model-speed.csv", encoding="utf-8") as f:
        for row in csv.DictReader(f):
            if (
                row["status"] != "Complete"
                or row["backend"] != "METAL"
                or row["sample"] != "dots"
                or row["pass"] != "1"
            ):
                continue
            per_ten = float(row["median_ms"]) / 1000 / float(row["audio_s"]) * 10
            seconds[row["model"]] = round(per_ten, 2)
    path = ROOT / "src/lib/models/macSpeed.json"
    path.write_text(
        json.dumps(dict(sorted(seconds.items())), indent=2) + "\n", encoding="utf-8"
    )
    print(f"{path.relative_to(ROOT)}: {len(seconds)} models")


if __name__ == "__main__":
    build_registry()
    build_varieties()
    build_mac_speed()
