"""Source-only inventory. Run from the trusted pqc-scan checkout."""

import argparse
import csv
import graphlib
import hashlib
import importlib.metadata
import json
import re
import subprocess
import sys
from collections import defaultdict
from pathlib import Path

FUNCTIONS = set(
    "function_item method_definition function_declaration function_expression arrow_function generator_function_declaration generator_function function_definition".split()
)
BRANCHES = set(
    "if_expression match_arm for_expression while_expression loop_expression if_statement switch_case switch_default ternary_expression for_statement for_in_statement do_statement while_statement catch_clause elif_clause except_clause conditional_expression case_clause".split()
)
LANG = {
    ".rs": "rust",
    ".js": "javascript",
    ".cjs": "javascript",
    ".mjs": "javascript",
    ".py": "python",
}
MODEL = Path("docs/domain/to-be")


def cmd(*args):
    return subprocess.check_output(args).decode().strip()


def sha(b):
    return hashlib.sha256(b).hexdigest()


def dependencies(packages):
    names = {p["name"] for p in packages}
    graph = {
        p["name"]: sorted(
            {
                d["name"]
                for d in p["dependencies"]
                if d["name"] in names and d["kind"] != "dev"
            }
        )
        for p in packages
    }
    if (
        "pqc_scan_core" not in graph
        or "pqc_scan_cli" not in graph
        or "pqc_scan_report" not in graph
    ):
        raise ValueError("missing workspace packages")
    errors = []
    try:
        list(graphlib.TopologicalSorter(graph).static_order())
    except graphlib.CycleError as e:
        errors.append(str(e))
    forbidden = {
        "pqc_scan_core": {"pqc_scan_report", "pqc_scan_detectors"},
        "pqc_scan_report": {"pqc_scan_detectors"},
    }
    for source in graph:
        seen = set()
        todo = list(graph[source])
        while todo:
            target = todo.pop()
            if target not in seen:
                seen.add(target)
                todo.extend(graph[target])
        for target in sorted(seen):
            if (
                target == "pqc_scan_cli"
                or source == "pqc_scan_knowledge"
                or target in forbidden.get(source, ())
            ):
                errors.append(f"{source} depends on {target}")
    return graph, errors


def category(p):
    if re.search(
        r"/tests/|/migration/(attribution\.rs|scenarios/)|/(?:\w+_)?tests\.rs$|\.test\.|/test_[^/]+\.py$",
        "/" + p,
    ):
        return "test"
    if not p.startswith("crates/"):
        return "tool"
    if p.endswith("build.rs"):
        return "build"
    if re.search(r"pqc_scan_probe_|/probe_(command|resolver|transport)\.rs", p):
        return "optional"
    return "browser" if Path(p).suffix in {".js", ".css", ".html"} else "product"


class BoundaryError(Exception):
    pass


def direct_io(node):
    """Flag explicit standard-library I/O paths, including grouped imports."""
    if node.type not in {
        "use_declaration",
        "scoped_identifier",
        "scoped_type_identifier",
    }:
        return False
    return bool(
        re.search(rb"\bstd\s*::\s*(?:\{[\s\S]*?\b)?(?:fs|net|process)\b", node.text)
    )


def parse(path, source, parser):
    tree = parser.parse(source)
    compat = tree.root_node.has_error and path.endswith(".rs")
    if compat:
        repaired = re.sub(rb"&raw\b(?!\s+(?:const|mut)\b)", b"&r_w", source)
        tree = parser.parse(repaired.replace(b'unsafe extern "', b'       extern "'))
    if tree.root_node.has_error:
        raise ValueError("parse failed: " + path)
    functions = []
    pure = re.fullmatch(
        r"crates/pqc_scan_core/src/(?:domain/.+|application|risk|pipeline/application|migration/uses/(?:decisions|timing|history))\.rs",
        path,
    )

    def visit(node, module, kind, fn=None, depth=0, test=False):
        typ = node.type
        if pure and kind != "test" and direct_io(node):
            raise BoundaryError(
                f"direct I/O in {path} at line {node.start_point.row + 1}"
            )
        if typ == "mod_item":
            module += "::" + node.child_by_field_name("name").text.decode()
        if typ in FUNCTIONS:
            name = node.child_by_field_name("name")
            if not name and node.parent.type == "variable_declarator":
                name = node.parent.child_by_field_name("name")
            start = node.start_point.row + 1
            fn = dict(
                path=path,
                module=module,
                kind=kind,
                rust_test=test and typ == "function_item",
                name=name.text.decode() if name else "(anonymous)",
                start=start,
                lines=node.end_point.row + 2 - start,
                branches=0,
                arms=0,
                depth=0,
                keys=set(),
                calls=set(),
                closures=set(),
            )
            functions.append(fn)
            depth = 0
        if fn is not None:
            if typ in BRANCHES:
                depth += 1
                fn["branches"] += 1
                fn["arms"] += int(typ == "match_arm")
                fn["depth"] = max(depth, fn["depth"])
            if typ == "let_declaration":
                value = node.child_by_field_name("value")
                pattern = node.child_by_field_name("pattern")
                if value and value.type == "closure_expression" and pattern:
                    fn["closures"].add(pattern.text.decode())
            if typ in ("call_expression", "call"):
                callee = node.child_by_field_name("function")
                # Do not bind a qualified call such as diff::compare to
                # an unrelated local function named compare.
                if callee and (
                    callee.type != "scoped_identifier"
                    or callee.text.startswith(b"Self::")
                ):
                    match = re.search(rb"([a-zA-Z_]\w*)$", callee.text)
                    if match:
                        fn["calls"].add(match[1].decode())
            if (
                typ == "index_expression"
                and len(node.named_children) == 2
                and node.named_children[1].type == "string_literal"
            ):
                fn["keys"].add(node.named_children[1].text)
        child_kind = kind
        test_attr = False
        for child in node.named_children:
            if child.type in ("line_comment", "block_comment", "comment"):
                continue
            if child.type == "attribute_item":
                attr = re.sub(rb"\s+", b"", child.text)
                test_attr |= attr == b"#[test]"
                if attr in (b"#[cfg(test)]", b"#[test]"):
                    child_kind = "test"
                elif b"feature=" in attr and child_kind != "test":
                    child_kind = "optional"
                continue
            visit(child, module, child_kind, fn, depth, test_attr)
            test_attr = False
            child_kind = kind

    visit(tree.root_node, path, category(path))
    return functions, compat


def cycles(vertices, outgoing, incoming):
    """Label nontrivial strongly connected components by their smallest member."""
    visited = set()
    order = []
    for root in vertices:
        stack = [(root, False)]
        while stack:
            node, done = stack.pop()
            if done:
                order.append(node)
            elif node not in visited:
                visited.add(node)
                stack.append((node, True))
                stack.extend((n, False) for n in outgoing[node])
    labels = {}
    for root in reversed(order):
        if root not in visited:
            continue
        stack = [root]
        component = []
        while stack:
            node = stack.pop()
            if node in visited:
                visited.remove(node)
                component.append(node)
                stack.extend(incoming[node])
        if len(component) > 1:
            label = min(component)
            labels.update(dict.fromkeys(component, label))
    return labels


def shared_names(shared, functions):
    """Candidates for connascence of name, indexed by run-local function IDs."""
    for key, ids in sorted(shared.items()):
        if len(ids) > 1:
            yield dict(
                key_digest=key,
                functions=len(ids),
                files=len({functions[i]["path"] for i in ids}),
                crates=len({functions[i]["crate"] for i in ids}),
                ids=" ".join(map(str, sorted(ids))),
            )


def connect(functions):
    local = defaultdict(list)
    global_names = defaultdict(list)
    for i, f in enumerate(functions):
        local[f["path"], f["name"]].append(i)
        global_names[f["crate"], LANG[Path(f["path"]).suffix], f["name"]].append(i)
    edges = set()
    for i, f in enumerate(functions):
        for name in f.pop("calls") - f.pop("closures", set()):
            options = (
                local[f["path"], name]
                or global_names[f["crate"], LANG[Path(f["path"]).suffix], name]
            )
            if len(options) == 1:
                edges.add((i, options[0]))
    incoming = defaultdict(set)
    outgoing = defaultdict(set)
    for i, j in edges:
        outgoing[i].add(j)
        incoming[j].add(i)
    components = cycles(range(len(functions)), outgoing, incoming)
    for i, f in enumerate(functions):
        f.update(
            cycle=components.get(i, ""),
            fan_in=len(incoming[i]),
            fan_out=len(outgoing[i]),
            self_reference=i in outgoing[i],
            keys=len(f["keys"]),
        )
    return edges


def summarize(functions, edges, field, paths):
    groups = defaultdict(set)
    for p in paths:
        groups[p if field != "crate" else paths[p]["crate"]]
    for i, f in enumerate(functions):
        groups[f[field]].add(i)
    incoming = defaultdict(set)
    outgoing = defaultdict(set)
    internal = defaultdict(int)
    linked = set()
    for i, j in edges:
        a, b = functions[i][field], functions[j][field]
        if a != b:
            incoming[b].add(a)
            outgoing[a].add(b)
        elif i != j:
            internal[a] += 1
            linked.update([i, j])
    components = cycles(groups, outgoing, incoming)
    result = []
    for group, ids in sorted(groups.items()):
        rows = [functions[i] for i in ids]
        result.append(
            dict(
                unit=group,
                cycle=components.get(group, ""),
                functions=len(ids),
                function_lines=sum(f["lines"] for f in rows),
                branches=sum(f["branches"] for f in rows),
                depth=max((f["depth"] for f in rows), default=0),
                fan_in=len(incoming[group]),
                fan_out=len(outgoing[group]),
                internal_edges=internal[group],
                linked_functions=len(linked & ids),
                mutual=" ".join(sorted(incoming[group] & outgoing[group])),
            )
        )
    return result


def table(path, rows, fields=None):
    with path.open("x", encoding="utf-8", newline="") as out:
        writer = csv.DictWriter(out, fieldnames=fields or list(rows[0]))
        writer.writeheader()
        writer.writerows(rows)


def read_source(path):
    if (
        not path.is_file()
        or any(x.is_symlink() for x in (path, *path.parents))
        or not path.resolve().is_relative_to(Path.cwd())
        or path.stat().st_size > 16 * 1024 * 1024
    ):
        raise ValueError("unsafe source")
    with path.open("rb") as stream:
        data = stream.read(16 * 1024 * 1024 + 1)
    if len(data) > 16 * 1024 * 1024:
        raise ValueError("source grew during read")
    return data


def sources():
    import tree_sitter as ts
    import tree_sitter_rust
    import tree_sitter_javascript
    import tree_sitter_python

    parsers = {
        k: ts.Parser(ts.Language(m.language()))
        for k, m in zip(
            ["rust", "javascript", "python"],
            [tree_sitter_rust, tree_sitter_javascript, tree_sitter_python],
        )
    }
    files = {}
    functions = []
    names = (
        cmd(
            "git",
            "ls-files",
            "-z",
            "--cached",
            "--others",
            "--exclude-standard",
            "--",
            "crates",
            "scripts",
            "shell",
            "benchmark",
            "tests",
            ".agents/skills",
        )
        .rstrip("\x00")
        .split("\x00")
    )
    for p in sorted(set(names)):
        path = Path(p)
        if path.suffix not in LANG and path.suffix not in {
            ".sh",
            ".css",
            ".html",
            ".json",
            ".toml",
        }:
            continue
        if "/fixtures/" in p or re.match(
            "tests/quality/(expanded|corpus|task043-corpus)", p
        ):
            continue
        if not path.exists() and not path.is_symlink():
            continue
        data = read_source(path)
        crate = path.parts[1] if p.startswith("crates/") else path.parts[0]
        lang = LANG.get(path.suffix)
        rows, compat = parse(p, data, parsers[lang]) if lang else ([], False)
        for row in rows:
            row["crate"] = crate
        functions.extend(rows)
        files[p] = dict(
            crate=crate,
            kind=category(p),
            language=lang or "asset",
            lines=len(data.splitlines()),
            sha256=sha(data),
            compat=compat,
        )
    if not functions or not all(
        any(f["crate"] == c for f in functions)
        for c in ("pqc_scan_core", "pqc_scan_report", "pqc_scan_cli")
    ):
        raise ValueError("incomplete workspace inventory")
    return files, functions


def model(functions, root=MODEL):
    """Compare bilingual rule, decision and example links with test definitions."""
    tests = {(f["path"], f["name"]) for f in functions if f["rust_test"]}
    product = {(f["path"], f["name"]) for f in functions if f["kind"] == "product"}
    errors = []
    languages = []
    for suffix in [".md", ".ja.md"]:

        def read(name):
            return read_source(root / (name + suffix)).decode()

        rules = set(re.findall(r"^\| (DR-[A-Z]+-\d+) \|", read("domain-rules"), re.M))
        scenarios = set(re.findall(r"^## (SC\d+)\b", read("scenarios"), re.M))
        decisions = {}
        for key, body in re.findall(
            r"^\| (DT\d+) \| (.*)$", read("decision-tables"), re.M
        ):
            if key in decisions:
                errors.append("duplicate " + key)
            decisions[key] = set(re.findall(r"DR-[A-Z]+-\d+", body))
        if len(rules) != len(re.findall(r"^\| DR-", read("domain-rules"), re.M)) or len(
            scenarios
        ) != len(re.findall(r"^## SC", read("scenarios"), re.M)):
            errors.append("duplicate or invalid model ID")
        if not rules or not scenarios or not decisions:
            raise ValueError("missing model rows")
        mapping = {}
        for key, body in re.findall(
            r"^\| (DR-[A-Z]+-\d+) \| (.*)$", read("development-guide"), re.M
        ):
            if key in mapping:
                errors.append("duplicate " + key)
            contexts = sorted(set(re.findall(r"\bC[1-6]\b", body)))
            dt = sorted(set(re.findall(r"\bDT\d+", body)))
            sc = sorted(set(re.findall(r"\bSC\d+", body)))
            links = re.findall(r"\[`(\w+)`\]\(\.\./\.\./\.\./([^)]+\.rs)\)", body)
            if (
                not contexts
                or not dt
                or not sc
                or not links
                or len(links) != body.count(".rs)")
            ):
                errors.append("missing links " + key)
            for name, path in links:
                if (
                    (path, name) not in tests
                    or "/migration/scenarios/" in path
                    or path.endswith("/attribution.rs")
                ):
                    errors.append("missing product test " + name)
            mapping[key] = dict(
                contexts=contexts, decisions=dt, scenarios=sc, tests=links
            )
        if set(mapping) != rules:
            errors.append("rule coverage")
        if {s for row in mapping.values() for s in row["scenarios"]} != scenarios:
            errors.append("scenario coverage")
        inverse = defaultdict(set)
        for rule, row in mapping.items():
            for dt in row["decisions"]:
                inverse[dt].add(rule)
        if inverse != decisions:
            errors.append("decision coverage")
        languages.append(mapping)
    if languages[0] != languages[1]:
        errors.append("guide translations disagree")
    for path, name in [
        ("pqc_scan_core/src/migration/uses/mod.rs", "assess"),
        ("pqc_scan_core/src/migration/uses/decisions.rs", "evaluate"),
        ("pqc_scan_core/src/migration/uses/history.rs", "compare"),
        ("pqc_scan_report/src/use_report.rs", "artifacts"),
    ]:
        if ("crates/" + path, name) not in product:
            errors.append("missing product entry " + name)
    review = Path("crates/pqc_scan_core/src/application.rs")
    calls = ["use_report::artifacts("]
    if review.exists():
        calls.extend(["application::Review::start(", "review.assess_uses("])
        if any((str(review), name) not in product for name in ["start", "assess_uses"]):
            errors.append("missing shared review")
    else:
        # The original Phase 7 baseline predates the shared application entry point.
        calls.append("uses::assess(")
    for delivery in ["assess_command", "serve_migration"]:
        source = read_source(Path("crates/pqc_scan_cli/src", delivery + ".rs")).decode()
        if not all(call in source for call in calls):
            errors.append("missing delivery route " + delivery)
    return languages[0], errors


def compare(before, report, files):
    old = json.loads((before / "metrics.json").read_text())
    if old["violations"]:
        raise ValueError("baseline has unresolved violations")
    if any(old[k] != report[k] for k in ("method", "versions")):
        raise ValueError("incompatible methods or parsers")
    with (before / "path.csv").open(newline="") as f:
        prior = {row["unit"]: row for row in csv.DictReader(f)}
    if (
        len(prior) != old["files"]
        or sha((before / "path.csv").read_bytes()) != old["path_sha256"]
    ):
        raise ValueError("invalid baseline inventory")
    delta = []
    for path in sorted(set(prior) | set(files)):
        left = prior.get(path, {})
        right = files.get(path, {})
        metrics = {
            key: int(right.get(key, 0)) - int(left.get(key, 0))
            for key in (
                "lines",
                "functions",
                "branches",
                "depth",
                "fan_in",
                "fan_out",
                "internal_edges",
                "linked_functions",
            )
        }
        if not left:
            change = "added"
        elif not right:
            change = "removed"
        elif left["sha256"] != right["sha256"]:
            change = "modified"
        elif (
            any(metrics.values())
            or left.get("cycle") != right.get("cycle")
            or left.get("mutual") != right.get("mutual")
        ):
            change = "metrics_only"
        else:
            continue
        delta.append(dict(path=path, change=change, **metrics))
    return dict(
        files=delta,
        dependencies_changed=old["dependencies"] != report["dependencies"],
        model_changed=old["model"] != json.loads(json.dumps(report["model"])),
    )


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("output", type=Path)
    parser.add_argument("--before", type=Path)
    args = parser.parse_args()
    out = args.output
    out.mkdir()
    packages = json.loads(
        cmd(
            "cargo",
            "metadata",
            "--locked",
            "--offline",
            "--no-deps",
            "--format-version",
            "1",
        )
    )["packages"]
    graph, errors = dependencies(packages)
    files, functions = sources()
    mapping, issues = model(functions)
    errors.extend(issues)
    shared = defaultdict(set)
    for index, row in enumerate(functions):
        for key in row["keys"]:
            shared[sha(key)].add(index)
    table(
        out / "connascence.csv",
        list(shared_names(shared, functions)),
        ["key_digest", "functions", "files", "crates", "ids"],
    )
    edges = connect(functions)
    for i, fn in enumerate(functions):
        fn["id"] = i
    table(out / "functions.csv", functions)
    table(
        out / "edges.csv",
        [dict(caller=i, callee=j) for i, j in sorted(edges)],
        ["caller", "callee"],
    )
    for field in ["path", "module", "crate"]:
        totals = summarize(functions, edges, field, files)
        if field == "path":
            for row in totals:
                row.update(files[row["unit"]])
            inventory = {row["unit"]: row for row in totals}
        if field == "crate":
            for row in totals:
                name = row["unit"]
                row["fan_in"] = (
                    sum(name in deps for deps in graph.values())
                    if name in graph
                    else ""
                )
                row["fan_out"] = len(graph[name]) if name in graph else ""
                total = row["fan_in"] + row["fan_out"]
                row["instability"] = row["fan_out"] / total if total else ""
        table(out / (field + ".csv"), totals)
    report = dict(
        model=mapping,
        path_sha256=sha((out / "path.csv").read_bytes()),
        head=cmd("git", "rev-parse", "HEAD"),
        method=sha(Path(__file__).read_bytes()),
        versions={
            n: importlib.metadata.version(n)
            for n in [
                "tree-sitter",
                "tree-sitter-rust",
                "tree-sitter-javascript",
                "tree-sitter-python",
            ]
        },
        dependencies=graph,
        violations=errors,
        functions=len(functions),
        files=len(files),
    )
    if args.before is not None:
        report["comparison"] = compare(args.before, report, inventory)
    (out / "metrics.json").write_text(json.dumps(report, indent=2))
    print(len(files), len(functions), errors)
    return int(bool(errors))


def cli():
    try:
        return main()
    except BoundaryError as exc:
        print(exc, file=sys.stderr)
        return 1
    except Exception as exc:
        # Reserve exit 1 for a completed inventory with concrete violations.
        print("measurement failed", type(exc).__name__, file=sys.stderr)
        return 2


if __name__ == "__main__":
    sys.exit(cli())
