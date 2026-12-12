"""Rebuild the Browserbase spec from the OpenAPI fragments embedded in its API reference pages.

Browserbase publishes no standalone OpenAPI file; each `docs.browserbase.com/reference/api/*.md`
page embeds the fragment of one endpoint in a ```` ```yaml ```` block. This script downloads the
pages of the endpoints this crate uses and merges their fragments into one spec:

    uv run --no-project --with pyyaml python -I scripts/fetch_browserbase_spec.py /tmp/bb-full.json

then trim it with `scripts/trim_spec.py` (operations: see `x-trimmed-operations` in
`crates/browserharbor/tests/fixtures/specs/browserbase.json`) and diff.
"""

import json
import re
import sys
import urllib.request

import yaml

PAGES = [
    "create-a-session",
    "list-sessions",
    "get-a-session",
    "update-a-session",
    "session-live-urls",
    "create-a-context",
    "get-a-context",
    "delete-a-context",
]
BASE = "https://docs.browserbase.com/reference/api/"
FENCE = re.compile(r"^````yaml[^\n]*\n(.*?)^````", re.S | re.M)


def main() -> None:
    merged: dict = {
        "openapi": "3.0.0",
        "info": {"title": "Browserbase API (merged doc fragments)", "version": "v1"},
        "servers": [{"url": "https://api.browserbase.com"}],
        "paths": {},
        "components": {"schemas": {}},
    }
    for page in PAGES:
        with urllib.request.urlopen(BASE + page + ".md", timeout=30) as resp:
            text = resp.read().decode()
        match = FENCE.search(text)
        if not match:
            sys.exit(f"no yaml fragment in {page}")
        doc = yaml.safe_load(match.group(1))
        for path, ops in doc.get("paths", {}).items():
            merged["paths"].setdefault(path, {}).update(ops)
        merged["components"]["schemas"].update((doc.get("components") or {}).get("schemas") or {})
    with open(sys.argv[1], "w") as f:
        json.dump(merged, f, indent=1, sort_keys=True)
    print(f"{sys.argv[1]}: {len(merged['paths'])} paths")


if __name__ == "__main__":
    main()
