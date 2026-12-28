#!/usr/bin/env python3
"""Fetch the CISA Known Exploited Vulnerabilities (KEV) catalog and
distil it into data/soc.json for the Rust SOC card renderer.

Python fetches and analyses; Rust renders. No third-party packages.
If the feed is unreachable the script warns and exits 0, leaving any
previous data/soc.json in place so the other cards still update.
"""

import json
import sys
import time
import urllib.request
from datetime import date, timedelta
from pathlib import Path

KEV_URL = "https://www.cisa.gov/sites/default/files/feeds/known_exploited_vulnerabilities.json"
OUTPUT = Path(__file__).resolve().parent.parent / "data" / "soc.json"


def fetch_catalog() -> dict:
    last_error = None
    for attempt in range(3):
        try:
            request = urllib.request.Request(
                KEV_URL,
                headers={"User-Agent": "0xsabry-profile-card (SOC feed)"},
            )
            with urllib.request.urlopen(request, timeout=30) as response:
                return json.load(response)
        except Exception as error:  # network, HTTP, or JSON failure
            last_error = error
            if attempt < 2:
                time.sleep(2 * (attempt + 1))
    raise RuntimeError(f"CISA KEV fetch failed: {last_error}")


def parse_date(value: str) -> date | None:
    try:
        return date.fromisoformat(value)
    except (TypeError, ValueError):
        return None


def distil(catalog: dict, today: date) -> dict:
    vulnerabilities = catalog.get("vulnerabilities", [])
    week_ago = today - timedelta(days=7)
    week_ahead = today + timedelta(days=7)

    added_last_7d = 0
    due_next_7d = 0
    ransomware_known = 0
    for entry in vulnerabilities:
        added = parse_date(entry.get("dateAdded", ""))
        due = parse_date(entry.get("dueDate", ""))
        if added and week_ago <= added <= today:
            added_last_7d += 1
        if due and today <= due <= week_ahead:
            due_next_7d += 1
        if entry.get("knownRansomwareCampaignUse") == "Known":
            ransomware_known += 1

    latest = sorted(
        vulnerabilities,
        key=lambda entry: (entry.get("dateAdded", ""), entry.get("cveID", "")),
        reverse=True,
    )[:4]

    return {
        "generated_at": today.isoformat(),
        "catalog_total": int(catalog.get("count") or len(vulnerabilities)),
        "added_last_7d": added_last_7d,
        "due_next_7d": due_next_7d,
        "ransomware_known": ransomware_known,
        "latest": [
            {
                "cve": entry.get("cveID", ""),
                "vendor": entry.get("vendorProject", ""),
                "product": entry.get("product", ""),
                "added": entry.get("dateAdded", ""),
                "due": entry.get("dueDate", ""),
            }
            for entry in latest
        ],
    }


def main() -> int:
    today = date.today()
    try:
        catalog = fetch_catalog()
    except RuntimeError as error:
        print(f"fetch_soc: warning: {error}; keeping previous data", file=sys.stderr)
        return 0

    data = distil(catalog, today)
    OUTPUT.parent.mkdir(parents=True, exist_ok=True)
    OUTPUT.write_text(json.dumps(data, indent=2) + "\n", encoding="utf-8")
    print(
        "fetch_soc: {catalog_total} KEV entries, {added_last_7d} added in 7d, "
        "{due_next_7d} due in 7d, latest {latest_cve}".format(
            latest_cve=data["latest"][0]["cve"] if data["latest"] else "none",
            **{k: v for k, v in data.items() if k != "latest"},
        )
    )
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
