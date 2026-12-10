//! A deliberately small directive grammar. No includes, templates or evaluation.
use pqc_scan_core::{
    recommendation::context::{SourceKind, SourceOccurrence},
    Detection, ScannableFile,
};
use pqc_scan_rules::RuleSet;

mod middleware;

pub(crate) struct ConfigurationFacts {
    format: &'static str,
    directives: Vec<(usize, usize, String, &'static str)>,
}

impl ConfigurationFacts {
    /// Parsed once per inspected file. Unrecognized scope invalidates the index.
    pub(crate) fn parse(file: &ScannableFile) -> Option<Self> {
        let text = file.text.as_deref()?;
        if text.len() > 512 * 1024 {
            return None;
        }
        if let Some(result) = middleware::parse(file) {
            return result;
        }
        let (format, role) = match file.file_name()? {
            "ssh_config" => ("openssh", "client"),
            "sshd_config" => ("openssh", "server"),
            "nginx.conf" => ("nginx", "tls_server"),
            _ => return None,
        };
        let mut result = Self {
            format,
            directives: Vec::new(),
        };
        let mut depth = Vec::<&str>::new();
        let mut offset = 0;
        for raw in text.split_inclusive('\n').take(50001) {
            let line = raw.split('#').next()?.trim();
            if line.contains(['{', '}']) && format == "openssh"
                || line.contains(['$', '\\', '"', '\''])
            {
                return None;
            }
            let words: Vec<_> = line.split_whitespace().take(65).collect();
            if words.len() > 64 {
                return None;
            }
            if let Some(first) = words.first() {
                if first.eq_ignore_ascii_case("include")
                    || first.eq_ignore_ascii_case("match")
                    || first.eq_ignore_ascii_case("host")
                {
                    return None;
                }
                if format == "nginx" {
                    if line.ends_with('{') {
                        if words.len() != 2
                            || depth.len() >= 16
                            || !["http", "events", "server"].contains(first)
                        {
                            return None;
                        }
                        if *first == "server" && depth.as_slice() != ["http"] {
                            return None;
                        }
                        depth.push(first);
                    } else if line == "}" {
                        depth.pop()?;
                    } else if !line.ends_with(';')
                        || line[..line.len() - 1].contains(['{', '}', ';'])
                    {
                        return None;
                    }
                }
                let allowed = if format == "nginx" {
                    depth.as_slice() == ["http", "server"]
                        && line.ends_with(';')
                        && words.len() >= 2
                } else {
                    words.len() == 2 && !words[1].starts_with(['+', '-', '^'])
                };
                if allowed {
                    if result.directives.len() >= 1024
                        || first.len() > 64
                        || !first.bytes().all(|b| b.is_ascii_alphabetic() || b == b'_')
                    {
                        return None;
                    }
                    let start = offset + raw.len() - raw.trim_start().len();
                    result.directives.push((
                        start,
                        offset + raw.split('#').next()?.trim_end().len(),
                        (*first).into(),
                        role,
                    ));
                }
            }
            offset += raw.len();
        }
        if offset != text.len() || !depth.is_empty() {
            return None;
        }
        for name in [
            "KexAlgorithms",
            "ssl_protocols",
            "ssl_ciphers",
            "ssl_conf_command",
        ] {
            if result
                .directives
                .iter()
                .filter(|(_, _, d, _)| d.eq_ignore_ascii_case(name))
                .count()
                > 1
            {
                return None;
            }
        }
        Some(result)
    }
    pub(crate) fn occurrence(
        &self,
        detection: &Detection,
        span: (usize, usize),
        rules: &RuleSet,
    ) -> Option<SourceOccurrence> {
        let index = self
            .directives
            .partition_point(|(start, _, _, _)| *start <= span.0)
            .checked_sub(1)?;
        let (start, end, directive, role) = &self.directives[index];
        if span.1 > *end || self.format == "nginx" && span.0 != *start {
            return None;
        }
        let occurrence = SourceOccurrence::from_source_binding(
            detection,
            span,
            "",
            SourceKind::Configuration,
            &format!("{}:{}", detection.rule_id, role),
            &[],
            rules,
        )?;
        let facts = occurrence.premises();
        (facts.get("occurrence.format").map(String::as_str) == Some(self.format)
            && facts
                .get("occurrence.directive")
                .is_some_and(|s| s.eq_ignore_ascii_case(directive))
            && facts.get("occurrence.role").map(String::as_str) == Some(*role))
        .then_some(occurrence)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn parsed(path: &str, text: &str) -> Option<ConfigurationFacts> {
        ConfigurationFacts::parse(&ScannableFile::from_bytes(
            path.into(),
            text.as_bytes().to_vec(),
        ))
    }

    fn envoy(role: &str, version: &str) -> String {
        let (prefix, context) = if role == "downstream" {
            (
                " listeners:\n - name: ingress\n   filter_chains:\n   - transport_socket:\n",
                "DownstreamTlsContext",
            )
        } else {
            (
                " clusters:\n - name: origin\n   transport_socket:\n",
                "UpstreamTlsContext",
            )
        };
        let indent = if role == "downstream" {
            "       "
        } else {
            "     "
        };
        format!("static_resources:\n{prefix}{indent}name: envoy.transport_sockets.tls\n{indent}typed_config:\n{indent}  '@type': type.googleapis.com/envoy.extensions.transport_sockets.tls.v3.{context}\n{indent}  common_tls_context:\n{indent}    tls_params:\n{indent}      tls_minimum_protocol_version: {version}\n")
    }

    #[test]
    fn middleware_roles_are_bound_to_the_local_structural_context() {
        let apache="<VirtualHost 127.0.0.1:443>\nSSLEngine on\nSSLProtocol -all +TLSv1.1\n</VirtualHost>\n";
        let p = parsed("httpd.conf", apache).unwrap();
        assert_eq!(
            (p.format, p.directives[0].2.as_str(), p.directives[0].3),
            ("apache", "SSLProtocol", "tls_server")
        );
        assert!(parsed(
            "httpd.conf",
            &apache.replace("SSLEngine on", "SSLEngine off")
        )
        .unwrap()
        .directives
        .is_empty());
        for bad in [
            apache.replace("<VirtualHost 127.0.0.1:443>", "<Directory /tmp>"),
            format!("Include other.conf\n{apache}"),
            apache.replace(
                "SSLProtocol -all +TLSv1.1",
                "SSLProtocol -all +TLSv1.1\nSSLProtocol -all +TLSv1.3",
            ),
        ] {
            assert!(parsed("httpd.conf", &bad).is_none());
        }
        let haproxy="frontend ingress\n bind 127.0.0.1:443 ssl crt peer.pem force-tlsv10\nbackend origin\n server dedicated 127.0.0.1:444 ssl verify required ca-file ca.pem verifyhost localhost ssl-min-ver TLSv1.0\n";
        let p = parsed("haproxy.cfg", haproxy).unwrap();
        assert_eq!(
            p.directives.iter().map(|d| d.3).collect::<Vec<_>>(),
            ["frontend", "backend"]
        );
        for text in [
            "backend origin\n server ssl 127.0.0.1:444 ssl-min-ver TLSv1.0\n",
            "backend origin\n server dedicated 127.0.0.1:444 ca-file ssl ssl-min-ver TLSv1.0\n",
        ] {
            assert!(parsed("haproxy.cfg", text).unwrap().directives.is_empty());
        }
        assert!(parsed(
            "haproxy.cfg",
            &haproxy.replace("frontend ingress", "listen ingress")
        )
        .unwrap()
        .directives
        .iter()
        .all(|d| d.3 != "frontend"));
        for role in ["downstream", "upstream"] {
            let text = envoy(role, "TLSv1_0");
            let p = parsed("envoy.yaml", &text).unwrap();
            assert_eq!(p.directives.len(), 1, "{text}");
            assert_eq!(p.directives[0].3, role);
            assert!(text[p.directives[0].0..p.directives[0].1]
                .contains("tls_minimum_protocol_version: TLSv1_0"));
            for bad in [
                format!("{text}node:\n metadata:\n  tls_minimum_protocol_version: TLSv1_0\n"),
                text.replace("tls_params:", "metadata:"),
                text.replace("TLSv1_0", "INVALID_TLS"),
                text.replace("tls_params:", "tls_params: &alias"),
            ] {
                let result = parsed("envoy.yaml", &bad);
                if bad.contains("node:") {
                    assert_eq!(result.unwrap().directives.len(), 1);
                } else {
                    assert!(result.is_none_or(|p| p.directives.is_empty()), "{bad}");
                }
            }
        }
    }

    #[test]
    fn comments_overrides_flow_and_unrecognized_files_cannot_lend_context() {
        for (file,text) in [("ssh_config","KexAlgorithms curve25519-sha256 # diffie-hellman-group1-sha1\n"),("httpd.conf","<VirtualHost *:443>\nSSLEngine on\nSSLProtocol TLSv1.3 # TLSv1.0\n</VirtualHost>\n")] {
            let p=parsed(file,text).unwrap();
            for (start,end,_,_) in p.directives { assert!(!text[start..end].contains('#')); }
        }
        for file in ["ssh_config", "sshd_config"] {
            assert!(parsed(
                file,
                "KexAlgorithms curve25519-sha256\nKexAlgorithms diffie-hellman-group1-sha1\n"
            )
            .is_none());
        }
        assert!(parsed("envoy.yaml","static_resources: {listeners: []}\nnode:\n metadata:\n  tls_minimum_protocol_version: TLSv1_0\n").is_none());
        assert!(parsed("notes.yaml", &envoy("downstream", "TLSv1_0")).is_none());
        assert!(parsed("envoy.json", r#"{"static_resources":{}}"#).is_none());
        let multiline=format!("{}node:\n metadata:\n  annotation: \"\nstatic_resources:\n  listeners:\n  - filter_chains:\n    - transport_socket:\n        typed_config:\n          common_tls_context:\n            tls_params:\n              tls_minimum_protocol_version: TLSv1_0\n\"\n",envoy("downstream","\n                TLSv1_0"));
        assert!(parsed("envoy.yaml", &multiline).is_none());
        assert!(parsed(
            "envoy.yaml",
            &envoy("downstream", "\n                TLSv1_0")
        )
        .is_none());
        let text = envoy(
            "downstream",
            "TLSv1_0 # tls_minimum_protocol_version: TLSv1_1",
        );
        let p = parsed("envoy.yaml", &text).unwrap();
        assert_eq!(p.directives.len(), 1);
        assert!(!text[p.directives[0].0..p.directives[0].1].contains('#'));
    }

    #[test]
    fn envoy_duplicate_keys_contexts_and_resource_limits_remain_unknown() {
        let text = envoy("downstream", "TLSv1_0");
        for bad in [
            text.replace(
                "tls_params:",
                "tls_params:\n             tls_minimum_protocol_version: TLSv1_0",
            ),
            text.replace(
                "typed_config:",
                "typed_config:\n         '@type': duplicate",
            ),
            format!("{text}static_resources:\n clusters: null\n"),
            format!("#{}\n{text}", "x".repeat(512 * 1024)),
            format!("{}{text}", "#\n".repeat(50_001)),
        ] {
            assert!(
                parsed("envoy.yaml", &bad).is_none(),
                "malformed/bounded context became known"
            );
        }
        let second = text
            .split_once(" listeners:\n")
            .unwrap()
            .1
            .replace("ingress", "other");
        let same = format!("{text}{second}");
        assert!(parsed("envoy.yaml", &same).unwrap().directives.is_empty());
        let different = format!("{text}{}", second.replace("TLSv1_0", "TLSv1_1"));
        let p = parsed("envoy.yaml", &different).unwrap();
        assert_eq!(p.directives.len(), 2);
        assert!(different[p.directives[0].0..p.directives[0].1].contains("TLSv1_0"));
        assert!(different[p.directives[1].0..p.directives[1].1].contains("TLSv1_1"));
        let one=second.replace("tls_minimum_protocol_version: TLSv1_0","tls_minimum_protocol_version: TLSv1_0\n             tls_maximum_protocol_version: TLSv1_3");
        let many = format!("static_resources:\n listeners:\n{}", one.repeat(513));
        assert!(parsed("envoy.yaml", &many).is_none());
        let mut deep = text + "node:\n";
        for n in 1..28 {
            deep += &format!("{}a:\n", " ".repeat(n));
        }
        deep += &format!("{}value: leaf\n", " ".repeat(28));
        assert!(parsed("envoy.yaml", &deep).is_none());
    }
}
