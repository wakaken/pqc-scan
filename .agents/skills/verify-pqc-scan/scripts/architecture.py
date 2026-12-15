"""Architecture checks for the trusted pqc-scan working tree only."""

import argparse
import csv
import json
import os
import re
import subprocess
import sys
import tempfile
from collections import Counter, defaultdict
from pathlib import Path

import quality

HERE = Path(__file__).resolve().parents[1]
MANIFEST = HERE / "architecture/Cargo.toml"
LANG = {"rust": "rs", "javascript": "js", "python": "py"}


def run(*args):
    env = {**os.environ, "CARGO_NET_OFFLINE": "true"}
    env.setdefault("CARGO_TARGET_DIR", str(Path.cwd() / "target/architecture-check"))
    return subprocess.check_output(args, text=True, env=env)


def check_versions():
    required = {"cargo-modules": "0.26.0", "rust-code-analysis-cli": "0.0.25"}
    for tool, version in required.items():
        if run(tool, "--version").strip() != f"{tool} {version}":
            raise ValueError(f"expected {tool} {version}")
    return required


def complexity_rows(path, space):
    if space["kind"] in {"unit", "function", "closure"}:
        metrics = space["metrics"]
        yield dict(
            path=path,
            scope=space["kind"],
            start=space["start_line"],
            end=space["end_line"],
            cyclomatic=metrics["cyclomatic"]["sum"],
            cognitive=metrics["cognitive"]["sum"],
        )
    for child in space["spaces"]:
        yield from complexity_rows(path, child)


def complexity_batch(batch, extension):
    with tempfile.TemporaryDirectory() as temp:
        names = {}
        for path in batch:
            name = path
            if extension == "rs":
                source = quality.read_source(Path(path))
                # The RCA parser predates unsafe extern blocks. Preserve all offsets.
                repaired = re.sub(
                    rb'(?m)^(\s*)unsafe extern "', rb'\1       extern "', source
                )
                if repaired != source:
                    name = str(Path(temp) / f"{len(names)}.rs")
                    Path(name).write_bytes(repaired)
            names[name] = path
        output = run(
            "rust-code-analysis-cli",
            "-m",
            "-O",
            "json",
            "-j",
            "2",
            "-l",
            extension,
            *(arg for path in names for arg in ("-p", path)),
        )
        units = list(map(json.loads, output.splitlines()))
        if sorted(u["name"] for u in units) != sorted(names) or any(
            u["kind"] != "unit" for u in units
        ):
            raise ValueError("incomplete complexity inventory")
        for unit in sorted(units, key=lambda u: names[u["name"]]):
            yield from complexity_rows(names[unit["name"]], unit)


def complexity(files):
    for language, extension in LANG.items():
        paths = sorted(k for k, v in files.items() if v["language"] == language)
        for offset in range(0, len(paths), 32):
            yield from complexity_batch(paths[offset : offset + 32], extension)


def matched_functions(inventory, rows):
    by_span = defaultdict(list)
    for row in rows:
        if row["scope"] == "function":
            by_span[row["path"], row["start"], row["end"]].append(row)
    with (inventory / "functions.csv").open() as stream:
        for f in csv.DictReader(stream):
            start = int(f["start"])
            matches = by_span[f["path"], start, start + int(f["lines"]) - 1]
            hit = matches[0] if len(matches) == 1 else {}
            yield dict(
                id=f["id"],
                kind=f["kind"],
                path=f["path"],
                start=start,
                end=start + int(f["lines"]) - 1,
                matches=len(matches),
                cyclomatic=hit.get("cyclomatic"),
                cognitive=hit.get("cognitive"),
            )


def covered_metrics(matched, rows):
    """Count all members of an equal-span group without guessing their individual IDs."""

    def span(r):
        return r["path"], r["start"], r["end"]

    expected = Counter(map(span, matched))
    result = [r for r in rows if r["scope"] == "function" and span(r) in expected]
    if Counter(map(span, result)) != expected:
        raise ValueError("incomplete function coverage")
    return result


def verify_baseline(folder):
    old = json.loads((folder / "architecture.json").read_bytes())
    for name in (
        "inventory/path.csv",
        "inventory/metrics.json",
        "inventory/functions.csv",
        "inventory/connascence.csv",
        "inventory/module.csv",
        "inventory/edges.csv",
        "inventory/crate.csv",
        "components.csv",
        "types.csv",
        "core.dot",
        "complexity.csv",
        "matched.csv",
    ):
        if quality.sha((folder / name).read_bytes()) != old["hashes"][name]:
            raise ValueError("architecture evidence mismatch: " + name)
    return old


def module_cycles(graph):
    outgoing, incoming = defaultdict(set), defaultdict(set)
    for source, target in re.findall(
        r'^\s*"([^"]+)" -> "([^"]+)" \[label="uses"', graph, re.M
    ):
        outgoing[source].add(target)
        incoming[target].add(source)
    if not outgoing or "pqc_scan_core" not in outgoing:
        raise ValueError("missing core graph")
    return quality.cycles(sorted(set(outgoing) | set(incoming)), outgoing, incoming)


def crate_distances(deps, components):
    sizes = defaultdict(lambda: [0, 0])
    for item in components:
        crate = item["path"].split("/")[1]
        sizes[crate][0] += item["traits"]
        sizes[crate][1] += item["concrete"]
    if set(sizes) != set(deps):
        raise ValueError("crate coverage mismatch")
    scores = {}
    for crate, neighbors in deps.items():
        ca = sum(crate in edges for edges in deps.values())
        ce = len(neighbors)
        traits, concrete = sizes[crate]
        a = traits / (traits + concrete) if traits + concrete else None
        i = ce / (ca + ce) if ca + ce else None
        d = abs(a + i - 1) if a is not None and i is not None else None
        scores[crate] = dict(
            Ca=ca, Ce=ce, traits=traits, concrete=concrete, A=a, I=i, D=d
        )
    for name, row in scores.items():
        row["less_stable_dependencies"] = [
            dest for dest in deps[name] if scores[dest]["I"] > row["I"]
        ]
    return scores


def architecture(files, out, baseline):
    command = [
        "cargo",
        "run",
        "--locked",
        "-q",
        "--manifest-path",
        MANIFEST,
        "--",
        Path.cwd(),
    ]
    if baseline:
        command.append("--measure-only")
    rows = list(map(json.loads, run(*command).splitlines()))
    components = [r for r in rows if "Ca" in r]
    types = [r for r in rows if "LCOM4" in r]
    expected = {
        path for path in files if re.fullmatch(r"crates/[^/]+/(src/.+|build)\.rs", path)
    }
    if (
        {r["path"] for r in components} != expected
        or len(components) != len(expected)
        or not types
    ):
        raise ValueError("incomplete ArchUnit coverage")
    quality.table(out / "components.csv", components)
    quality.table(out / "types.csv", types)
    return components, types


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("output", type=Path)
    parser.add_argument(
        "--historical",
        action="store_true",
        help="measure pre-refactoring sources without new boundary rules",
    )
    parser.add_argument("--before", type=Path)
    args = parser.parse_args()
    out = args.output
    out.mkdir()
    old = verify_baseline(args.before) if args.before else None
    if args.historical and (
        args.before or Path("crates/pqc_scan_core/src/application.rs").exists()
    ):
        raise ValueError("historical mode requires the pre-refactoring tree")
    versions = check_versions()
    inventory = out / "inventory"
    command = [sys.executable, "-B", HERE / "scripts/quality.py", inventory]
    if args.before:
        command.extend(["--before", args.before / "inventory"])
    subprocess.run(command, check=True)
    report = json.loads((inventory / "metrics.json").read_bytes())
    with (inventory / "path.csv").open() as stream:
        files = {r["unit"]: r for r in csv.DictReader(stream)}
    components, types = architecture(files, out, args.historical)
    graph = run(
        "cargo",
        "modules",
        "dependencies",
        "-p",
        "pqc_scan_core",
        "--lib",
        "--no-externs",
        "--no-sysroot",
        "--no-fns",
        "--no-types",
        "--no-traits",
        "--no-owns",
    )
    (out / "core.dot").write_text(graph)
    cycles = module_cycles(graph)
    rows = list(complexity(files))
    quality.table(out / "complexity.csv", rows)
    matched = list(matched_functions(inventory, rows))
    quality.table(out / "matched.csv", matched)
    functions = covered_metrics(matched, rows)
    product = [r for r in matched if r["kind"] == "product"]
    if not product or any(r["matches"] != 1 for r in product):
        raise ValueError("ambiguous or absent Rust product function")
    if not functions or any(
        quality.sha(quality.read_source(Path(k))) != v["sha256"]
        for k, v in files.items()
    ):
        raise ValueError("empty or changed sources")
    result = dict(
        mode="historical" if args.historical else "checked",
        versions=versions,
        tools={
            p.name: quality.sha(p.read_bytes())
            for p in (
                Path(__file__),
                MANIFEST,
                MANIFEST.with_name("Cargo.lock"),
                MANIFEST.parent / "src/main.rs",
            )
        },
        crates=crate_distances(report["dependencies"], components),
        core_cycle_members=cycles,
        files=len(components),
        types=len(types),
        measured_functions=len(functions),
        ambiguous_function_ids=sum(r["matches"] != 1 for r in matched),
        hashes={
            p.relative_to(out).as_posix(): quality.sha(p.read_bytes())
            for p in sorted(out.rglob("*"))
            if p.is_file() and not p.is_symlink()
        },
        product_review=dict(
            functions=len(product),
            cyclomatic_above_10=sum(r["cyclomatic"] > 10 for r in product),
            cognitive_above_15=sum(r["cognitive"] > 15 for r in product),
        ),
        review=dict(
            cyclomatic_above_10=sum(r["cyclomatic"] > 10 for r in functions),
            cognitive_above_15=sum(r["cognitive"] > 15 for r in functions),
            lcom4_above_1=sum(r["LCOM4"] > 1 for r in types),
        ),
    )
    if old is not None:
        if any(result[k] != old[k] for k in ("tools", "versions")):
            raise ValueError("incompatible architecture methods")
        result["review_delta"] = {
            k: n - old["review"][k] for k, n in result["review"].items()
        }
    (out / "architecture.json").write_text(json.dumps(result, indent=2) + "\n")
    print(result["mode"], result["review"])


if __name__ == "__main__":
    try:
        main()
    except (OSError, ValueError, KeyError, subprocess.CalledProcessError) as error:
        sys.exit(f"architecture check failed ({type(error).__name__})")
