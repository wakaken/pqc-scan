"""Check transitive core dependencies in a checked architecture measurement."""

import argparse
import csv
import json
import re
import sys
from collections import defaultdict, deque
from pathlib import Path

import architecture
import quality

CORE = "pqc_scan_core::"
ROOTS = (
    "domain::findings",
    "file_selection",
    "risk",
    "policy",
    "migration::decision",
    "migration::native",
    "migration::context::generation",
    "migration::evidence",
    "migration::knowledge",
    "migration::uses::input",
    "migration::uses::declarations",
    "migration::uses::timing",
    "migration::uses::decisions",
    "migration::uses::history",
    "migration::uses::projection",
)
TYPED = ("migration::uses::decisions", "migration::uses::timing")
WIRE = tuple("migration::uses::" + name for name in (
    "input", "declarations", "projection", "history"
))
OUTER = (
    "application",
    "pipeline",
    "walker",
    "safe_read",
    "safe_output",
    "migration::uses::files",
)
NODE = re.compile(r'^\s*"([^"]+)"\s+\[label=')
EDGE = re.compile(r'^\s*"([^"]+)" -> "([^"]+)" \[label="uses"')


def read_graph(graph):
    nodes = set()
    edges = defaultdict(set)
    for line in graph.splitlines():
        if match := EDGE.match(line):
            edges[match[1]].add(match[2])
        elif "->" in line:
            raise ValueError("unrecognized dependency")
        elif match := NODE.match(line):
            nodes.add(match[1])
    required = {CORE + name for name in ROOTS + ("migration::uses::files",)}
    endpoints = set(edges).union(*edges.values())
    if not graph.rstrip().endswith("}") or not required <= endpoints <= nodes:
        raise ValueError("incomplete core graph")
    return nodes, edges


def in_modules(name, roots):
    return name in roots or name.startswith(tuple(root + "::" for root in roots))


def decision_module(name):
    return in_modules(name, ("domain", *ROOTS))


def violations(nodes, edges):
    """Give one shortest witness per forbidden destination and domain root."""
    roots = {node for node in nodes if decision_module(node.removeprefix(CORE))}
    for root in sorted(roots):
        typed = in_modules(root.removeprefix(CORE), TYPED)
        queue = deque([(root,)])
        seen = {root}
        while queue:
            path = queue.popleft()
            for node in sorted(set(edges.get(path[-1], ())) - seen):
                seen.add(node)
                route = path + (node,)
                name = node.removeprefix(CORE)
                if in_modules(name, OUTER) or (typed and in_modules(name, WIRE)):
                    yield route
                else:
                    queue.append(route)


def path_tokens(node):
    # Expand grouped imports without crossing sibling paths. Treat comments
    # like whitespace and retain raw identifiers as their actual Rust names.
    if node.type in {"line_comment", "block_comment"}:
        return
    if not node.children:
        yield node.text.decode().removeprefix("r#")
        return
    for child in node.children:
        yield from path_tokens(child)


def paths(tokens, prefix=()):
    current = []
    alias = False
    for token in tokens:
        if token == "{":
            yield from paths(tokens, prefix + tuple(current))
            current = []
        elif token in {",", "}", ";"}:
            if current:
                yield prefix + tuple(current)
            if token == "}":
                return
            current = []
            alias = False
        elif token == "as":
            alias = True
        elif not alias and token not in {"pub", "use", "::", "(", ")"}:
            current.append(token)
    if current:
        yield prefix + tuple(current)


# Include publicly re-exported input adapters as well as their defining modules.
INPUT_ADAPTERS = (*OUTER, "files", "read_context", "read_inventory", "read_previous")
EXTERNAL_ADAPTERS = {
    "std": ("fs", "net", "process"),
    "bounded": ("read",),
    "SavedEvidence": ("read", "read_with_knowledge", "read_with_knowledge_at_collection"),
    "MigrationContext": ("read",),
}


def forbidden_path(path):
    for i, segment in enumerate(path):
        roots = (INPUT_ADAPTERS if segment in {"crate", "super", "uses"}
                 else EXTERNAL_ADAPTERS.get(segment, ()))
        if roots and in_modules("::".join(path[i + 1:]), roots):
            return True
    return False


def adapter_access(source, parser, *, typed=False):
    """Find explicit adapter uses even where cargo-modules elides external crates."""
    root = parser.parse(source).root_node
    if root.has_error:
        raise ValueError("invalid decision source")
    pending = [root]
    while pending:
        node = pending.pop()
        if typed and node.type in {"identifier", "type_identifier"}:
            if node.text.removeprefix(b"r#") == b"serde_json":
                yield node.start_point.row + 1
                continue
        if node.type in {"use_declaration", "scoped_identifier", "scoped_type_identifier"}:
            accesses = paths(path_tokens(node))
            if any(forbidden_path(path) or (typed and "serde_json" in path)
                   for path in accesses):
                yield node.start_point.row + 1
                continue
        pending.extend(node.named_children)


def direct_access(files):
    import tree_sitter
    import tree_sitter_rust

    parser = tree_sitter.Parser(tree_sitter.Language(tree_sitter_rust.language()))
    root = Path("crates/pqc_scan_core/src")
    for name in sorted(files):
        path = Path(name)
        module = "::".join(path.relative_to(root).with_suffix("").parts)
        # context.rs declares generation.rs with an explicit #[path] attribute.
        if module == "migration::generation":
            module = "migration::context::generation"
        if decision_module(module.removesuffix("::mod")):
            source = quality.read_source(path)
            if quality.sha(source) != files[name]:
                raise ValueError("source changed during inspection")
            typed = in_modules(module.removesuffix("::mod"), TYPED)
            for line in sorted(set(adapter_access(source, parser, typed=typed))):
                yield name, line


def verified_sources(folder):
    with (folder / "inventory/path.csv").open(newline="") as stream:
        files = {r["unit"]: r["sha256"] for r in csv.DictReader(stream)}
    current = {
        str(p): quality.sha(quality.read_source(p))
        for p in Path("crates/pqc_scan_core/src").rglob("*.rs")
    }
    covered = {
        p: digest for p, digest in files.items()
        if p.startswith("crates/pqc_scan_core/src/") and p.endswith(".rs")
    }
    if not current or current != covered:
        raise ValueError("core source mismatch")
    return current


def check(folder):
    receipt = architecture.verify_baseline(folder)
    if receipt["mode"] != "checked":
        raise ValueError("checked measurement required")
    current = verified_sources(folder)
    graph = (folder / "core.dot").read_text()
    nodes, edges = read_graph(graph)
    cycles = architecture.module_cycles(graph)
    if cycles != receipt["core_cycle_members"]:
        raise ValueError("cycle inventory mismatch")
    paths = list(violations(nodes, edges))
    direct = list(direct_access(current))
    print(json.dumps(dict(nodes=len(nodes), edges=sum(map(len, edges.values())),
                          cycles=cycles, forbidden=paths, direct=direct), sort_keys=True))
    return int(bool(paths or cycles or direct))


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("folder", type=Path)
    args = parser.parse_args()
    try:
        return check(args.folder)
    except (ImportError, OSError, ValueError, KeyError, TypeError, csv.Error) as error:
        print(f"unusable architecture evidence ({type(error).__name__})", file=sys.stderr)
        return 2


if __name__ == "__main__":
    sys.exit(main())
