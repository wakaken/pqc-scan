import sys
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "scripts"))
import domain_boundaries as domain
sys.path.pop(0)


class DomainTests(unittest.TestCase):
    def test_selection_and_declarations_are_inward_only(self):
        target = domain.CORE + "walker"
        for module in ("file_selection", "migration::uses::declarations"):
            root = domain.CORE + module
            graph = {root: {target}}
            self.assertEqual(list(domain.violations(set(graph), graph)), [(root, target)])

    def test_typed_decisions_cannot_reach_json_through_an_alias_or_facade(self):
        import tree_sitter
        import tree_sitter_rust

        parser = tree_sitter.Parser(tree_sitter.Language(tree_sitter_rust.language()))
        for source in (b"use serde_json as wire;", b"use serde_json::{json, Value};",
                       b"fn f(_: &serde_json::Value) {}", b"fn f() { serde_json::json!({}); }"):
            self.assertTrue(list(domain.adapter_access(source, parser, typed=True)))
            self.assertFalse(list(domain.adapter_access(source, parser)))
        for source in (b"use serde::Serialize;", b'const KEY: &str = "serde_json";'):
            self.assertFalse(list(domain.adapter_access(source, parser, typed=True)))
        for source in domain.TYPED:
            root = domain.CORE + source
            helper = domain.CORE + "helper"
            target = domain.CORE + "migration::uses::declarations"
            graph = {root: {helper}, helper: {target}}
            self.assertEqual(list(domain.violations(set(graph), graph)), [(root, helper, target)])

    def test_facade_cannot_hide_file_adapter_from_history(self):
        history = domain.CORE + "migration::uses::history"
        facade = domain.CORE + "migration::uses"
        adapter = facade + "::files"
        projection = facade + "::projection"
        graph = {facade: {adapter, projection}, history: {projection}}
        self.assertEqual(list(domain.violations(set(graph), graph)), [])
        graph[history].add(facade)
        self.assertEqual(list(domain.violations(set(graph), graph)), [(history, facade, adapter)])

    def test_new_domain_module_and_nested_adapters(self):
        root = domain.CORE + "domain::policy"
        target = domain.CORE + "pipeline::filesystem"
        graph = {root: {target, domain.CORE + "pipeline_stats"}}
        self.assertEqual(list(domain.violations(set(graph), graph)), [(root, target)])

    def test_graph_failure_is_not_compliance(self):
        for graph in ["", '"pqc_scan_core" -> "other" [label="uses"]', 'a -> b [label="uses"]']:
            with self.assertRaises(ValueError):
                domain.read_graph(graph)

    def test_explicit_adapter_access_including_grouped_imports(self):
        import tree_sitter
        import tree_sitter_rust

        parser = tree_sitter.Parser(tree_sitter.Language(tree_sitter_rust.language()))
        for code in [
            b"use std::{fs as disk, path::Path};",
            b"fn f(){ std::/* comment */fs::read(p); }",
            b"fn f(){ bounded::/* comment */read(p, limit); }",
            b"fn f(){ crate::safe_read::read(root, p, 2); }",
            b"fn f(){ crate::pipeline::filesystem::run(); }",
            b"use crate::{migration::uses::{files as inputs, input}, policy};",
            b"use super::files;",
            b"fn f(){ super::MigrationContext::read(p); }",
            b"fn f(){ super::SavedEvidence::read(p, format); }",
            b"fn f(){ SavedEvidence::read_with_knowledge(p, format, kb, date); }",
            b"fn f(){ crate::migration::SavedEvidence::read_with_knowledge_at_collection(p, format, kb); }",
            b"fn f(){ super::read_inventory(path); }",
            b"use crate::migration::uses::{read_context, read_previous};",
            b"fn f(){ super::super::uses::files::read_previous(path); }",
            b"use std::r#process as proc;",
            b"fn f(){ bounded::read(path, limit); }",
            b"use super::bounded::{digest, read as load};",
            b"fn f(){ std::process::exit(1); }",
        ]:
            self.assertEqual(list(domain.adapter_access(code, parser)), [1])
        for code in [
            b"fn f(){ bounded::digest(bytes); }",
            b"fn f(){ SavedEvidence::from_bytes(bytes, format); }",
            b"fn f(){ super::MigrationContext::from_bytes(bytes); }",
            b"fn f(){ SavedEvidence::read_only_metadata(); }",
            b'const NAME: &str = "bounded::read";',
            b"// use std::fs;",
            b"use crate::{domain::files, migration::uses::input};",
            b"use std::{collections::BTreeMap as fs, str};",
        ]:
            self.assertEqual(list(domain.adapter_access(code, parser)), [])
        with self.assertRaises(ValueError):
            list(domain.adapter_access(b"fn f(", parser))

    def test_missing_graph_links_and_truncation(self):
        roots = [domain.CORE + n for n in domain.ROOTS + ("migration::uses::files",)]
        graph = ["digraph {"]
        graph += [f'"{n}" [label="mod"];' for n in roots]
        graph += [f'"{roots[0]}" -> "{n}" [label="uses"];' for n in roots[1:]]
        domain.read_graph("\n".join(graph + ["}"]))
        for broken in (graph, graph[:-1]+["}"]):
            with self.assertRaises(ValueError):
                domain.read_graph("\n".join(broken))

    def test_child_module_cannot_bypass_root(self):
        for name in ("domain", "migration::uses::projection::child"):
            root = domain.CORE + name
            target = domain.CORE + "walker"
            self.assertEqual(list(domain.violations({root, target}, {root: {target}})),
                             [(root, target)])
        self.assertFalse(domain.decision_module("migration::uses::projection_helper"))

    def test_inventory_projection_and_generation_do_not_read_inputs(self):
        for module in ("migration::native", "migration::context::generation"):
            root = domain.CORE + module
            adapter = domain.CORE + "migration::uses::files"
            self.assertEqual(list(domain.violations({root, adapter}, {root: {adapter}})),
                             [(root, adapter)])
