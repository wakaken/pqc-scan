"""Resolve equal-line JavaScript metrics on syntax-equivalent analysis copies."""

import argparse
import csv
import importlib.metadata
import json
import subprocess
import sys
import tempfile
from collections import Counter, defaultdict
from pathlib import Path

import architecture
import quality


def walk(node):
    yield node
    for child in node.children:
        yield from walk(child)


def parse(parser, source):
    root = parser.parse(source).root_node
    if root.has_error:
        raise ValueError("JavaScript parse failure")
    shape = [
        (n.type, n.child_count, n.text if not n.child_count else None)
        for n in walk(root)
    ]
    return shape, [n for n in walk(root) if n.type in quality.FUNCTIONS]


def span(node):
    return node.start_point.row + 1, node.end_point.row + 1


def separate(parser, source):
    shape, original = parse(parser, source)
    # A newline before each body separates siblings and nested arrow functions.
    # Reject changes to even anonymous tokens, including automatic semicolons.
    starts = sorted({n.child_by_field_name("body").start_byte for n in original})
    parts = [source[i:j] for i, j in zip([0, *starts], [*starts, len(source)])]
    padded = b"\n".join(parts)
    after, new = parse(parser, padded)
    if shape != after or len(set(map(span, new))) != len(original):
        raise ValueError("syntax changed or ambiguous spans")
    return padded, original, new


def scores(rows):
    values = defaultdict(list)
    for row in rows:
        if row["scope"] == "function":
            key = int(row["start"]), int(row["end"])
            values[key].append((float(row["cyclomatic"]), float(row["cognitive"])))
    return values


def resolve(source, parser, inventory, raw):
    padded, original, new = separate(parser, source)
    with tempfile.TemporaryDirectory() as tmp:
        copy = Path(tmp) / "analysis.js"
        copy.write_bytes(padded)
        metrics = scores(architecture.complexity_batch([str(copy)], "js"))
    if set(metrics) != set(map(span, new)):
        raise ValueError("unexpected measured functions")
    actual = defaultdict(list)
    resolved = []
    for f, a, b in zip(inventory, original, new, strict=True):
        if span(a) != (int(f["start"]), int(f["end"])) or len(metrics[span(b)]) != 1:
            raise ValueError("function identity mismatch")
        value = metrics[span(b)][0]
        actual[span(a)].append(value)
        resolved.append((f, value))
    expected = scores(raw)
    if {k: Counter(v) for k, v in actual.items()} != {
        k: Counter(v) for k, v in expected.items()
    }:
        raise ValueError("complexity changed")
    for f, (cc, cog) in resolved:
        f.update(cyclomatic=cc, cognitive=cog)


def rows(path):
    with path.open(newline="") as stream:
        return list(csv.DictReader(stream))


def verify_method(folder):
    evidence = architecture.verify_baseline(folder)
    config = json.loads((folder / "inventory/metrics.json").read_bytes())
    driver = quality.sha(Path(architecture.__file__).read_bytes())
    inventory = quality.sha(Path(quality.__file__).read_bytes())
    if config["method"] != inventory or evidence["tools"]["architecture.py"] != driver:
        raise ValueError("different measurement code")
    for name in ("tree-sitter", "tree-sitter-javascript"):
        if config["versions"][name] != importlib.metadata.version(name):
            raise ValueError("different JavaScript parser")
    if architecture.check_versions() != evidence["versions"]:
        raise ValueError("tool version mismatch")
    return evidence


def ambiguous_paths(matches, evidence):
    ambiguous = [r for r in matches if int(r["matches"]) != 1]
    if (
        len(matches) != evidence["measured_functions"]
        or len(ambiguous) != evidence["ambiguous_function_ids"]
    ):
        raise ValueError("inventory count mismatch")
    return {r["path"] for r in ambiguous}


def checked_javascript(path, digest):
    if quality.LANG.get(Path(path).suffix) != "javascript":
        raise ValueError("unsupported language")
    src = quality.read_source(Path(path))
    if quality.sha(src) != digest:
        raise ValueError("different source")
    return src


def main(folder, output):
    import tree_sitter as ts
    import tree_sitter_javascript

    parser = ts.Parser(ts.Language(tree_sitter_javascript.language()))
    evidence = verify_method(folder)
    matches = rows(folder / "matched.csv")
    paths = ambiguous_paths(matches, evidence)
    hashes = {r["unit"]: r["sha256"] for r in rows(folder / "inventory/path.csv")}
    raw = rows(folder / "complexity.csv")
    for path in sorted(paths):
        src = checked_javascript(path, hashes[path])
        resolve(
            src,
            parser,
            [m for m in matches if m["path"] == path],
            [r for r in raw if r["path"] == path],
        )
    with output.open("x", newline="") as stream:
        writer = csv.DictWriter(stream, fieldnames=list(matches[0]))
        writer.writeheader()
        writer.writerows(matches)
    print(len(paths), len(matches), evidence["ambiguous_function_ids"])


if __name__ == "__main__":
    cli = argparse.ArgumentParser(description=__doc__)
    cli.add_argument("measurement", type=Path)
    cli.add_argument("output", type=Path)
    args = cli.parse_args()
    try:
        main(args.measurement, args.output)
    except (
        OSError,
        ValueError,
        KeyError,
        ImportError,
        subprocess.CalledProcessError,
    ) as exc:
        sys.exit(f"JavaScript measurement failed ({type(exc).__name__})")
