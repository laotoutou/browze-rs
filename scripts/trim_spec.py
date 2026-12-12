"""Trim a provider's OpenAPI spec to the operations this crate uses (plus every schema they
reference), so the copy under `crates/browserharbor/tests/fixtures/specs/` stays small.

    python3 -I scripts/trim_spec.py <full-spec.json> <out.json> "post /v1/sessions" ...

The update check in AGENTS.md re-downloads the full spec, compares its sha256 with the pinned one
and re-runs this script with the same operations (listed in `x-trimmed-operations` of the output).
"""

import hashlib
import json
import sys


def main() -> None:
    src, dst, *ops = sys.argv[1:]
    raw = open(src, "rb").read()
    spec = json.loads(raw)
    schemas = spec.get("components", {}).get("schemas", {})
    responses = spec.get("components", {}).get("responses", {})
    params = spec.get("components", {}).get("parameters", {})
    bodies = spec.get("components", {}).get("requestBodies", {})
    keep: dict[str, dict] = {"schemas": {}, "responses": {}, "parameters": {}, "requestBodies": {}}
    pools = {"schemas": schemas, "responses": responses, "parameters": params, "requestBodies": bodies}

    def walk(node: object) -> None:
        if isinstance(node, dict):
            ref = node.get("$ref")
            if isinstance(ref, str) and ref.startswith("#/components/"):
                _, _, kind, name = ref.split("/", 3)
                if name not in keep[kind] and name in pools[kind]:
                    keep[kind][name] = pools[kind][name]
                    walk(pools[kind][name])
            for value in node.values():
                walk(value)
        elif isinstance(node, list):
            for value in node:
                walk(value)

    paths: dict[str, dict] = {}
    for op in ops:
        method, path = op.split(" ", 1)
        operation = spec["paths"][path][method]
        paths.setdefault(path, {})[method] = operation
        walk(operation)
    out = {
        "openapi": spec.get("openapi"),
        "info": spec.get("info"),
        "servers": spec.get("servers"),
        "x-source-sha256": hashlib.sha256(raw).hexdigest(),
        "x-trimmed-operations": ops,
        "paths": paths,
        "components": {k: v for k, v in keep.items() if v},
    }
    with open(dst, "w") as f:
        json.dump(out, f, indent=1, sort_keys=True)
        f.write("\n")
    print(f"{dst}: {len(ops)} operations, {len(keep['schemas'])} schemas, source sha256 {out['x-source-sha256']}")


if __name__ == "__main__":
    main()
