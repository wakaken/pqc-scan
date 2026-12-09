//! Reviewed compact presentation for unchanged bundled messages only.
//! Data-only/custom updates always retain their complete original constraints.
use crate::ReportLanguage;
use pqc_scan_core::{Finding, RecommendedAction, ScanDocument};
use pqc_scan_knowledge::Body;

pub(crate) struct Compact {
    pub status: String,
    pub constraints: String,
}

fn reviewed(record: &pqc_scan_knowledge::Record) -> bool {
    static BINDINGS: std::sync::OnceLock<std::collections::BTreeMap<String, String>> =
        std::sync::OnceLock::new();
    let bindings = BINDINGS.get_or_init(|| {
        serde_json::from_str(include_str!("guidance-compact-bindings.json"))
            .expect("reviewed compact bindings")
    });
    bindings.get(&record.id).is_some_and(|expected| {
        *expected
            == pqc_scan_knowledge::sha256(
                &serde_json::to_vec(&record.body).expect("serializable message"),
            )
    })
}

pub(crate) fn constraints(
    doc: &ScanDocument,
    finding: &Finding,
    action: &RecommendedAction,
    lang: ReportLanguage,
) -> Option<Compact> {
    let selected = doc.remediation_message(
        &finding.finding_id,
        action,
        if lang == ReportLanguage::Ja {
            "ja"
        } else {
            "en"
        },
    )?;
    let current = doc.knowledge_presentation()?.record(&selected.id)?;
    let original = pqc_scan_knowledge::bundled().record(&selected.id)?;
    if !reviewed(current) {
        return None;
    }
    if serde_json::to_string(&current.body).ok()? != serde_json::to_string(&original.body).ok()? {
        return None;
    }
    for id in &doc
        .remediation_guidance(&finding.finding_id, action)?
        .capability_refs
    {
        let current = doc.knowledge_presentation()?.record(id)?;
        let original = pqc_scan_knowledge::bundled().record(id)?;
        if !reviewed(current) {
            return None;
        }
        if serde_json::to_string(&current.body).ok()?
            != serde_json::to_string(&original.body).ok()?
        {
            return None;
        }
    }
    let Body::Message { fields, .. } = &selected.body else {
        return None;
    };
    let id = fields.get("output_id")?.as_str();
    let (en,ja)=match id {
        "reference.java-jca"=>("JCA: ML-DSA needs a supported JDK (introduced in 24) and SUN rather than SunRsaSign. Generate new keys and provision public SPKI through an authenticated channel; RSA keys cannot be reused. Check peer formats; JWT, certificates and browsers require separate assessment.","JCAはML-DSA対応JDK（24で導入）とSUNを確認します。RSA鍵は再利用せず、新しい鍵と公開SPKIの認証済み配布が必要です。相手側の形式、JWT・証明書・ブラウザー対応は別途確認します。"),
        "reference.java-bc"=>("Keep BC JCA; check bcprov API/release and register BC for string provider selection. Java 8 syntax does not prove Java 8 execution; JDK 24 is not required by BC. Generate new keys and authenticate public SPKI provisioning. JWT, certificates and browsers need separate checks.","BC JCAのAPI・版・プロバイダー登録を確認します。Java 8の構文対応は同版での実行確認ではなく、BCにJDK 24は必須ではありません。新規鍵と公開SPKIの認証済み配布が必要です。JWT・証明書・ブラウザー対応は別途確認します。"),
        "reference.node-crypto-js"|"reference.node-crypto-ts"=>("Node crypto needs the 24.6.0 feature boundary and an actual PQC-capable OpenSSL build. Check the selected source format and API. Generate new keys; authenticate public SPKI provisioning and review storage/rotation/peer encoding. JWT, certificates and browsers need separate checks.","Node cryptoは24.6.0の機能境界と実際のOpenSSLビルド、ソース形式とAPIを確認します。新規鍵と公開SPKIの認証済み配布、鍵保管・更新・相手側形式の検討が必要です。JWT・証明書・ブラウザー対応は別途確認します。"),
        "reference.node-webcrypto-js"|"reference.node-webcrypto-ts"=>("Node WebCrypto ML-DSA is experimental; check the 24.7.0 boundary, OpenSSL build, the selected source format/API, applicable typings and key-pair guard. Generate new keys and authenticate public SPKI provisioning; review storage/rotation/peer encoding. JWT, certificates and browsers need separate checks.","Node WebCryptoのML-DSAは実験的機能です。24.7.0の機能境界、OpenSSL、API・型定義と鍵ペアのガードを確認します。新規鍵と公開SPKIの認証済み配布、鍵保管・更新・相手側形式の検討が必要です。JWT・証明書・ブラウザー対応は別途確認します。"),
        "reference.pyca-mldsa"=>("Keep cryptography and inspect its loaded backend, not system libssl. Generate new ML-DSA keys; authenticate the 1952-byte raw public key and algorithm identity. Reject unsupported backend/provider, invalid encoding and invalid signature separately. Non-JWT only; TLS/certificates require separate checks.","cryptographyが読み込むbackendを確認します（システムlibsslからは判断しません）。新規鍵と1952-byte raw公開鍵・方式識別情報の認証済み配布が必要です。未対応・provider・形式・署名不一致のエラーを成功扱いせず、JWT・TLS・証明書対応は別途確認します。"),
        "reference.dotnet-mldsa"=>("Use .NET 10 with a compatible backend. IsSupported or a skipped operation is not successful execution. Generate new keys and authenticate SPKI provisioning; SPKI APIs are experimental (SYSLIB5006). Distinguish unsupported platform from invalid encoding. JWT/TLS/certificates need separate checks.",".NET 10と対応backendを確認します。IsSupportedや処理のスキップだけでは成功と判断しません。新規鍵とSPKIの認証済み配布が必要で、SPKI APIは実験的機能（SYSLIB5006）です。未対応環境と形式エラーを区別し、JWT・TLS・証明書対応は別途確認します。"),
        "reference.go-tls"=>("Keep crypto/tls on supported Go 1.24+; preserve mandatory FIPS policy and assess a separate supported route where required. Check effective tlsmlkem (0 disables hybrid). Authenticate root provisioning and verify hostname. This example permits X25519 fallback; order/defaults and connection success do not prove hybrid negotiation or PQC certificate authentication.","crypto/tlsの対応版（Go 1.24以降）、必須FIPS方針を維持した別の対応経路、tlsmlkem設定（0はハイブリッドを無効化）を確認します。CAを認証済み経路で配布し、ホスト名を検証します。X25519へのfallbackを許可する例で、順序・接続成功はハイブリッド合意やPQC証明書認証の証明ではありません。"),
        "reference.rustls-tls"=>("Keep rustls with explicitly selected aws-lc-rs and required features. Authenticate root provisioning and verify hostname. X25519 fallback is allowed; provider defaults, prefer-post-quantum and actual negotiation are distinct. ring/FIPS/backend changes need separate assessment; hybrid exchange does not imply PQC certificate authentication.","rustlsのaws-lc-rs選択と必要なfeatureを確認し、CAの認証済み配布とホスト名検証を維持します。X25519へのfallbackを許可する例です。既定値・prefer-post-quantum・実際の合意は区別し、ring・FIPS・backend変更は別途評価します。PQC証明書認証を示すものではありません。"),
        "reference.openssl-c"|"reference.openssl-cxx"=>("Keep OpenSSL; check EC/ECX/ML-KEM build support and setter return values. Provision peer certificate/key and authenticate the CA, port and expected DNS hostname; the fourth argument is a test-only group override. Preserve certificate/hostname verification. TLS1.3 hybrid exchange is not PQC certificate authentication.","OpenSSLのEC・ECX・ML-KEMビルド対応とsetterの戻り値を確認します。相手側の証明書・鍵を用意し、認証済みCA・接続port・DNS名を指定します（第4引数は試験用group指定）。証明書・ホスト名検証を維持します。TLS1.3のハイブリッド鍵共有はPQC証明書認証ではありません。"),
        "reference.ruby-tls"=>("Keep Ruby OpenSSL; check groups= and group wrapper methods separately from backend support. Provision peer certificate/key and authenticate CA, port and expected DNS hostname; the fourth argument is test-only. Preserve certificate/hostname verification. TLS1.3 hybrid exchange is not PQC certificate authentication.","Ruby OpenSSLのgroups=とgroupをbackend対応とは別に確認します。相手側の証明書・鍵を用意し、認証済みCA・port・DNS名を指定します（第4引数は試験用）。証明書・ホスト名検証を維持します。TLS1.3のハイブリッド鍵共有はPQC証明書認証ではありません。"),
        "reference.openssh-client"|"reference.openssh-server"=>("Keep the selected OpenSSH client/server role; check loaded backend/build and peer support. Provision host/user keys and authenticate known_hosts transfer; set endpoint, user, port and paths. Preserve StrictHostKeyChecking and public-key authentication. Hybrid exchange does not mean PQC host-key authentication.","OpenSSHのclient/serverの役割、実際のbackend・build・相手側対応を確認します。ホスト鍵・ユーザー鍵とknown_hostsの認証済み配布を用意し、接続先・ユーザー・port・pathを設定します。StrictHostKeyCheckingと公開鍵認証を維持します。PQCホスト鍵認証を示すものではありません。"),
        "reference.nginx-tls"|"reference.apache-server"=>("Keep the selected server; verify the loaded backend, X25519MLKEM768 build and peer support. Provision peer certificate/key, authenticate CA transfer and preserve CA/DNS identity verification. Adapt test paths and required endpoint resources. Hybrid exchange does not mean PQC certificate authentication.","対象serverの実際のbackend・X25519MLKEM768ビルド・相手側対応を確認します。証明書・鍵、CAの認証済み配布とCA・DNS名検証を維持し、試験用pathと必要な接続先の構成を環境に合わせます。PQC証明書認証を示すものではありません。"),
        "reference.haproxy-frontend"|"reference.haproxy-backend"=>("Keep the selected HAProxy frontend/backend role and verify backend/build/peer support. Provision separate frontend and origin certificate/key/CA, keep combined.pem private and verify both TLS legs. SNI supplies verified identity; verifyhost only without SNI. Adapt test endpoints/paths; hybrid exchange is not PQC authentication.","HAProxyのfrontend/backendの役割とbackend・build・相手側対応を確認します。frontendとoriginの証明書・鍵・CAを用意し、combined.pemを非公開に保ち両方のTLS区間を検証します。SNIが検証名を指定し、verifyhostはSNIなしの場合に使われます。試験用接続先・pathを調整し、PQC認証とは区別します。"),
        "reference.envoy-downstream"|"reference.envoy-upstream"=>("Keep the selected non-FIPS Envoy downstream/upstream role; check BoringSSL/build/peer support. Provision separate frontend and origin certificate/key/CA. Preserve trusted_ca and explicit upstream DNS SAN checks; SNI alone is not authentication. Verify both TLS legs and adapt test endpoints/paths; hybrid exchange is not PQC authentication.","Envoyのnon-FIPS・downstream/upstreamの役割とBoringSSL・build・相手側対応を確認します。frontendとoriginの証明書・鍵・CAを用意し、trusted_caとupstreamのDNS SAN検証を維持します。SNIだけでは認証できません。両TLS区間と試験用接続先・pathを確認し、PQC認証とは区別します。"),
        _=>return None,
    };
    let jp = lang == ReportLanguage::Ja;
    let choose = |en: &str, ja: &str| if jp { ja.to_string() } else { en.to_string() };
    let guidance = doc.remediation_guidance(&finding.finding_id, action)?;
    let mut status = match guidance.applicability {
        pqc_scan_knowledge::GuidanceApplicability::Conditional => choose(
            "Conditional reference · Environment unconfirmed",
            "条件付き参考例・環境は未確認",
        ),
        pqc_scan_knowledge::GuidanceApplicability::Matched => choose(
            "Static conditions matched · Verify deployment",
            "静的条件に一致・配備環境は別途検証",
        ),
        pqc_scan_knowledge::GuidanceApplicability::Strategy => {
            choose("Investigation strategy", "調査の方針")
        }
    };
    if let Some(role) = doc.migration_role(&finding.finding_id, action) {
        status.push_str(&choose(
            match role {
                pqc_scan_knowledge::MigrationRole::Primary => " · Primary",
                pqc_scan_knowledge::MigrationRole::Alternative => " · Alternative",
            },
            match role {
                pqc_scan_knowledge::MigrationRole::Primary => "・主な移行案",
                pqc_scan_knowledge::MigrationRole::Alternative => "・別の選択肢",
            },
        ));
    }
    if doc
        .migration_guidance(&finding.finding_id, action)
        .is_some()
    {
        status.push_str(&choose(
            " · After required upgrade/configuration",
            "・必要な更新・設定後の環境向け",
        ));
    }
    Some(Compact {
        status,
        constraints: if jp { ja } else { en }.into(),
    })
}
