"""Second implementation of the fingerprint in docs/data-contracts/exchange.md, with the standard library only.

It is the reference for other programs. CI compares it with the fingerprints that COYPU Designer writes.

    python tools/fingerprint.py input.json                 prints the fingerprints of the document and its elements
    python tools/fingerprint.py input.json result.json     also compares them with a result document
"""

import hashlib
import json
import struct
import sys

LEFT_OUT = {"application", "name", "revision", "sources"}


def canonical(value: object) -> str:
    if isinstance(value, dict):
        members = sorted((key, member) for key, member in value.items() if key not in LEFT_OUT)
        return "{" + ",".join(f"{canonical(key)}:{canonical(member)}" for key, member in members) + "}"
    if isinstance(value, list):
        return "[" + ",".join(canonical(item) for item in value) + "]"
    if isinstance(value, bool):
        return "true" if value else "false"
    if isinstance(value, (int, float)):
        return "#" + struct.pack(">d", float(value) + 0.0).hex()
    if isinstance(value, str):
        return json.dumps(value, ensure_ascii=False)
    raise TypeError(f"{value!r} has no place in an input document")


def fingerprint(value: object) -> str:
    return hashlib.sha256(canonical(value).encode("utf-8")).hexdigest()


def read(path: str) -> dict:
    with open(path, encoding="utf-8-sig") as file:
        return json.load(file)


def main(arguments: list[str]) -> int:
    if len(arguments) not in (1, 2):
        print(__doc__, file=sys.stderr)
        return 2
    document = read(arguments[0])
    found = [fingerprint(document)] + [fingerprint(element) for element in document["elements"]]
    print("\n".join(found))
    if len(arguments) == 1:
        return 0
    result = read(arguments[1])
    written = [result["input_fingerprint"]] + [element["input_fingerprint"] for element in result["elements"]]
    if found != written:
        print("the fingerprints differ", file=sys.stderr)
        return 1
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
