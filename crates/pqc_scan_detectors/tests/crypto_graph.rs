use pqc_scan_core::{
    crypto_graph::{Graph, Kind, Reason, Relation},
    Detector, ScannableFile,
};
use pqc_scan_detectors::GraphCollector;
use pqc_scan_rules::RuleSet;
use std::path::Path;
const CONFIG: &str = "export const ALG='RS256';";
const SIGN:&str="import jwt from 'jsonwebtoken'; import {ALG} from './config'; export function signToken(p,k){return jwt.sign(p,k,{algorithm:ALG})}";
const SEND: &str =
    "import {signToken as issue} from './sign'; export function send(p,k){return issue(p,k)}";
const RETRY: &str =
    "import {signToken} from './sign'; export function retry(p,k){return signToken(p,k)}";
const VERIFY:&str="import jwt from 'jsonwebtoken';export function check(t,k){return jwt.verify(t,k,{algorithms:['RS256']})}";
fn graph(files: &[(&str, &str)]) -> Graph {
    let root = Path::new("payments");
    let collector = GraphCollector::new(root);
    let rules = RuleSet::default();
    for &(path, src) in files {
        let file = ScannableFile::from_bytes(root.join(path), src.as_bytes().to_vec());
        assert!(collector.detect(&file, &rules).unwrap().is_empty());
    }
    collector.finish().unwrap()
}
fn paths(g: &Graph, label: &str, reverse: bool) -> Vec<String> {
    let start = g.points.iter().position(|n| n.label == label).unwrap();
    let mut paths = g
        .trace(start, reverse)
        .unwrap()
        .paths
        .into_iter()
        .map(|p| {
            p.iter()
                .map(|&i| g.points[i].label.as_str())
                .collect::<Vec<_>>()
                .join("/")
        })
        .collect::<Vec<_>>();
    paths.sort();
    paths
}
#[test]
fn dt30_dt32_payment_paths_keep_settings_and_business_counts_separate() {
    for ext in ["js", "ts", "tsx"] {
        let files = [
            ("config", CONFIG),
            ("sign", SIGN),
            ("send", SEND),
            ("retry", RETRY),
            ("verify", VERIFY),
            ("extra", "const text='RS256'"),
        ]
        .map(|(n, s)| (format!("{n}.{ext}"), s));
        let mut input = files
            .iter()
            .map(|(n, s)| (n.as_str(), *s))
            .collect::<Vec<_>>();
        let g = graph(&input);
        assert_eq!(g.specifications("RS256").len(), 2);
        assert_eq!(
            paths(&g, "ALG", true),
            ["ALG/signToken/retry", "ALG/signToken/send"]
        );
        assert_eq!(
            paths(&g, "send", false),
            [
                "send/signToken/ALG/RS256",
                "send/signToken/jwt.sign/jsonwebtoken"
            ]
        );
        assert!(!g.points.iter().any(|n| n.kind == Kind::Use));
        assert!(g.edges.iter().all(|e| !e.evidence.is_empty()));
        assert!(g.stops.is_empty());
        input.reverse();
        assert_eq!(g, graph(&input));
    }
}
#[test]
fn dt31_unknown_dispatch_does_not_create_an_edge() {
    for src in [
        "export function retry(p,k){return handlers[name](p,k)}",
        "import {signToken} from './sign';function retry(signToken){return signToken(p,k)}",
        "import {signToken} from './sign';signToken=other;signToken(p,k)",
    ] {
        let g = graph(&[
            ("config.ts", CONFIG),
            ("sign.ts", SIGN),
            ("send.ts", SEND),
            ("retry.ts", src),
        ]);
        assert_eq!(paths(&g, "ALG", true), ["ALG/signToken/send"]);
        assert!(g
            .stops
            .iter()
            .any(|s| matches!(s.reason, Reason::Dynamic | Reason::Ambiguous)));
    }
    let g = graph(&[
        ("config.ts", CONFIG),
        ("config.js", CONFIG),
        ("sign.ts", SIGN),
    ]);
    assert!(g.specifications("RS256").is_empty());
    assert!(g.stops.iter().any(|s| s.reason == Reason::Ambiguous));
}
#[test]
fn unsupported_configuration_and_namespace_mutations_keep_uncertainty() {
    for config in [
        "export let ALG='RS256'",
        "export const ALG=runtime()",
        "export const ALG='RS256'; ALG='other'",
    ] {
        let g = graph(&[("config.ts", config), ("sign.ts", SIGN)]);
        assert!(g.specifications("RS256").is_empty());
        assert!(!g.stops.is_empty());
    }
    for prefix in ["jwt.sign=other;", "jwt.verify=other;"] {
        let g = graph(&[
            ("sign.ts", &format!("{prefix}{SIGN}")),
            ("config.ts", CONFIG),
        ]);
        assert!(g.specifications("RS256").is_empty());
    }
}
#[test]
fn same_line_calls_and_cycle_keep_distinct_evidence() {
    let g=graph(&[("config.ts",CONFIG),("sign.ts",SIGN),("main.ts","import {signToken} from './sign';function send(){send();signToken(p,k);signToken(p,k)}")]);
    assert_eq!(
        g.edges
            .iter()
            .filter(|e| e.kind == Relation::Calls && g.points[e.to].label == "signToken")
            .count(),
        2
    );
    let start = g.points.iter().position(|n| n.label == "send").unwrap();
    assert!(g.trace(start, false).unwrap().cycles.contains(&start));
}
#[test]
fn import_evidence_stays_local_and_type_only_names_do_not_bind() {
    let g = graph(&[("a.ts", SIGN), ("b.ts", SIGN), ("config.ts", CONFIG)]);
    for e in g.edges.iter().filter(|e| e.kind == Relation::Imports) {
        assert_eq!(g.points[e.from].site.as_ref(), e.evidence.first());
    }
    let default = SIGN.replace("export function", "export /*doc*/ default function");
    let g = graph(&[
        ("sign.ts", &default),
        ("send.ts", SEND),
        ("config.ts", CONFIG),
    ]);
    assert!(!g.points.iter().any(|p| p.label == "send"));
    for src in [
        "import {type sign} from 'jsonwebtoken';sign(p,k,{algorithm:'RS256'})",
        "import type jwt from 'jsonwebtoken';jwt.sign(p,k,{algorithm:'RS256'})",
    ] {
        assert!(graph(&[("x.ts", src)]).points.is_empty());
    }
}
#[test]
fn indirect_selection_is_reported() {
    for src in [
        "(flag?signToken:other)(p,k)",
        "const f=flag?signToken:other;f(p,k)",
        "const f=(flag?signToken:other);f(p,k)",
    ] {
        let g = graph(&[("x.ts", src)]);
        assert!(g.stops.iter().any(|s| s.reason == Reason::Dynamic));
    }
}
#[test]
fn duplicate_module_bindings_are_ambiguous() {
    for src in [
        "import {signToken} from './a';import {signToken} from './sign';signToken(p,k)",
        "export const ALG='RS256';export const ALG='RS256';",
    ] {
        let g = graph(&[("x.ts", src)]);
        assert!(g.stops.iter().any(|s| s.reason == Reason::Ambiguous));
    }
}

#[test]
fn file_limits_preserve_known_relationships_and_mark_only_overflow() {
    for size in [65535, 65536, 65537] {
        let input = format!("{CONFIG}{}", " ".repeat(size - CONFIG.len()));
        let g = graph(&[("config.ts", &input), ("sign.ts", SIGN)]);
        assert_eq!(g.truncated, size > 65536);
        assert_eq!(g.specifications("RS256").is_empty(), size > 65536);
        assert!(g.points.iter().any(|p| p.kind == Kind::Api));
    }
    for count in [127, 128, 129] {
        let src = format!(
            "import {{signToken}} from './sign'; function issue(){{ {} }}",
            "signToken(p,k);".repeat(count)
        );
        let g = graph(&[("config.ts", CONFIG), ("sign.ts", SIGN), ("send.ts", &src)]);
        assert_eq!(g.truncated, count > 128);
        assert_eq!(
            g.edges
                .iter()
                .filter(|e| g.points[e.to].label == "signToken")
                .count(),
            count.min(128)
        );
    }
}

#[test]
fn local_settings_keep_the_reference_and_reject_mutation_or_overrides() {
    let inspect = |body: &str| {
        graph(&[(
            "x.ts",
            &format!("import jwt from 'jsonwebtoken'; function issue(p,k){{{body}}}"),
        )])
    };
    for body in [
        "const opts={algorithms:['HS256','RS256']}; return jwt.verify(p,k,opts)",
        "const opts={algorithm:'HS256', noTimestamp}; return jwt.sign(p,k,opts)",
        "const opts='HS256';return jwt.sign(p,k,{algorithm:opts})",
    ] {
        let g = inspect(body);
        assert!(paths(&g, "issue", false).contains(&"issue/opts/HS256".to_string()));
        assert_eq!(
            g.edges
                .iter()
                .find(|e| e.kind == Relation::Reads)
                .unwrap()
                .evidence
                .len(),
            3
        );
    }
    let shorthand = inspect("const algorithm='HS256';jwt.sign(p,k,{algorithm})");
    assert!(paths(&shorthand, "issue", false).contains(&"issue/algorithm/HS256".to_string()));
    for body in [
        "const opts={algorithm:'HS256'}; mutate(opts); jwt.sign(p,k,opts)",
        "const opts={algorithm:'HS256'};opts.algorithm='RS256';jwt.sign(p,k,opts)",
        "const opts={algorithm:'HS256'}; const alias=opts; jwt.sign(p,k,opts)",
        "jwt.sign(p,k,{algorithm:'HS256',...other})",
        "jwt.sign(p,k,{algorithm:'HS256',header:{alg:'RS256'}})",
        "jwt.sign(p,k,{algorithm:'HS256',header})",
        "jwt.sign(p,k,{algorithm:'HS256',algorithm})",
    ] {
        let g = inspect(body);
        assert!(!g.points.iter().any(|p| p.kind == Kind::Scheme), "{body}");
        assert!(!g.stops.is_empty());
    }
}

#[test]
fn methods_and_inline_callbacks_have_distinct_call_sites() {
    let g = graph(&[
        ("sign.ts", SIGN),
        ("config.ts", CONFIG),
        (
            "client.ts",
            r#"
        import {signToken} from './sign';
        class Mailer {
            issue(){return signToken(p,k)}
            schedule(){queue(() => signToken(p,k))}
            shadow(signToken){return signToken(p,k)}
        }
        const send = () => signToken(p,k);
        "#,
        ),
    ]);
    assert_eq!(
        paths(&g, "ALG", true),
        [
            "ALG/signToken/issue",
            "ALG/signToken/send",
            "ALG/signToken/…"
        ]
    );
    assert!(g.stops.iter().any(|s| s.reason == Reason::Ambiguous));
    let explicit = graph(&[
        ("sign.ts", SIGN),
        ("config.ts", CONFIG),
        (
            "client.ts",
            "import {signToken} from './sign.js'; queue(() => signToken(p,k))",
        ),
    ]);
    assert!(explicit
        .stops
        .iter()
        .any(|s| s.reason == Reason::Unavailable));
    assert_eq!(paths(&explicit, "ALG", true), ["ALG/signToken"]);
}

#[test]
fn jwt_module_forms_and_verify_callbacks_require_proven_bindings() {
    for prefix in [
        "const jwt=require('jsonwebtoken'); const {verify:check}=jwt;",
        "const {verify:check}=require('jsonwebtoken');",
        "import jwt from 'jsonwebtoken';const {verify:check}=jwt;",
        "import {verify as check} from 'jsonwebtoken';",
    ] {
        let src =
            format!("{prefix} function review(){{check(p,k,{{algorithms:['RS256','HS256']}},cb)}}");
        let g = graph(&[("check.js", &src)]);
        assert_eq!(
            paths(&g, "review", false),
            [
                "review/HS256",
                "review/RS256",
                "review/jwt.verify/jsonwebtoken"
            ],
            "{prefix}"
        );
    }
    for src in [
        "require=other;const jwt=require('jsonwebtoken');jwt.verify(t,k,{algorithms:['RS256']})",
        "const jwt=require('jsonwebtoken'); const bag={jwt}; bag.jwt.verify=other;jwt.verify(t,k,{algorithms:['RS256']})",
        "const {sign}=require('jsonwebtoken'); function x({sign=other}){sign(t,k,{algorithm:'RS256'})}",
        "function review(require){const jwt=require('jsonwebtoken'); jwt.verify(t,k,{algorithms:['RS256']})}",
        "const {sign}=require('other');sign(t,k,{algorithm:'RS256'})",
        "import jwt from 'jsonwebtoken'; const {sign}=jwt; sign=other;sign(p,k,{algorithm:'RS256'})",
        "const jwt=require('jsonwebtoken');jwt.verify=other;jwt.verify(t,k,{algorithms:['RS256']})",
        "import jwt from 'jsonwebtoken'; const {nested:{sign}}=jwt;sign(t,k,{algorithm:'RS256'})",
        "import jwt from 'jsonwebtoken'; use(jwt);jwt.sign(t,k,{algorithm:'RS256'})",
    ] {
        let g=graph(&[("x.js",src)]);
        assert!(g.edges.is_empty(),"{src}");
    }
}
#[test]
fn type_qualifiers_are_not_runtime_namespace_escapes() {
    let g=graph(&[("x.ts","import * as jwt from 'jsonwebtoken'; class C { check(options:jwt.VerifyOptions){return new Promise(resolve=>jwt.verify(t,k,options,resolve))}}")]);
    assert_eq!(paths(&g, "…", false), ["…/jwt.verify/jsonwebtoken"]);
    assert!(!g.points.iter().any(|p| p.kind == Kind::Scheme));
}

#[test]
fn language_paths_are_bound_to_the_definition_and_stop_on_uncertain_dispatch() {
    let cases: serde_json::Value =
        serde_json::from_str(include_str!("fixtures/graph-languages.json")).unwrap();
    for case in cases.as_array().unwrap() {
        let names = case["paths"].as_array().unwrap();
        let files = case["files"].as_object().unwrap();
        let mut input: Vec<_> = names
            .iter()
            .map(|v| {
                let path = v.as_str().unwrap();
                (path, files[path].as_str().unwrap())
            })
            .collect();
        let g = graph(&input);
        let scheme = case["scheme"].as_str().unwrap();
        let api = case["api"].as_str().unwrap();
        assert_eq!(g.specifications(scheme).len(), 2, "{} {g:?}", input[2].0);
        assert_eq!(paths(&g, "ALG", true), ["ALG/sign/send"], "{}", input[2].0);
        let forward = paths(&g, "send", false);
        assert!(forward.contains(&format!("send/sign/ALG/{scheme}")));
        assert!(forward
            .iter()
            .any(|p| p.starts_with(&format!("send/sign/{api}/"))));
        assert!(g.points.iter().all(|p| p.kind != Kind::Use));
        assert!(g.stops.is_empty(), "{} {:?}", input[2].0, g.stops);
        assert!(forward.contains(&format!(
            "send/sign/{api}/{}",
            case["library"].as_str().unwrap()
        )));
        let retry = input[2].1.replace("send", "retry").replace("Send", "Retry");
        let retry_path = input[2].0.replace("send", "retry").replace("Send", "Retry");
        let mut both = input.clone();
        both.push((&retry_path, &retry));
        let g = graph(&both);
        assert_eq!(
            paths(&g, "ALG", true),
            ["ALG/sign/retry", "ALG/sign/send"],
            "{}",
            input[2].0
        );
        both.reverse();
        assert_eq!(g, graph(&both));
        let mut shadow = input.clone();
        shadow[1].1 = case["shadow"].as_str().unwrap();
        let g = graph(&shadow);
        assert!(
            !g.edges.iter().any(|e| e.kind == Relation::Reads),
            "{} {g:?}",
            input[1].0
        );
        assert!(!g.stops.is_empty());
        for key in ["ambiguous", "dynamic"] {
            input[2].1 = case[key].as_str().unwrap();
            let g = graph(&input);
            assert_eq!(paths(&g, "ALG", true), ["ALG/sign"], "{} {key}", input[2].0);
            assert!(
                g.stops
                    .iter()
                    .any(|s| s.site.as_ref().is_some_and(|s| s.path == input[2].0)),
                "{} {key}",
                input[2].0
            );
        }
    }
}

#[test]
fn foreign_candidates_replaced_loaders_and_shadowed_receivers_do_not_bind() {
    for (name, src) in [
        (
            "send.c",
            "#include \"sign\"\nint send(){return signToken();}",
        ),
        (
            "send.php",
            "<?php require_once 'sign'; function send(){return signToken();}",
        ),
        (
            "send.ts",
            "import {sign} from './sign.py'; export function send(){return sign()}",
        ),
        (
            "send.rb",
            "def require_relative(x)\nend\nrequire_relative 'sign'\ndef send()\n sign()\nend",
        ),
        (
            "send.go",
            "package pay\nfunc send(k, sign func()){sign()}\n",
        ),
        (
            "Send.java",
            "class Send { F Sign; Object send(){return Sign.sign();} }",
        ),
        (
            "Send.cs",
            "class Send { F Sign; object send(){return Sign.sign();} }",
        ),
        ("sub/send.rs", "use crate::sign::sign; fn send(){sign();}"),
        (
            "sub/send.py",
            "from sign import sign\ndef send(): return sign()",
        ),
    ] {
        let g=graph(&[(name,src),("sign.ts",SIGN),("config.ts",CONFIG),
            ("Sign.java","import java.security.Signature; class Sign {static Object sign(){return Signature.getInstance(\"SHA256withRSA\");}}"),
            ("sign.rb","require 'jwt'\ndef sign()\n JWT.encode(p,k,'RS256')\nend"),
            ("sign.go","package pay\nimport \"crypto/rsa\"\nfunc sign(){rsa.SignPSS(r,k,h,p,o)}\n"),
            ("sub/sign.rs","use jsonwebtoken::Header; pub fn sign(){ Header::new(x); }"),
            ("sub/sign.py","import jwt\ndef sign(): return jwt.encode(p,k,'RS256')"),
            ("sign.py","import jwt\ndef sign(): return jwt.encode(p,k,'RS256')"),
            ("Sign.cs","using System.Security.Cryptography; class Sign {public static void sign(RSA rsa){rsa.SignData(p,h,o);}}")]);
        assert!(!g.points.iter().any(|p| p.label == "send"), "{name}");
        assert!(
            g.stops
                .iter()
                .any(|s| s.site.as_ref().is_some_and(|p| p.path == name)),
            "{name}"
        );
    }
    for input in [
        vec![
            ("jwt.py", "def encode(p,k,a): pass"),
            (
                "app.py",
                "import jwt\ndef sign(): return jwt.encode(p,k,'RS256')",
            ),
        ],
        vec![(
            "sign.rb",
            "require 'jwt'\nJWT = Other\ndef sign()\n JWT.encode(p,k,'RS256')\nend",
        )],
    ] {
        let g = graph(&input);
        assert!(g.points.is_empty());
        assert!(!g.stops.is_empty());
    }
}

#[test]
fn duplicate_package_definitions_and_cycles_are_explicit() {
    let signer = "package pay\nimport \"crypto/rsa\"\nfunc sign(){rsa.SignPKCS1v15(nil,k,ALG,p)}\n";
    let config = "package pay\nimport \"crypto\"\nconst ALG=crypto.SHA256\n";
    let input = [
        ("sign.go", signer),
        ("config.go", config),
        ("send.go", "package pay\nfunc send(){send();sign()}\n"),
    ];
    let g = graph(&input);
    let send = g.points.iter().position(|p| p.label == "send").unwrap();
    assert!(g.trace(send, false).unwrap().cycles.contains(&send));
    for (file, other) in [("duplicate.go", config), ("other.go", signer)] {
        let mut files = input.to_vec();
        files.push((file, other));
        let g = graph(&files);
        assert!(g.stops.iter().any(|s| s.reason == Reason::Ambiguous));
        assert!(!g
            .points
            .iter()
            .any(|p| p.label == if other == signer { "send" } else { "ALG" }));
    }
    let src = format!("package pay\nfunc send(){{{}}}\n", "sign();".repeat(129));
    let g = graph(&[input[0], input[1], ("send.go", &src)]);
    assert!(g.truncated && g.stops.iter().any(|s| s.reason == Reason::Limit));
}

#[test]
fn openssl_key_generation_links_each_call_but_only_the_explicit_selector() {
    let cases: serde_json::Value =
        serde_json::from_str(include_str!("fixtures/graph-languages.json")).unwrap();
    for case in cases
        .as_array()
        .unwrap()
        .iter()
        .filter(|c| c["library"] == "OpenSSL")
    {
        let path = |index: usize| case["paths"][index].as_str().unwrap();
        let source = |index| case["files"][path(index)].as_str().unwrap();
        let g = graph(&[
            (path(0), source(0)),
            (path(1), case["protected"].as_str().unwrap()),
            (path(2), case["cli_caller"].as_str().unwrap()),
            (path(3), source(3)),
        ]);
        assert!(g.stops.is_empty(), "{:?}", g.stops);
        let forward = paths(&g, "send", false);
        for (api, line) in [
            ("EVP_PKEY_CTX_new_id", 4),
            ("EVP_PKEY_keygen_init", 6),
            ("EVP_PKEY_keygen", 7),
        ] {
            assert!(forward.contains(&format!("send/sign/{api}/OpenSSL")));
            assert_eq!(paths(&g, api, true), [format!("{api}/sign/send")]);
            let edge = g
                .edges
                .iter()
                .find(|e| g.points[e.to].label == api)
                .unwrap();
            assert_eq!(edge.evidence[0].line, line);
            assert_eq!(edge.evidence[0].path, path(1));
        }
        assert_eq!(paths(&g, "RSA", true), ["RSA/sign/send"]);
        assert_eq!(g.specifications("RSA").len(), 1);
        assert_eq!(g.specifications("RSA").first().unwrap().line, 4);
        assert_eq!(g.specifications("SHA256").len(), 2);
        assert!(!paths(&g, "check", false)
            .iter()
            .any(|p| p.ends_with("/RSA")));
    }
}

#[test]
fn openssl_key_generation_requires_a_visible_api_and_resolved_context() {
    for file in ["test.c", "test.cpp"] {
        for prefix in [
            "",
            "#include <openssl/evp.h>\n#define EVP_PKEY_keygen(a,b) fake(a,b)\n",
            "#include <openssl/evp.h>\nint EVP_PKEY_keygen(void *ctx, void *out){return 0;}\n",
            "#include <openssl/evp.h>\nint (*EVP_PKEY_keygen)(void*,void*);\n",
        ] {
            let code =
                format!("{prefix}int f(void *ctx, void *out){{return EVP_PKEY_keygen(ctx,out);}}");
            let g = graph(&[(file, &code)]);
            assert!(
                !g.points.iter().any(|p| p.kind == Kind::Api),
                "{file} {prefix}"
            );
            assert!(!g.stops.is_empty());
        }
        for body in [
            "EVP_PKEY_CTX_new_id(id,NULL);",
            "enum { EVP_PKEY_RSA=1 }; EVP_PKEY_CTX_new_id(EVP_PKEY_RSA,NULL);",
            "EVP_PKEY_CTX_new_id(EVP_PKEY_RSA);",
            "EVP_PKEY_keygen_init(ctx);",
            "EVP_PKEY_keygen(ctx,&k);",
        ] {
            let code=format!("#include <openssl/evp.h>\nvoid f(int id, EVP_PKEY_CTX *ctx, EVP_PKEY *k){{{body}}}");
            let g = graph(&[(file, &code)]);
            assert!(g.specifications("RSA").is_empty(), "{file} {body}");
            assert!(!g.stops.is_empty(), "{file} {body}");
        }
        let code="#include <openssl/evp.h>\nvoid f(EVP_PKEY_CTX *other){EVP_PKEY_CTX *ctx=EVP_PKEY_CTX_new_id(EVP_PKEY_RSA,NULL);\nctx=other;\nEVP_PKEY_keygen_init(ctx);}";
        let g = graph(&[(file, code)]);
        assert_eq!(g.specifications("RSA").len(), 1);
        assert!(g
            .stops
            .iter()
            .any(|s| s.site.as_ref().is_some_and(|p| p.line == 4)));
    }
}

#[test]
fn java_factory_budget_prefers_real_crypto_over_unrelated_operations() {
    let text = format!(
        r#"import javax.crypto.Cipher;
class Example {{ Object get(String name, Provider p) {{
  {}
  Cipher.getInstance("AES/GCM/NoPadding",p);
  return Cipher.getInstance(name,p);
}} }}"#,
        "name.toString(); log.info(name); ".repeat(160)
    );
    let g = graph(&[("Example.java", &text)]);
    assert_eq!(g.specifications("AES/GCM/NoPadding").len(), 1);
    assert_eq!(g.stops.len(), 1, "{:?}", g.stops);
    assert!(!g.truncated);
    assert_eq!(g.stops.first().unwrap().site.as_ref().unwrap().line, 5);
    assert!(g
        .points
        .iter()
        .any(|p| p.kind == Kind::Library && p.label == "javax.crypto"));
    let many = format!(
        r#"import java.security.Signature;
class Example {{ Object get(String name) {{
  {}
  return Signature.getInstance("SHA256withRSA");
}} }}"#,
        "Other.helper();".repeat(150)
    );
    let g = graph(&[("Example.java", &many)]);
    assert!(g.truncated && g.stops.iter().any(|s| s.reason == Reason::Limit));
    assert_eq!(g.specifications("SHA256withRSA").len(), 1);
}

#[test]
fn java_static_interface_forwards_exact_arguments_without_mixing_callers() {
    let factory = r#"package crypto;
import java.security.Signature;
public interface Factory {
    public static Signature make(String alg) {return Signature.getInstance(alg);}
}"#;
    let client = r#"package client;
import crypto.Factory;
class Client {
    Object a(){return Factory.make("SHA256withRSA");}
    Object b(){return Factory.make("SHA384withECDSA");}
    Object c(String alg){return Factory.make(alg);}
}"#;
    let g = graph(&[("x/Factory.java", factory), ("y/Client.java", client)]);
    assert_eq!(paths(&g, "SHA256withRSA", true), ["SHA256withRSA/a"]);
    assert_eq!(paths(&g, "SHA384withECDSA", true), ["SHA384withECDSA/b"]);
    assert_eq!(paths(&g, "make", true).len(), 3);
    assert!(g
        .stops
        .iter()
        .any(|s| s.site.as_ref().is_some_and(|p| p.path == "x/Factory.java")));
    for other in [
        factory.replace("return Signature", "alg=other();return Signature"),
        factory.replace("public static", "private static"),
        factory.replace("public interface", "interface"),
    ] {
        let g = graph(&[("x/Factory.java", &other), ("y/Client.java", client)]);
        assert!(g.specifications("SHA256withRSA").is_empty());
    }
    let g = graph(&[
        ("x/Factory.java", factory),
        ("z/Factory.java", factory),
        ("y/Client.java", client),
    ]);
    assert!(g.specifications("SHA256withRSA").is_empty());
    assert!(g.stops.iter().any(|s| s.reason == Reason::Ambiguous));
}

#[test]
fn java_factories_require_exact_platform_import_and_receiver() {
    for (package, class, value) in [
        ("java.security", "KeyFactory", "EC"),
        ("java.security", "KeyPairGenerator", "RSA"),
        ("javax.crypto", "SecretKeyFactory", "PBKDF2WithHmacSHA256"),
        ("javax.crypto", "KeyAgreement", "ECDH"),
        ("javax.crypto", "Mac", "HmacSHA256"),
    ] {
        let src=format!("import {package}.{class}; class Test {{ Object run(){{return {class}.getInstance(\"{value}\");}} }}");
        assert_eq!(graph(&[("Test.java", &src)]).specifications(value).len(), 1);
        for invalid in [
            src.replace(package, "unrelated"),
            src.replace("run()", &format!("run(Object {class})")),
        ] {
            assert!(graph(&[("Test.java", &invalid)]).points.is_empty());
        }
    }
}

#[test]
fn global_php_calls_work_inside_namespaces_without_resolving_local_overrides() {
    let src = r#"<?php namespace Sample;
use Exception;
class Test {
    public function run($p,$s,$k){ return \openssl_sign($p,$s,$k,\OPENSSL_ALGO_SHA256); }
}"#;
    let shadow = src
        .replace("use Exception;", "const OPENSSL_ALGO_SHA256=123;")
        .replace("\\OPENSSL_ALGO_SHA256", "OPENSSL_ALGO_SHA256");
    let unknown = graph(&[("index.php", &shadow)]);
    assert!(unknown.specifications("SHA256").is_empty());
    assert!(!unknown.stops.is_empty());
    let g = graph(&[("index.php", src)]);
    assert_eq!(g.specifications("SHA256").len(), 1);
    assert!(
        graph(&[("index.php", &src.replace("\\openssl_sign", "openssl_sign"))])
            .points
            .is_empty()
    );
}

#[test]
fn later_crypto_files_survive_bounded_deterministic_selection() {
    let names: Vec<_> = (0..512).map(|i| format!("a{i}.js")).collect();
    let mut input: Vec<_> = names.iter().map(|n| (n.as_str(), "log.info()")).collect();
    input.push(("z.java",r#"import java.security.Signature; class Test { Object run(){return Signature.getInstance("SHA256withRSA");} }"#));
    let g = graph(&input);
    assert!(g.truncated);
    assert_eq!(g.specifications("SHA256withRSA").len(), 1);
    input.reverse();
    assert_eq!(g, graph(&input));
}

#[test]
fn unavailable_java_selector_is_anchored_at_its_own_call_only() {
    let g = graph(&[(
        "Example.java",
        r#"import java.security.Signature;
import external.Config;
class Example { void run(){ Signature.getInstance(Config.ALG); Signature.getInstance("SHA256withRSA"); } }"#,
    )]);
    let mut calls: Vec<_> = g
        .edges
        .iter()
        .filter(|e| e.kind == Relation::Calls)
        .map(|e| e.evidence[0].clone())
        .collect();
    calls.sort();
    assert_eq!(calls.len(), 2);
    assert_eq!(g.stops.len(), 1);
    assert_eq!(g.stops.first().unwrap().site.as_ref(), Some(&calls[0]));
    assert_eq!(g.stops.first().unwrap().reason, Reason::Unavailable);
}

#[test]
fn ordinary_member_calls_do_not_create_crypto_stops() {
    for (name, code) in [
        (
            "example.java",
            "class Example { void log(String value){value.toString(); value.equals(value);} }",
        ),
        ("example.py", "def run(x): return x.lower()"),
        ("example.rs", "fn run(v: Vec<i32>) { v.len(); }"),
        ("example.go", "package example\nfunc run(x X){x.Print()}"),
        ("example.ts", "export function run(v) { console.log(v); }"),
        ("example.rb", "def run(x)\n x.to_s()\nend"),
        ("example.php", "<?php function run($v){$v->count();}"),
        (
            "Example.cs",
            "class Example { string run(object x){return x.ToString();} }",
        ),
        ("example.c", "int run(int x){ return abs(x); }"),
        ("example.cpp", "int run(int x){ return abs(x); }"),
    ] {
        let g = graph(&[(name, code)]);
        assert!(g.stops.is_empty() && g.points.is_empty(), "{name} {g:?}");
    }
}

#[test]
fn java_private_factory_can_be_traced_back_to_callers_but_not_virtual_or_overloaded_methods() {
    let src = r#"import javax.crypto.Cipher;
class Helper {
    private Cipher factory(String name){ return Cipher.getInstance(name); }
    Cipher encrypt(){ return this.factory("AES/GCM/NoPadding"); }
    Cipher wrap(){ return factory("AESWrap_128"); }
}"#;
    let g = graph(&[("Helper.java", src)]);
    assert_eq!(
        paths(&g, "factory", true),
        ["factory/encrypt", "factory/wrap"]
    );
    assert_eq!(paths(&g, "AESWrap_128", true), ["AESWrap_128/wrap"]);
    for invalid in [
        src.replace("private", "public"),
        src.replace(
            "class Helper {",
            "class Helper { private Cipher factory(){return null;}",
        ),
    ] {
        let g = graph(&[("Helper.java", &invalid)]);
        assert!(!g
            .points
            .iter()
            .any(|p| p.label == "wrap" || p.label == "encrypt"));
        assert!(g.specifications("AESWrap_128").is_empty());
        for line in [4, 5] {
            assert!(g.stops.iter().any(|s| s.reason == Reason::Ambiguous
                && s.site.as_ref().is_some_and(|p| p.line == line)));
        }
    }
}

#[test]
fn nested_java_types_do_not_impersonate_a_platform_import() {
    for nested in [
        "interface Signature {}",
        "enum Signature { FAKE }",
        "record Signature(int value) {}",
    ] {
        let src = format!(
            r#"import java.security.Signature;
class Example {{ {nested} Object sign(){{return Signature.getInstance("SHA256withRSA");}} }}"#
        );
        let g = graph(&[("Example.java", &src)]);
        assert!(g.points.is_empty(), "{nested}");
        assert!(g.stops.iter().any(|s| s.reason == Reason::Ambiguous));
    }
}

#[test]
fn java_inherited_overloads_and_wrong_arity_do_not_bind_a_factory() {
    let factory = r#"package crypto;
import java.security.Signature;
public class Factory {
    public static Object sign(Object input){return Signature.getInstance("SHA256withRSA");}
    Object local(){return this.sign("value");}
}"#;
    let caller = r#"package client;
import crypto.Factory;
class Client {
    Object valid(){return Factory.sign("value");}
    Object missing(){return Factory.sign();}
    Object extra(){return Factory.sign("value", "other");}
}"#;
    let run = |code: &str| graph(&[("x/Factory.java", code), ("y/Client.java", caller)]);
    let g = run(factory);
    assert_eq!(paths(&g, "sign", true), ["sign/local", "sign/valid"]);
    for parent in ["extends Parent", "implements Parent"] {
        let g = run(&factory.replace("class Factory", &format!("class Factory {parent}")));
        assert_eq!(paths(&g, "sign", true), ["sign"]);
        assert!(g.stops.iter().any(|s| s.reason == Reason::Ambiguous));
    }
}

#[test]
fn direct_apis_preserve_owner_library_and_selector_with_realistic_declarations() {
    for (file,src,api,library,algorithm) in [
        ("main.js", "import {createHash as make} from 'node:crypto'; export function run(){ return make('sha256'); }","crypto.createHash","node:crypto","sha256"),
        ("main.ts", "export async function run(data: Uint8Array){return crypto.subtle.digest('SHA-256',data)}","crypto.subtle.digest","crypto.subtle","SHA-256"),
        ("main.tsx", "export function run(){return crypto.subtle.generateKey({name:'AES-GCM',length:256},true,['encrypt'])}", "crypto.subtle.generateKey","crypto.subtle","AES-GCM"),
        ("Main.java","import static org.sample.Helper.check; import java.security.MessageDigest; public class Main {static Object run(){ return MessageDigest.getInstance(\"SHA-256\"); }}","MessageDigest.getInstance","java.security","SHA-256"),
        ("main.py","import os, sys\nfrom hashlib import sha256\nclass Work:\n @staticmethod\n def run(x): return sha256(x)","hashlib.sha256","hashlib","SHA256"),
        ("main.go","package work\nimport \"crypto/sha256\"\ntype T int\nfunc(t T) run(x []byte) { sha256.Sum256(x) }\n","sha256.Sum256","crypto/sha256","SHA256"),
        ("main.rs","use crate::other::{A,B}; use sha2::Digest; use sha2::Sha256; impl Work { fn run(data: &[u8]){ Sha256::digest(data); } }","Sha256::digest","sha2","SHA256"),
        ("main.rb","module JWT\n class Work\n  def run(data)\n   OpenSSL::Digest::SHA256.hexdigest(data)\n  end\n end\nend","OpenSSL::Digest::SHA256.hexdigest","OpenSSL (Ruby)","SHA256"),
        ("main.php",r#"<?php namespace Test; class Work { public function run($data,$key) {return \sodium_crypto_sign_detached($data,$key);} }"#,"sodium_crypto_sign_detached","PHP sodium","Ed25519"),
        ("Main.cs","using System.Security.Cryptography; namespace Work { class Main { static byte[] run(byte[] data){return SHA256.HashData(data);} } }","SHA256.HashData","System.Security.Cryptography","SHA256"),
        ("main.c","#include <openssl/evp.h>\n#define UNRELATED 1\nvoid run(void){ EVP_sha256(); }\n","EVP_sha256","OpenSSL","SHA256"),
        ("main.cc","#include <openssl/evp.h>\nvoid run(){PKCS5_PBKDF2_HMAC(p,n,s,m,i,d,l,out);}","PKCS5_PBKDF2_HMAC","OpenSSL","PBKDF2"),
    ] {
        let g=graph(&[(file,src)]);
        let has=|from:&str,to:&str,rel|g.edges.iter().any(|e|e.kind==rel && g.points[e.from].label==from && g.points[e.to].label==to);
        assert!(has("run",api,Relation::Calls) && has(api,library,Relation::Imports) && has("run",algorithm,Relation::Specifies),"{file} {g:?}");
        assert!(paths(&g,library,true).iter().any(|p|p.ends_with("/run")));
    }
}

#[test]
fn independent_api_recovery_never_publishes_incomplete_exports_or_invents_owners() {
    for (file,src) in [
        ("main.py","import hashlib\nimport os, sys\nhashlib.sha256 = other\ndef run(x):return hashlib.sha256(x)"),
        ("main.py","import hashlib\nclass Work:\n def run(self,hashlib):return hashlib.sha256(x)"),
        ("main.rs","mod sha2 {pub struct Sha256;} use sha2::Sha256; fn run(){Sha256::digest(x);}"),
        ("main.rs","use sha2::Digest; use sha2::Sha256; trait Local {fn digest(v:u8);} impl Local for Sha256 {fn digest(_:u8){}} fn run(){Sha256::digest(1);}"),
        ("main.rs","use sha2::Sha256; fn run(){Sha256::digest(x);}"),
        ("main.rs","use other::Sha256; fn run(){Sha256::digest(x);}"),
        ("main.rb","module OpenSSL\nend\ndef run(x)\n OpenSSL::Digest::SHA256.hexdigest(x)\nend"),
        ("Main.cs","using System.Security.Cryptography; namespace Work {class SHA256 {} class Main{ void run(){SHA256.Create();}}}"),
        ("Main.java","import java.security.MessageDigest; import static local.Other.MessageDigest; class Main {void run(){MessageDigest.getInstance(\"SHA-256\");}}"),
        ("main.go","package p\nimport \"crypto/sha256\"\nfunc run(sha256 T){sha256.New()}\n"),
        ("main.go","package p\nimport \"other/sha256\"\nfunc run(){sha256.New()}\n"),
        ("main.php","<?php namespace Foo; function run($p,$k){return sodium_crypto_sign_detached($p,$k);}"),
        ("main.c","#include <openssl/evp.h>\n#if 0\nvoid run(){EVP_sha256();}\n#endif\n"),
        ("main.cpp","#include <openssl/evp.h>\n#define EVP_sha256 other\nvoid run(){EVP_sha256();}\n"),
        ("main.ts","function run(crypto:any){return crypto.subtle.digest('SHA-256',data)}"),
        ("main.tsx","crypto.subtle.digest = custom; function run(){return crypto.subtle.digest('SHA-256',data)}"),
        ("main.js","import {createHash} from 'other'; function run(){return createHash('sha256')}"),
    ] {
        let g=graph(&[(file,src)]);
        assert!(g.edges.is_empty(),"{file} {g:?}");
    }
    for path in ["hashlib.py", "hashlib/__init__.py", "sub/hashlib.py"] {
        let g = graph(&[
            (
                "sub/m.py",
                "from hashlib import sha256\ndef run(x):return sha256(x)",
            ),
            (path, "def sha256(x):return x"),
        ]);
        assert!(g.edges.is_empty() && g.stops.iter().any(|s| s.reason == Reason::Ambiguous));
    }
    let g = graph(&[
        (
            "main.py",
            "from .other import sign\ndef run():return sign()",
        ),
        (
            "other.py",
            "import hashlib\nimport os, sys\ndef sign():return hashlib.sha256(b'')",
        ),
    ]);
    assert!(!g.points.iter().any(|p| p.label == "run"));
    assert!(
        g.points.iter().any(|p| p.label == "sign")
            && g.stops
                .iter()
                .any(|s| s.site.as_ref().is_some_and(|v| v.byte_start.is_none()))
    );
}

#[test]
fn digest_selector_has_one_specification_and_context_is_not_an_algorithm() {
    let g = graph(&[(
        "hash.c",
        "#include <openssl/evp.h>\nvoid run(){EVP_DigestSignInit(c,NULL,EVP_sha256(),NULL,k);}\n",
    )]);
    assert_eq!(
        g.edges
            .iter()
            .filter(|e| e.kind == Relation::Specifies)
            .count(),
        1
    );
    let g = graph(&[(
        "hash.cpp",
        "#include <openssl/evp.h>\nvoid run(){EVP_DigestInit_ex(\"SHA256\",md,0);}\n",
    )]);
    assert!(g.points.iter().all(|p| p.kind != Kind::Scheme));
    assert!(g.stops.iter().any(|s| s.reason == Reason::Unsupported));
}

#[test]
fn direct_crypto_paths_follow_explicit_imports_and_stop_at_writes() {
    for (src,api) in [
        ("const crypto = require('crypto'); export function run(p){return crypto.createHash('sha256').update(p)}","crypto.createHash"),
        ("var crypto; if (supported) { crypto = require('node:crypto'); } export function run(){return crypto.pbkdf2Sync(p,s,n,l,d)}","crypto.pbkdf2Sync"),
        ("import {createHmac as mac} from 'node:crypto'; export function run(key){return mac('sha512', key)}","crypto.createHmac"),
    ] {
        let g=graph(&[("wrap.ts",src),("caller.ts","import {run} from './wrap'; export function start(){return run(x)}")]);
        assert_eq!(paths(&g,api,true),[format!("{api}/run/start")]);
    }
    for src in [
        "const c=require('crypto'); c['createHash']=other; function run(){return c.createHash('sha256')}",
        "const c=require('crypto'); const alias=c; alias.createHash=other; function run(){return c.createHash('sha256')}",
        "import * as c from 'node:crypto'; const alias=c; alias.createHash=other; function run(){return c.createHash('sha256')}",
        "const crypto = require('crypto'); crypto.createHash=other; function run(){return crypto.createHash('sha256')}",
        "var crypto; if (supported) {crypto=require('crypto');} else {crypto=custom;} function run(){return crypto.pbkdf2(p,s,n,l,fn)}",
        "const crypto = require('other'); function run(){return crypto.createHash('sha256')}",
        "function load(require){const crypto = require('crypto'); return crypto.createHash('sha256')}",
        "const c=crypto.subtle as SubtleCrypto; c.digest=custom; function run(){return crypto.subtle.digest('SHA-256',x)}",
    ] {
        let g=graph(&[("wrap.ts",src)]);
        assert!(g.edges.is_empty(),"{g:?}");
    }
}

#[test]
fn qualified_digest_paths_link_cross_file_callers_only_for_supported_modules() {
    for (a,code,b,caller,api) in [
        ("s.rs","use sha2::Digest; use sha2::Sha256; pub fn wrap(data:&[u8]){Sha256::digest(data);}","c.rs","use super::s::wrap; fn start(){wrap(data);}","Sha256::digest"),
        ("S.java","import org.apache.sshd.common.util.security.SecurityUtils; class S {static Object wrap(){return SecurityUtils.getSignature(name);}}","Call.java","class Call { Object start(){return S.wrap();}}","SecurityUtils.getSignature"),
        ("s.py","import hashlib\ndef wrap(data): return hashlib.sha256(data)","c.py","from .s import wrap\ndef start(data): return wrap(data)","hashlib.sha256"),
        ("s.go","package p\nimport \"crypto/sha512\"\nfunc wrap(){sha512.New()}\n","c.go","package p\nfunc start(){wrap()}\n","sha512.New"),
        ("Main.cs","using System.Security.Cryptography; class Main { public static object wrap(){return SHA256.Create();}}","Call.cs","class Call {object start(){return Main.wrap();}}","SHA256.Create"),
        ("s.rb","def wrap(data)\n OpenSSL::Digest::SHA256.hexdigest(data)\nend","c.rb","require_relative 's'\ndef start(data)\n wrap(data)\nend","OpenSSL::Digest::SHA256.hexdigest"),
        ("s.php",r#"<?php function wrap($data,$key){return \hash_hmac("sha256",$data,$key);}"#,"c.php","<?php require 's.php'; function start(){return wrap($p,$k);}","hash_hmac"),
        ("s.h","#include <openssl/evp.h>\nstatic inline void wrap(){EVP_sha256();}","c.c","#include \"s.h\"\nvoid start(){wrap();}","EVP_sha256"),
        ("s.hpp","#include <openssl/evp.h>\ninline void wrap(){EVP_sha256();}","c.cpp","#include \"s.hpp\"\nvoid start(){wrap();}","EVP_sha256"),
    ]{
        let g=graph(&[(a,code),(b,caller)]);
        assert_eq!(paths(&g,api,true),[format!("{api}/wrap/start")],"{a}");
    }
}

#[test]
fn go_nested_hash_belongs_to_the_closure() {
    let g = graph(&[(
        "job.go",
        "package job\nimport \"crypto/sha256\"\nfunc outer(){ queue(func(){ sha256.New() }) }\n",
    )]);
    assert_eq!(paths(&g, "sha256.New", true), ["sha256.New/…"]);
    assert!(!g.points.iter().any(|p| p.label == "outer"));
}

#[test]
fn go_method_calls_package_function_without_exporting_receiver_methods() {
    let digest = "package p\nimport \"crypto/sha256\"\nfunc Digest(b []byte){ sha256.Sum256(b) }";
    let caller = r#"package p
type Reader int
func (r Reader) Digest(b []byte){ Digest(b) }
func (r Reader) indirect(b []byte){ r.Digest(b) }
func (r Reader) hidden(b []byte){ func(){ Digest(b) }() }
"#;
    let run = |source: &str| graph(&[("d.go", digest), ("r.go", source)]);
    let g = run(caller);
    assert_eq!(
        paths(&g, "sha256.Sum256", true),
        ["sha256.Sum256/Digest/Digest"]
    );
    let e = g
        .edges
        .iter()
        .find(|e| g.points[e.to].label == "Digest")
        .unwrap();
    assert_eq!(
        e.evidence
            .iter()
            .map(|s| (s.path.as_str(), s.line))
            .collect::<Vec<_>>(),
        [("r.go", 3), ("r.go", 1), ("d.go", 3)]
    );
    for invalid in [
        caller.replace("package p", "package q"),
        "package p\ntype Reader[T ~[]byte] struct{}\nfunc (r Reader[Digest]) Read(b []byte){ _ = Digest(b) }".to_owned(),
        caller.replace("(r Reader) Digest", "(Digest Reader) Digest"),
        caller.replace(
            "{ Digest(b) }",
            "{ switch Digest := x.(type) { case func([]byte): Digest(b) } }",
        ),
        caller.replace(
            "{ Digest(b) }",
            "{ select { case Digest := <- ch: Digest(b) } }",
        ),
        caller.replace("{ Digest(b) }", "{ type Digest = []byte; _ = Digest(b) }"),
        caller.replace("Digest(b) }", "Digest := func([]byte){}; Digest(b) }"),
    ] {
        assert_eq!(
            paths(&run(&invalid), "sha256.Sum256", true),
            ["sha256.Sum256/Digest"]
        );
    }
}

#[test]
fn go_unused_receivers_do_not_exhaust_package_declarations() {
    let mut src = String::from("package p\nimport \"crypto/sha256\"\ntype Reader int\n");
    for i in 0..140 {
        src.push_str(&format!("func (r Reader) M{i}() {{}}\n"));
    }
    src.push_str("func (r Reader) Sum(b []byte){sha256.Sum256(b)}");
    let g = graph(&[("methods.go", &src)]);
    assert_eq!(paths(&g, "SHA256", true), ["SHA256/Sum"]);
    assert!(!g.stops.iter().any(|s| s.reason == Reason::Limit));
}

#[test]
fn php_self_only_links_a_unique_private_static_method_of_its_own_class() {
    let src = r#"<?php namespace Demo;
class Reader {
    static function read($p){return self::Check($p);}
    private static function check($p){return \hash_hmac('sha256',$p,'masked-value-891');}
}
class Other { static function unrelated($p){return self::check($p);} }
"#;
    let run = |s: &str| graph(&[("reader.php", s)]);
    assert_eq!(
        paths(&run(src), "hash_hmac", true),
        ["hash_hmac/check/read"]
    );
    for invalid in [
        src.replace("self::Check", "static::check"),
        src.replace("self::Check", "parent::check"),
        src.replace("Check($p)", "Check()"),
        src.replace("Check($p)", "Check(...$p)"),
        src.replace("Check($p)", "Check(...)"),
        src.replace("private static", "public static"),
        src.replace("private static", "private"),
        src.replace(
            "class Reader {",
            "class Reader { private static function CHECK($p){}",
        ),
    ] {
        assert_eq!(
            paths(&run(&invalid), "hash_hmac", true),
            ["hash_hmac/check"]
        );
    }
}

#[test]
fn java_enum_api_reads_only_the_qualified_constant() {
    let src = r#"package p;
import org.apache.sshd.common.util.security.SecurityUtils;
enum Mode {
    A { Object probe(){return SecurityUtils.getSignature(Strong.ALG);} },
    B { Object other(){return SecurityUtils.getSignature(Weak.ALG);} };
}"#;
    let strong =
        r#"package p; public class Strong { public static final String ALG="SHA512withRSA"; }"#;
    let weak = strong.replace("Strong", "Weak").replace("SHA512", "SHA256");
    let run = |s: &str| {
        graph(&[
            ("Mode.java", s),
            ("Strong.java", strong),
            ("Weak.java", &weak),
        ])
    };
    let g = run(src);
    assert_eq!(
        paths(&g, "SHA512withRSA", true),
        ["SHA512withRSA/ALG/probe"]
    );
    assert_eq!(
        paths(&g, "SHA256withRSA", true),
        ["SHA256withRSA/ALG/other"]
    );
    for invalid in [
        src.replace("probe()", "probe(Object Strong)"),
        src.replace("A {", "A { Object Strong;"),
        src.replace("A {", "Strong {"),
        r#"package p;
import org.apache.sshd.common.util.security.SecurityUtils;
class Mode {
    static final Other Strong = new Other();
    Object probe(){return SecurityUtils.getSignature(Strong.ALG);}
}"#
        .to_string(),
        src.replace(
            "probe(){return",
            "probe(Object x){if(x instanceof Other Strong) return",
        ),
        src.replace("probe(){return", "probe(){return Strong ->"),
        src.replace("package p;", "package q;"),
        src.replace("Strong.ALG", "Strong.ALG, Weak.ALG"),
        src.replace("Strong.ALG", "pick(Strong.ALG)"),
        src.replace("common.util.security", "local"),
    ] {
        assert!(run(&invalid).specifications("SHA512withRSA").is_empty());
    }
}

#[test]
fn java_local_value_does_not_hide_a_method_but_static_imports_remain_ambiguous() {
    let src = r#"import java.security.MessageDigest;
class Digest {
    static Object hash(String s) { return MessageDigest.getInstance(s); }
    void run(){ Object hash = hash("SHA-256"); }
}"#;
    let run = |s: &str| graph(&[("Digest.java", s)]);
    assert_eq!(paths(&run(src), "hash", true), ["hash/run"]);
    for invalid in [
        format!("import static pkg.Tools.hash; {src}"),
        src.replace("hash(\"SHA-256\")", "hash()"),
        src.replace("static Object", "Object"),
    ] {
        assert_eq!(paths(&run(&invalid), "hash", true), ["hash"]);
    }
}

#[test]
fn conditional_node_loader_requires_an_inert_alternative_and_read_only_uses() {
    let src = r#"var platform = enabled ? require('crypto') : null;
function supports(n){return typeof platform[n] === 'function'}
function start(){return platform.generateKeyPairSync('rsa',{})}"#;
    let run = |s: &str| graph(&[("keys.js", s)]);
    assert_eq!(paths(&run(src), "rsa", true), ["rsa/start"]);
    for invalid in [
        src.replace(": null", ": fallback"),
        src.replace("var platform", "function require(){} var platform"),
        format!("{src} platform[n]=replacement;"),
        format!("{src} take(platform);"),
        format!("{src} platform = other;"),
        format!("{src} platform.generateKeyPairSync = other;"),
    ] {
        assert!(run(&invalid).specifications("rsa").is_empty());
    }
}

#[test]
fn nested_functions_can_own_direct_calls_but_cannot_escape_their_scope() {
    let src = r#"function hashIt(data){return crypto.subtle.digest("SHA-256", data)}
function outer(){
    function inner(data){return hashIt(data)}
    function shadow(hashIt){return hashIt()}
    return inner
}
function outside(){return inner()}"#;
    for file in ["index.ts", "index.js", "index.tsx"] {
        assert_eq!(
            paths(&graph(&[(file, src)]), "SHA-256", true),
            ["SHA-256/hashIt/inner"]
        );
    }
}

#[test]
fn pointer_returning_key_factories_keep_the_caller_and_a_single_selection() {
    for path in ["main.c", "main.cc"] {
        let src = r#"#include <openssl/evp.h>
static EVP_PKEY *make(void) {
    EVP_PKEY_CTX *ctx = EVP_PKEY_CTX_new_from_name(NULL, "RSA", NULL);
    EVP_PKEY *out = NULL;
    EVP_PKEY_keygen_init(ctx);
    EVP_PKEY_generate(ctx, &out);
    return out;
}
int run(void) { return make() != NULL; }"#;
        let g = graph(&[(path, src)]);
        assert_eq!(paths(&g, "RSA", true), ["RSA/make/run"]);
        assert_eq!(g.specifications("RSA").len(), 1);
        assert_eq!(g.specifications("RSA").first().unwrap().line, 3);
        for api in [
            "EVP_PKEY_CTX_new_from_name",
            "EVP_PKEY_keygen_init",
            "EVP_PKEY_generate",
        ] {
            assert_eq!(paths(&g, api, true), [format!("{api}/make/run")]);
        }
        for name in ["kind", r#""unregistered""#, r#""EC", NULL"#] {
            let text = src.replace("\"RSA\"", name);
            let g = graph(&[(path, &text)]);
            assert!(!g.points.iter().any(|p| p.kind == Kind::Scheme));
            assert!(g.stops.iter().any(|s| s.reason == Reason::Unsupported));
        }
    }
}

#[test]
fn qualified_cpp_owners_do_not_leak_into_unqualified_lookups() {
    let code = "#include <openssl/evp.h>\nnamespace crypto { int check(); }\nint crypto::check(){return EVP_DigestVerifyInit(ctx,NULL,md,NULL,key);}\nint other(){return check();}";
    let g = graph(&[("main.cc", code)]);
    assert_eq!(
        paths(&g, "EVP_DigestVerifyInit", true),
        ["EVP_DigestVerifyInit/check"]
    );
    assert!(!g.points.iter().any(|p| p.kind == Kind::Scheme));
    assert!(g.stops.iter().any(|s| s.reason == Reason::Unsupported));
    for api in [
        "EVP_PKEY_sign",
        "EVP_PKEY_verify",
        "EVP_DigestSign",
        "EVP_DigestVerify",
    ] {
        let call = format!("int run(){{return {api}(\"SHA256\",out,n,data,len);}}");
        let header = "#include <openssl/evp.h>\n";
        let g = graph(&[("main.cc", &format!("{header}{call}"))]);
        assert_eq!(paths(&g, api, true), [format!("{api}/run")]);
        assert!(!g.points.iter().any(|p| p.kind == Kind::Scheme));
        for src in [
            call.clone(),
            format!("{header}#if FEATURE\n{call}\n#endif\n"),
            format!("{header}#define {api} custom\n{call}"),
            format!("{header}int {api}(){{return 0;}}\n{call}"),
        ] {
            let g = graph(&[("main.cc", &src)]);
            assert!(!g.points.iter().any(|p| p.kind == Kind::Api), "{api}");
        }
    }
}

#[test]
fn csharp_type_positions_and_hash_properties_do_not_shadow_static_factories() {
    for (body, api) in [
        (
            "Aes run(){using Aes aes=Aes.Create();return aes;}",
            "Aes.Create",
        ),
        (
            "void run(){if (v==HashAlgorithmName.SHA256) SHA256.Create();}",
            "SHA256.Create",
        ),
    ] {
        let src=format!("using System.Security.Cryptography; namespace Demo {{ class Outer {{class Inner {{{body}}}}} }}");
        let g = graph(&[("C.cs", &src)]);
        assert_eq!(paths(&g, api, true), [format!("{api}/run")]);
    }
    for body in [
        "void run(object Aes){Aes.Create();}",
        "void run(){var Aes=local;Aes.Create();}",
        "class Aes {} void run(){Aes.Create();}",
        "object Aes;void run(){Aes.Create();}",
    ] {
        let src = format!(
            "using System.Security.Cryptography; namespace Demo {{class Outer {{{body}}}}}"
        );
        assert!(!graph(&[("C.cs", &src)])
            .points
            .iter()
            .any(|p| p.kind == Kind::Api));
    }
}

#[test]
fn hashlib_md5_and_new_require_bound_calls_and_exact_selectors() {
    for (src, api) in [
        (
            "from hashlib import md5, sha256\ndef run(x):return md5(x)",
            "hashlib.md5",
        ),
        (
            "import hashlib\ndef run(x):return hashlib.md5(x)",
            "hashlib.md5",
        ),
        (
            "import hashlib\ndef run(x):return hashlib.new('md5',x)",
            "hashlib.new",
        ),
    ] {
        let g = graph(&[("m.py", src)]);
        assert_eq!(paths(&g, "MD5", true), ["MD5/run"]);
        assert_eq!(paths(&g, api, true), [format!("{api}/run")]);
        assert!(!graph(&[("m.py", src), ("hashlib.py", "")])
            .points
            .iter()
            .any(|p| p.kind == Kind::Api));
    }
    for src in [
        "from hashlib import md5\ndef run(md5):return md5(x)",
        "from hashlib import md5, sha1 as md5\ndef run():return md5(x)",
        "import hashlib\nhashlib.new=other\ndef run():return hashlib.new('md5')",
        "from hashlib import md5\ndef run():return wrapper(md5)",
    ] {
        assert!(!graph(&[("m.py", src)])
            .points
            .iter()
            .any(|p| p.kind == Kind::Api));
    }
    for arg in ["name", "'unregistered'", "'md'+'5'"] {
        let src = format!("import hashlib\ndef run():return hashlib.new({arg})");
        let g = graph(&[("m.py", &src)]);
        assert!(!g.points.iter().any(|p| p.kind == Kind::Scheme));
        assert!(g.stops.iter().any(|s| s.reason == Reason::Unsupported));
    }
}

#[test]
fn cpp_member_names_veto_ambiguous_api_edges() {
    let src = r#"#include <openssl/evp.h>
struct Local { int EVP_PKEY_sign(); int run(); };
int Local::run(){return EVP_PKEY_sign();}"#;
    let g = graph(&[("test.cc", src)]);
    assert!(!g.points.iter().any(|p| p.kind == Kind::Api));
}

#[test]
fn cpp_overload_prototypes_veto_ambiguous_caller_edges() {
    let src = r#"#include <openssl/evp.h>
EVP_PKEY_CTX *make(int x){return EVP_PKEY_CTX_new_from_name(NULL,"RSA",NULL);}
EVP_PKEY_CTX *make();
int run(){return make()!=NULL;}"#;
    let g = graph(&[("test.cc", src)]);
    assert_eq!(paths(&g, "RSA", true), ["RSA/make"]);
}

#[test]
fn python_exception_handler_reads_are_distinct_from_aliases_and_writes() {
    let src = "import hashlib\nclass Example:\n def __init__(self):\n  try:\n   h = hashlib.md5()\n  except ValueError:\n   h = hashlib.new('md5', **options)\n";
    let g = graph(&[("account.py", src)]);
    assert_eq!(
        g.specifications("MD5")
            .iter()
            .map(|s| s.line)
            .collect::<Vec<_>>(),
        [5, 7]
    );
    for api in ["hashlib.md5", "hashlib.new"] {
        assert_eq!(paths(&g, api, true), [format!("{api}/__init__")]);
    }
    for text in [
        src.replace("ValueError:", "ValueError as hashlib:"),
        src.replace("h = hashlib.new", "hashlib = other\n   h = hashlib.new"),
    ] {
        let g = graph(&[("account.py", &text)]);
        assert!(!g.points.iter().any(|p| p.kind == Kind::Api));
    }
}

#[test]
fn exception_handler_pattern_captures_are_not_imports() {
    for (module, call) in [
        ("jwt", "jwt.encode(x,k,algorithm='RS256')"),
        ("hashlib", "hashlib.md5(x)"),
    ] {
        let src=format!("import {module}\ndef run(obj):\n try: work()\n except ValueError:\n  match obj:\n   case {module}: return {call}\n");
        let g = graph(&[("capture.py", &src)]);
        assert!(!g.points.iter().any(|p| p.kind == Kind::Api), "{module}");
    }
}

#[test]
fn include_guards_preserve_function_evidence_across_files() {
    for (caller, header) in [("pay.c", "digest.h"), ("pay.cc", "digest.hpp")] {
        let src = format!("#include \"{header}\"\nvoid run(void){{choose();}}");
        for opening in ["#ifndef DEMO_H", "#if !defined(DEMO_H)"] {
            let h=format!("// guard\n{opening}\n#define DEMO_H\n#include <openssl/evp.h>\nstatic inline void choose(void){{ EVP_sha256(); }}\n#endif // end\n");
            let g = graph(&[(caller, &src), (header, &h)]);
            assert_eq!(paths(&g, "SHA256", true), ["SHA256/choose/run"]);
            let edge = g
                .edges
                .iter()
                .find(|e| g.points[e.to].label == "choose")
                .unwrap();
            assert_eq!(
                edge.evidence
                    .iter()
                    .map(|s| (s.path.as_str(), s.line))
                    .collect::<Vec<_>>(),
                [(caller, 2), (caller, 1), (header, 5)]
            );
            let g2 = graph(&[(header, &h), (caller, &src)]);
            assert_eq!(g.edges, g2.edges);
            for bad in [
                h.replace("#define DEMO_H", "#define X_H"),
                h.replace("#endif", "#else\nvoid choose(void);\n#endif"),
                h.replace(opening, "#if 0"),
                h.replace("DEMO_H", "FEATURE"),
                h.replace("static inline", "#if ACTIVE\nstatic inline")
                    .replace("#endif //", "#endif\n#endif //"),
            ] {
                let g = graph(&[(caller, &src), (header, &bad)]);
                assert!(!g.points.iter().any(|p| p.label == "run"));
            }
        }
    }
}

#[test]
fn sibling_evp_evidence_requires_the_selected_header_without_replacement() {
    let src = "#include \"common.h\"\nvoid run(){EVP_DigestInit_ex(ctx,md,0);}";
    let header = "#ifndef COMMON_H\n#define COMMON_H\n#include <openssl/evp.h>\n#endif\n";
    let f = |s: &str, h: &str| graph(&[("a/file.c", s), ("a/common.h", h)]);
    let g = f(src, header);
    let with_macro = src.replace("void run()", "#define UNRELATED 1\nvoid run()");
    assert_eq!(
        paths(&f(&with_macro, header), "OpenSSL", true),
        ["OpenSSL/EVP_DigestInit_ex/run"]
    );
    let shadowed = src.replace("void run()", "#define EVP_DigestInit_ex other\nvoid run()");
    assert!(!f(&shadowed, header)
        .points
        .iter()
        .any(|p| p.kind == Kind::Api));
    assert_eq!(
        paths(&g, "OpenSSL", true),
        ["OpenSSL/EVP_DigestInit_ex/run"]
    );
    assert_eq!(
        g.edges
            .iter()
            .find(|e| e.kind == Relation::Imports)
            .unwrap()
            .evidence[0]
            .line,
        1
    );
    for bad in [
        header.replace("evp.h", "other.h"),
        header.replace("#endif", ""),
        header
            .replace("#include", "#if 0\n#include")
            .replace("#endif", "#endif\n#endif"),
        header.replace("#endif", "#define EVP_DigestInit_ex other\n#endif"),
        header.replace("#endif", "#else\n#endif"),
    ] {
        assert!(!f(src, &bad).points.iter().any(|p| p.kind == Kind::Api));
    }
    for bad in [
        src.replace("common.h", "../common.h"),
        format!("#define COMMON_H\n{src}"),
        format!("#include \"other.h\"\n{src}"),
        src.replace("void run()", "void run(void *EVP_DigestInit_ex)"),
    ] {
        assert!(!f(&bad, header).points.iter().any(|p| p.kind == Kind::Api));
    }
    assert!(!graph(&[("a/file.c", src), ("b/common.h", header)])
        .points
        .iter()
        .any(|p| p.kind == Kind::Api));
}

#[test]
fn namespace_markers_keep_original_locations_without_publishing_exports() {
    let src="#include <openssl/digest.h>\r\n// 日本語\r\nACME_NAMESPACE_BEGIN\r\nvoid digest(){EVP_sha384();}\r\nACME_NAMESPACE_END\r\n";
    let g = graph(&[("a.cc", src)]);
    let site = g.specifications("SHA384");
    let at = site.first().unwrap();
    assert_eq!(
        (at.line, at.column, at.byte_start),
        (4, 15, src.find("EVP_sha384"))
    );
    assert!(g.stops.iter().any(|s| s.reason == Reason::Unsupported));
    let g = graph(&[
        (
            "caller.cc",
            "#include \"wrapped.hpp\"\nvoid run(){digest();}",
        ),
        ("wrapped.hpp", src),
    ]);
    assert!(!g.points.iter().any(|p| p.label == "run"));
    for bad in [
        src.replace("ACME_NAMESPACE_END", "OTHER_NAMESPACE_END"),
        src.replace("ACME_NAMESPACE_END", ""),
        src.replace("void digest", "broken ?; void digest"),
        src.replace("EVP_sha384()", "EVP_PKEY_sign(ctx,out,n,data,len)"),
        format!("#if 0\n{src}\n#endif\n"),
        format!("#define ACME_NAMESPACE_BEGIN other\n{src}"),
        src.replace("void digest()", "void digest(int EVP_sha384)"),
    ] {
        assert!(!graph(&[("a.cc", &bad)])
            .points
            .iter()
            .any(|p| p.kind == Kind::Api));
    }
}

#[test]
fn static_helpers_require_same_scope_arity_and_no_competing_declaration() {
    for (file, prefix, suffix) in [
        ("main.c", "", ""),
        ("main.cc", "LIB_NAMESPACE_BEGIN\n", "LIB_NAMESPACE_END\n"),
    ] {
        let src=format!("#include \"helpers.h\"\n#include <openssl/evp.h>\n{prefix}static int check(int x){{EVP_sha256();return x;}}\nint run(){{return check(1);}}\n{suffix}");
        let g = graph(&[(file, &src)]);
        assert_eq!(paths(&g, "SHA256", true), ["SHA256/check/run"]);
        for bad in [
            src.replace("check(1)", "check()"),
            src.replace("int run()", "int run(int (*check)(int))"),
            src.replace("int run()", "int check(void); int run()"),
            src.replace("static int", "int"),
            src.replace("int run()", "#define check other\nint run()"),
        ] {
            assert!(!graph(&[(file, &bad)])
                .points
                .iter()
                .any(|p| p.label == "run"));
        }
    }
}

#[test]
fn static_recovery_stops_at_intervening_includes() {
    let src="#include <openssl/evp.h>\nstatic int check(int x){EVP_sha256();return x;}\n#include \"late.h\"\nint run(){return check(1);}";
    for file in ["app.c", "app.cc"] {
        let g = graph(&[(file, src), ("late.h", "#define check(x) (x)\n")]);
        assert_eq!(paths(&g, "SHA256", true), ["SHA256/check"]);
    }
}

#[test]
fn static_recovery_reports_index_limit_with_namespace_markers() {
    let mut src = String::from("#include <openssl/evp.h>\nLIB_NAMESPACE_BEGIN\n");
    for i in 0..129 {
        src.push_str(&format!("static void f{i}(){{}}\n"));
    }
    src.push_str("void digest(){EVP_sha256();}\nLIB_NAMESPACE_END\n");
    let g = graph(&[("budget.cc", &src)]);
    assert!(g.truncated && g.stops.iter().any(|s| s.reason == Reason::Limit));
    assert_eq!(paths(&g, "SHA256", true), ["SHA256/digest"]);
}

#[test]
fn sibling_evp_works_with_or_without_declaration_gaps() {
    for (api, args) in [
        ("EVP_PKEY_CTX_new_id", "id,0"),
        ("EVP_DigestSignInit", "ctx,0,md,0,key"),
        ("EVP_DigestVerifyInit", "ctx,0,md,0,key"),
    ] {
        for extra in ["", "#define UNRELATED 1\n"] {
            let src = format!("#include \"common.h\"\n{extra}void run(){{{api}({args});}}");
            let g = graph(&[("a.c", &src), ("common.h", "#include <openssl/evp.h>\n")]);
            assert_eq!(paths(&g, "OpenSSL", true), [format!("OpenSSL/{api}/run")]);
            assert!(!graph(&[("a.c", &src)])
                .points
                .iter()
                .any(|p| p.kind == Kind::Api));
        }
    }
}

#[test]
fn static_recovery_respects_namespaces_and_lambdas() {
    for body in [
        "} namespace B { void run(){check();}",
        "void run(){auto call=[](){check();};}",
    ] {
        let src = format!("#include <openssl/evp.h>\nnamespace A {{ static void check(){{EVP_sha256();}} {body} }}");
        assert_eq!(
            paths(&graph(&[("a.cc", &src)]), "SHA256", true),
            ["SHA256/check"]
        );
    }
}

#[test]
fn deeply_nested_conditional_c_calls_are_not_unconditional() {
    let src = format!(
        "#include <openssl/evp.h>\n#if 0\nvoid run(){{{}EVP_sha256();{}}}\n#endif\n",
        "{".repeat(65),
        "}".repeat(65)
    );
    let g = graph(&[("a.c", &src)]);
    assert!(!g.points.iter().any(|p| p.kind == Kind::Api));
    assert!(g.truncated && g.stops.iter().any(|s| s.reason == Reason::Limit));
}

#[test]
fn c_recovery_does_not_publish_partial_python_imports() {
    let src = format!(
        "import jwt\nfrom somewhere import *\ndef run():\n{}",
        "    jwt.encode(a,b,c)\n".repeat(129)
    );
    let g = graph(&[("wild.py", &src)]);
    assert!(g.points.is_empty());
    assert!(!g.truncated);
    assert_eq!(g.stops.len(), 1);
}

#[test]
fn additional_apis_require_the_right_import_and_owner() {
    for (file, good, bad, api) in [
        ("x.go", "package x\nimport \"crypto/aes\"\nfunc run(){aes.NewCipher(k)}", "package x\nimport \"example/aes\"\nfunc run(){aes.NewCipher(k)}", "aes.NewCipher"),
        ("x.py","from Crypto.Cipher import AES\ndef run(): return AES.new(k, mode)", "from Crypto.Cipher import (DES, # , AES,\n)\ndef run(): return AES.new(k, mode)", "AES.new"),
        ("x.py","import hmac\ndef run(): return hmac.new(k)", "import hmac\ndef run(hmac): return hmac.new(k)", "hmac.new"),
        ("x.rb","def run(k)\n OpenSSL::Cipher.new(k)\nend", "OpenSSL = Other\ndef run(k)\n OpenSSL::Cipher.new(k)\nend", "OpenSSL::Cipher.new"),
        ("x.cs","using System.Security.Cryptography; class X { void run(){RandomNumberGenerator.Fill(b);} }", "using System.Security.Cryptography; class X { void run(dynamic RandomNumberGenerator){RandomNumberGenerator.Fill(b);} }", "RandomNumberGenerator.Fill"),
        ("x.c","#include <openssl/evp.h>\nvoid run(){EVP_DigestUpdate(c,d,n);}", "#include <openssl/evp.h>\n#define EVP_DigestUpdate other\nvoid run(){EVP_DigestUpdate(c,d,n);}","EVP_DigestUpdate"),
        ("x.cc","#include <openssl/rand.h>\nvoid run(){RAND_bytes(p,n);}","#include <openssl/evp.h>\nvoid run(){RAND_bytes(p,n);}","RAND_bytes"),
        ("x.rs","use sha2::{Digest,Sha256,Sha512}; fn run(){Sha256::new();}", "use sha2::{Digest, /* , Sha256, */ Sha512}; fn run(){Sha256::new();}","Sha256::new"),
        ("x.php","<?php namespace App; function run(){return \\hash('sha256', $d);}","<?php namespace App; function run(){return hash('sha256', $d);}","hash"),
    ] {
        let g=graph(&[(file,good)]);
        assert!(g.edges.iter().any(|e|g.points[e.from].label=="run" && g.points[e.to].label==api),"{file} {api}");
        assert!(!graph(&[(file,bad)]).points.iter().any(|p|p.kind==Kind::Api),"{file} {api}");
    }
}

#[test]
fn crypto_namespaces_do_not_override_local_python_packages() {
    for (src,shadow) in [
        ("from Crypto.Cipher import AES\ndef run(): return AES.new(k,mode)","Crypto/Cipher/AES.py"),
        ("from cryptography.hazmat.primitives.asymmetric import rsa\ndef run(): return rsa.generate_private_key(e,n)","cryptography/hazmat/primitives/asymmetric/rsa.py"),
        ("import hmac\ndef run(): return hmac.digest(k,d,alg)","hmac.py")
    ] {
        assert!(graph(&[("run.py",src)]).points.iter().any(|p|p.kind==Kind::Api));
        assert!(!graph(&[("run.py",src),(shadow,"# local")]).points.iter().any(|p|p.kind==Kind::Api));
    }
}

#[test]
fn random_bytes_and_cipher_data_are_not_scheme_names() {
    for file in ["app.js", "app.ts", "app.tsx"] {
        let g = graph(&[(file, "function run(){crypto.getRandomValues(data)}")]);
        assert!(g.points.iter().any(|p| p.label == "crypto.getRandomValues"));
        assert!(!g.points.iter().any(|p| p.kind == Kind::Scheme));
        for src in [
            "function run(crypto){crypto.getRandomValues(data)}",
            "crypto.getRandomValues=other; function run(){crypto.getRandomValues(data)}",
        ] {
            assert!(!graph(&[(file, src)])
                .points
                .iter()
                .any(|p| p.kind == Kind::Api));
        }
        let g=graph(&[(file,"import * as crypto from 'node:crypto'; function run(){crypto.createCipheriv(alg,key,iv); crypto.randomBytes(32); crypto.scrypt('SHA256',s,n,cb)}")]);
        assert_eq!(g.points.iter().filter(|p| p.kind == Kind::Api).count(), 3);
        assert!(!g.points.iter().any(|p| p.kind == Kind::Scheme));
    }
}

#[test]
fn untrusted_imports_and_callable_references_are_not_api_calls() {
    for (path,src) in [
        ("a.py","from Crypto.Cipher import AES, DES as AES\ndef run(): return AES.new(k, mode)"),
        ("a.py","from cryptography.hazmat.primitives.asymmetric import rsa, ec as rsa\ndef run(): return rsa.generate_private_key(k)"),
        ("a.rs","use sha2::{Digest, digest::{Foo, Sha256, Bar}}; fn run(){Sha256::new();}"),
        ("a.php","<?php function run(){return \\hash(...);}"),
    ]{
        assert!(!graph(&[(path,src)]).points.iter().any(|p|p.kind==Kind::Api),"{path}");
    }
    let s = format!("def run(x):\n{}", "    hash(x)\n".repeat(129));
    let g = graph(&[("a.py", &s)]);
    assert!(!g.truncated && g.stops.is_empty());
}

#[test]
fn java_fully_qualified_factories_reject_a_shadowed_package() {
    let src =
        r#"class X {Object run(){return java.security.MessageDigest.getInstance("SHA-256");}}"#;
    let g = graph(&[("X.java", src)]);
    assert_eq!(g.specifications("SHA-256").len(), 1);
    for bad in [
        src.replace("run()", "run(Object java)"),
        src.replace("java.security", "other.security"),
    ] {
        assert!(!graph(&[("X.java", &bad)])
            .points
            .iter()
            .any(|p| p.kind == Kind::Api));
    }
}

#[test]
fn explicit_factory_and_function_imports_require_unambiguous_scope() {
    for src in [
        r#"import static demo.Custom.java; class X { Object run(){return java.security.MessageDigest.getInstance("SHA-256");}}"#,
        r#"import demo.java; class X { Object run(){return java.security.MessageDigest.getInstance("SHA-256");}}"#,
        r#"class X { Object run(){return java.security.MessageDigest.getInstance("SHA-256",a,b);}}"#,
    ] {
        assert!(graph(&[("X.java", src)])
            .specifications("SHA-256")
            .is_empty());
    }
    let src="<?php namespace A; use function hash; namespace B; function hash($x){return $x;} function run(){return hash($x);}";
    assert!(!graph(&[("a.php", src)])
        .points
        .iter()
        .any(|p| p.kind == Kind::Api));
    for bad in [
        "<?php use function Other\\hash; function run(){return hash($x);}",
        "<?php function HASH($x){return $x;} function run(){return hash($x);}",
    ] {
        assert!(!graph(&[("a.php", bad)])
            .points
            .iter()
            .any(|p| p.kind == Kind::Api));
    }
    for good in [
        r"<?php namespace App; function hash($x){return $x;} function run(){return \hash('sha256',$d);}",
        "<?php namespace A; use function hash; function run(){return hash('sha256',$d);}",
        "<?php function run(){return hash('sha256',$d);}",
    ] {
        assert_eq!(graph(&[("a.php", good)]).specifications("sha256").len(), 1);
    }
}

fn assert_candidate(g: &Graph, api: &str) {
    let e = g
        .edges
        .iter()
        .find(|e| e.kind == Relation::Calls && g.points[e.to].label == api)
        .unwrap();
    assert_eq!(g.points[e.from].label, "run");
    assert!(g
        .stops
        .iter()
        .any(|s| s.reason == Reason::Dynamic && s.site.as_ref() == e.evidence.first()));
    assert_eq!(paths(g, api, true), [api]);
    assert!(!g.edges.iter().any(|x| x.from == e.to));
    assert!(!g.points.iter().any(|p| p.kind == Kind::Scheme));
}
#[test]
fn c_feature_tests_keep_uncertainty_without_assuming_a_build_configuration() {
    let src = "#include <wolfssl/openssl/evp.h>\nvoid run(){\n#if defined(USE_HASH) && !defined(NO_HASH)\nEVP_sha256();\n#endif\n}\n";
    let g = graph(&[("main.c", src)]);
    assert_candidate(&g, "EVP_sha256");
    assert_eq!(paths(&g, "run", false), ["run"]);
    assert!(!g.points.iter().any(|p| p.kind == Kind::Library));
    assert!(g
        .stops
        .iter()
        .any(|s| s.reason == Reason::Dynamic && s.site.as_ref().is_some_and(|v| v.line == 4)));
    for cond in [
        "0",
        "defined(X) && !defined(X)",
        "undefined_flag",
        "defined(X) && 0",
        "defined(X)\n#else",
    ] {
        let bad = src.replace("defined(USE_HASH) && !defined(NO_HASH)", cond);
        assert!(
            !graph(&[("main.c", &bad)])
                .points
                .iter()
                .any(|p| p.kind == Kind::Api),
            "{cond}"
        );
    }
    for prefix in ["#define NO_HASH\n", "#undef USE_HASH\n"] {
        assert!(!graph(&[("main.c", &format!("{prefix}{src}"))])
            .points
            .iter()
            .any(|p| p.kind == Kind::Api));
    }
}

#[test]
fn cpp_in_class_calls_survive_an_unrelated_syntax_error_only() {
    let src =
        "#include <openssl/evp.h>\nstruct Engine { void run(){EVP_sha256();} };\nint invalid = ;";
    let g = graph(&[("main.cc", src)]);
    assert_eq!(paths(&g, "SHA256", true), ["SHA256/run"]);
    assert!(g.stops.iter().any(|s| s.reason == Reason::Unsupported));
    for bad in [
        src.replace("void run", "int bad=; void run"),
        src.replace("EVP_sha256();", "int bad=;EVP_sha256();"),
        src.replace("void run", "int EVP_sha256(); void run"),
        src.replace("void run()", "void run(int (*EVP_sha256)())"),
    ] {
        assert!(!graph(&[("main.cc", &bad)])
            .points
            .iter()
            .any(|p| p.kind == Kind::Api));
    }
}

#[test]
fn bounded_sibling_forwarding_rejects_cycles_shared_guards_and_mutation() {
    let src = "#include \"a.h\"\nvoid run(){EVP_sha256();}\n";
    let a = "#ifndef A_H\n#define A_H\n#include \"b.h\"\n#endif\n";
    let b = "#ifndef B_H\n#define B_H\n#include <openssl/evp.h>\n#endif\n";
    let f = |a: &str, b: &str| graph(&[("d/a.h", a), ("d/b.h", b), ("d/use.c", src)]);
    assert_eq!(paths(&f(a, b), "OpenSSL", true), ["OpenSSL/EVP_sha256/run"]);
    for bad in [
        a.replace("A_H", "B_H"),
        a.replace("b.h", "a.h"),
        a.replace("b.h", "../b.h"),
        a.replace("#endif", "#define EVP_sha256 other\n#endif"),
        a.replace("#endif", "#include \"extra.h\"\n#endif"),
    ] {
        assert!(!f(&bad, b).points.iter().any(|p| p.kind == Kind::Api));
    }
    let g = graph(&[
        ("use.c", src),
        ("a.h", a),
        ("b.h", "#include \"c.h\"\n"),
        ("c.h", "#include \"d.h\"\n"),
        ("d.h", "#include \"e.h\"\n"),
        ("e.h", b),
    ]);
    assert!(!g.points.iter().any(|p| p.kind == Kind::Api));
    assert!(g.stops.iter().any(|s| s.reason == Reason::Limit));
}

#[test]
fn php_method_fallback_checks_functions_across_files_and_directories() {
    let src = r"<?php namespace App\Crypto; class X {function run($v){return hash('sha256',$v);}}";
    let other = r"<?php namespace app\CRYPTO; function HASH($a,$b){return $b;}";
    let run = |a: &str, b: &str| graph(&[("src/a.php", a), ("lib/b.php", b)]);
    let g = run(src, &other.replace("app", "other"));
    assert_candidate(&g, "hash");
    assert_eq!(paths(&g, "run", false), ["run"]);
    for b in [other, "<?php function hash($x,$y){}", "<?php broken ? {"] {
        assert!(!run(src, b).points.iter().any(|p| p.kind == Kind::Api));
    }
    assert_eq!(
        paths(
            &run(&src.replace("return hash", r"return \hash"), other),
            "hash",
            true
        ),
        ["hash/run"]
    );
    for bad in [
        src.replace("class X", r"use function Alt\hash; class X"),
        src.replace("'sha256',", ""),
        src.replace("hash(", "$v->hash("),
        src.replace("hash(", "$v::hash("),
    ] {
        assert!(!run(&bad, "<?php ")
            .points
            .iter()
            .any(|p| p.kind == Kind::Api));
    }
    let heavy = src.replace(
        "return hash",
        &format!("{}return hash", "$v->sign();".repeat(130)),
    );
    assert!(!run(&heavy, other)
        .points
        .iter()
        .any(|p| p.kind == Kind::Api));
}

#[test]
fn php_hash_streams_never_select_a_scheme_from_data() {
    let src="<?php namespace App; class X {function run($v){$c=hash_init('sha256');hash_update($c,'SHA512');return hash_final($c);}}";
    let g = graph(&[("a.php", src)]);
    for api in ["hash_init", "hash_update", "hash_final"] {
        assert_candidate(&g, api);
    }
    let confirmed = graph(&[("a.php", &src.replace("namespace App;", ""))]);
    for api in ["hash_init", "hash_update", "hash_final"] {
        assert_eq!(paths(&confirmed, api, true), [format!("{api}/run")]);
    }
    assert!(confirmed.specifications("SHA512").is_empty());
}

#[test]
fn partial_native_syntax_does_not_reinterpret_comments_or_inherited_members() {
    for src in [
        "/*\nvoid run(){EVP_sha256();}",
        "struct X : Base {void run(){EVP_sha256();}};",
        "auto s=R\"tag(\nvoid run(){EVP_sha256();}",
    ] {
        let file = format!("#include \"base.hpp\"\n#include <openssl/evp.h>\n{src}");
        let g = graph(&[
            ("base.hpp", "struct Base { void EVP_sha256(); };"),
            ("main.cc", &file),
        ]);
        assert!(!g.points.iter().any(|p| p.kind == Kind::Api), "{src}");
    }
    let code = format!(
        "{}#include <openssl/evp.h>\nvoid run(){{\n#ifdef FEATURE\nEVP_sha256();\n#endif\n}}\n",
        (0..129)
            .map(|i| format!("#define FLAG_{i}\n"))
            .collect::<String>()
    );
    let g = graph(&[("main.c", &code)]);
    assert!(g.stops.iter().any(|s| s.reason == Reason::Limit));
    assert!(!g.points.iter().any(|p| p.kind == Kind::Api));
}

#[test]
fn indirect_pem_header_requires_an_evp_type_in_the_same_function() {
    let good = "#include <openssl/pem.h>\nvoid run(EVP_PKEY *key){ EVP_sha256(); }";
    assert_eq!(
        paths(&graph(&[("main.cc", good)]), "SHA256", true),
        ["SHA256/run"]
    );
    for bad in [
        good.replace("EVP_PKEY", "void"),
        good.replace("pem.h", "other.h"),
        good.replace("EVP_PKEY *key", "int x")
            .replace("void run", "void other(EVP_PKEY *key){} void run"),
        good.replace("EVP_PKEY *key", "int x /* EVP_PKEY */"),
        good.replace("EVP_PKEY *key", "other::EVP_PKEY *key"),
        good.replace("EVP_PKEY *key", "")
            .replace("{ EVP", "{\n#if 0\nEVP_PKEY *k;\n#endif\n EVP"),
        good.replace("EVP_PKEY *key", "")
            .replace("{ EVP", "{auto f=[](EVP_PKEY *k){}; EVP"),
        good.replace("EVP_sha256();", "auto f=[](){EVP_sha256();};"),
    ] {
        assert!(!graph(&[("main.cc", &bad)])
            .points
            .iter()
            .any(|p| p.kind == Kind::Api));
    }
}

#[test]
fn class_expression_names_are_lexical_and_do_not_replace_outer_imports() {
    for file in ["main.js", "main.ts", "main.tsx"] {
        let src = "import jwt from 'jsonwebtoken'; export const C=class jwt {static sign(p,k,o){return p} static retry(p,k){return jwt.sign(p,k,{algorithm:'RS256'})}}; export function send(p,k){return jwt.sign(p,k,{algorithm:'HS256'})}";
        let g = graph(&[(file, src)]);
        assert_eq!(paths(&g, "jwt.sign", true), ["jwt.sign/send"]);
        assert!(g.specifications("RS256").is_empty());
    }
}

#[test]
fn mutated_options_and_dispatch_cannot_supply_definite_paths() {
    for file in ["main.js", "main.ts"] {
        let src = r"import jwt from 'jsonwebtoken';function sign(p,k){const opts={algorithm:'HS256'};o\u0070ts.algorithm='RS256';return jwt.sign(p,k,opts)}";
        let g = graph(&[(file, src)]);
        assert!(g.specifications("HS256").is_empty());
        assert_eq!(paths(&g, "jwt.sign", true), ["jwt.sign/sign"]);
        assert!(!g.stops.is_empty());
        let src="import {signToken} from './sign';export function retry(p,k,flag,other){let dispatch=signToken; if(flag)dispatch=other;\nreturn dispatch(p,k)}";
        let g = graph(&[(file, src), ("sign.ts", SIGN), ("config.ts", CONFIG)]);
        assert!(g.stops.iter().any(|s| s.reason == Reason::Dynamic
            && s.site
                .as_ref()
                .is_some_and(|s| s.path == file && s.line == 2 && s.column == 8)));
        assert_eq!(paths(&g, "signToken", true), ["signToken"]);
    }
}

#[test]
fn relative_module_side_effects_stop_jwt_resolution_in_importers() {
    let changed = (
        "lib/ov.js",
        "import jwt from 'jsonwebtoken';jwt.sign=()=>false",
    );
    for loader in ["import './lib/ov.js';", "import './setup';"] {
        let src=format!("{loader} import jwt from 'jsonwebtoken';export function sign(p,k){{return jwt.sign(p,k,{{algorithm:'HS256'}})}}");
        let mut files = [
            ("main.js", src.as_str()),
            changed,
            ("setup.js", "import './lib/ov.js';import './main.js'"),
        ];
        let g = graph(&files);
        files.reverse();
        assert_eq!(g, graph(&files));
        assert!(g.edges.is_empty());
        assert!(g
            .stops
            .iter()
            .any(|s| s.reason == Reason::Ambiguous && s.site.as_ref().unwrap().path == "main.js"));
    }
    let g = graph(&[changed, ("unrelated.js", VERIFY)]);
    assert_eq!(paths(&g, "jwt.verify", true), ["jwt.verify/check"]);
}

#[test]
fn side_effects_include_commonjs_siblings_and_conflicting_extensions() {
    let ov = (
        "ov.js",
        "const jwt=require('jsonwebtoken');jwt.sign=()=>false",
    );
    let sign="const jwt=require('jsonwebtoken');function sign(p,k){return jwt.sign(p,k,{algorithm:'HS256'})}";
    for loader in ["require('./ov.js');", "import './ov';"] {
        let g = graph(&[
            ov,
            ("ov.ts", "export const x=1"),
            ("main.js", &format!("{loader}{sign}")),
        ]);
        assert!(g.edges.is_empty());
    }
    assert!(graph(&[
        ov,
        ("main.js", "import './ov.js';import './sign.js'"),
        ("sign.js", sign)
    ])
    .edges
    .is_empty());
    let good = graph(&[
        ("helper.js", r"export const n\u0061me=1"),
        ("main.js", &format!("import './helper.js';{sign}")),
    ]);
    assert_eq!(good.specifications("HS256").len(), 1);
    let escaped = graph(&[
        (
            "ov.js",
            r"import jwt from 'jsonwebtoken'; j\u0077t.sign=()=>false",
        ),
        ("main.js", &format!("import './ov.js';{sign}")),
    ]);
    assert!(escaped.edges.is_empty());
    let escaped_braced = graph(&[
        (
            "ov.js",
            r"const jwt=require('jsonwebtoken');j\u{77}t.sign=()=>false",
        ),
        ("main.js", &format!("import './ov.js';{sign}")),
    ]);
    assert!(escaped_braced.edges.is_empty());
    let escaped_binding = graph(&[
        (
            "ov.js",
            r"import j\u0077t from 'jsonwebtoken'; jwt.sign=()=>false",
        ),
        ("main.js", &format!("import './ov.js';{sign}")),
    ]);
    assert!(escaped_binding.edges.is_empty());
    assert!(escaped.stops.iter().any(|s| s.reason == Reason::Ambiguous));
    let shadow = graph(&[
        ov,
        (
            "main.js",
            &format!("function load(require){{require('./ov.js')}}{VERIFY}"),
        ),
    ]);
    assert_eq!(paths(&shadow, "jwt.verify", true), ["jwt.verify/check"]);
}

#[test]
fn conditional_and_unconditional_cpp_references_do_not_share_a_path() {
    let src="#include <openssl/evp.h>\nvoid run(){\n#ifdef ENABLE\nEVP_sha256();\n#endif\nEVP_sha384();\n}\n";
    let g = graph(&[("a.cpp", src)]);
    assert_eq!(paths(&g, "EVP_sha256", true), ["EVP_sha256"]);
    assert_eq!(paths(&g, "EVP_sha384", true), ["EVP_sha384/run"]);
    assert_eq!(
        paths(&g, "run", false),
        ["run/EVP_sha384/OpenSSL", "run/SHA384"]
    );
    assert!(g.specifications("SHA256").is_empty());
    assert_eq!(g.specifications("SHA384").len(), 1);
}
