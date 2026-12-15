//! Reviewed compact presentation for unchanged bundled messages only.
//! Data-only/custom updates always retain their complete original constraints.
use crate::ReportLanguage;
use pqc_scan_core::{Finding, RecommendedAction, ScanDocument};
use pqc_scan_knowledge::Body;

pub(crate) struct Compact {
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

fn reviewed_message(
    doc: &ScanDocument,
    finding: &Finding,
    action: &RecommendedAction,
    lang: ReportLanguage,
) -> Option<pqc_scan_knowledge::Record> {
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
    Some(selected)
}

pub(crate) fn constraints(
    doc: &ScanDocument,
    finding: &Finding,
    action: &RecommendedAction,
    lang: ReportLanguage,
) -> Option<Compact> {
    let selected = reviewed_message(doc, finding, action, lang)?;
    let Body::Message { fields, .. } = &selected.body else {
        return None;
    };
    let id = fields.get("output_id")?.as_str();
    let (en,ja)=match id {
        "reference.java-jca"=>("JCA: ML-DSA needs a supported JDK 24+ and SUN rather than SunRsaSign.\nGenerate new keys and provision public SPKI through an authenticated channel; RSA keys cannot be reused.\nCheck peer formats; JWT, certificates and browsers require separate assessment.","JCAはML-DSA対応JDK（24以降）とSUNを確認します。\nRSA鍵は再利用せず、新しい鍵と公開SPKIの認証済み配布が必要です。\n相手側の形式、JWT・証明書・ブラウザー対応は別途確認します。"),
        "reference.java-bc"=>("Keep BC JCA; check bcprov API/release and register BC for string provider selection.\nJava 8 syntax does not prove Java 8 execution; JDK 24 is not required by BC.\nGenerate new keys and authenticate public SPKI provisioning.\nJWT, certificates and browsers need separate checks.","BC JCAのAPI・版・プロバイダー登録を確認します。\nJava 8の構文対応は同版での実行確認ではなく、BCにJDK 24は必須ではありません。\n新規鍵と公開SPKIの認証済み配布が必要です。\nJWT・証明書・ブラウザー対応は別途確認します。"),
        "reference.node-crypto-js"|"reference.node-crypto-ts"=>("Node crypto needs a supported Node.js 24.6.0+ release and an actual PQC-capable OpenSSL build.\nCheck the selected source format and API.\nGenerate new keys; authenticate public SPKI provisioning and review storage/rotation/peer encoding.\nReject keys other than ML-DSA-65, including 44/87, at the verifier; this type check does not authenticate the key.\nJWT, certificates and browsers need separate checks.","Node cryptoはNode.js 24.6.0以降の対応版と実際のOpenSSLビルド、ソース形式とAPIを確認します。\n新規鍵と公開SPKIの認証済み配布、鍵保管・更新・相手側形式の検討が必要です。\n検証側でML-DSA-65以外（44・87を含む）を拒否してください。鍵の型確認だけでは信頼性を確認できません。\nJWT・証明書・ブラウザー対応は別途確認します。"),
        "reference.node-webcrypto-js"|"reference.node-webcrypto-ts"=>("Node WebCrypto ML-DSA is experimental; check a supported Node.js 24.7.0+ release, OpenSSL build, the selected source format/API, applicable typings and key-pair guard.\nGenerate new keys and authenticate public SPKI provisioning; review storage/rotation/peer encoding.\nJWT, certificates and browsers need separate checks.","Node WebCryptoのML-DSAは実験的機能です。\nNode.js 24.7.0以降の対応版、OpenSSL、API・型定義と鍵ペアのガードを確認します。\n新規鍵と公開SPKIの認証済み配布、鍵保管・更新・相手側形式の検討が必要です。\nJWT・証明書・ブラウザー対応は別途確認します。"),
        "reference.pyca-mldsa"=>("Keep cryptography and inspect its loaded backend, not system libssl.\nGenerate new ML-DSA keys; authenticate the 1952-byte raw public key and algorithm identity.\nReject unsupported backend/provider, invalid encoding and invalid signature separately.\nNon-JWT only; TLS/certificates require separate checks.","cryptographyが読み込むbackendを確認します（システムlibsslからは判断しません）。\n新規鍵と1952-byte raw公開鍵・方式識別情報の認証済み配布が必要です。\n未対応・provider・形式・署名不一致のエラーを成功扱いせず、JWT・TLS・証明書対応は別途確認します。"),
        "reference.dotnet-mldsa"=>("Use .NET 10 with a compatible backend.\nIsSupported or a skipped operation is not successful execution.\nGenerate new keys and authenticate SPKI provisioning; SPKI APIs are experimental (SYSLIB5006).\nDistinguish unsupported platform from invalid encoding.\nJWT/TLS/certificates need separate checks.",".NET 10と対応backendを確認します。\nIsSupportedや処理のスキップだけでは成功と判断しません。\n新規鍵とSPKIの認証済み配布が必要で、SPKI APIは実験的機能（SYSLIB5006）です。\n未対応環境と形式エラーを区別し、JWT・TLS・証明書対応は別途確認します。"),
        "reference.go-tls"=>("Keep crypto/tls on supported Go 1.24+. This example requires non-FIPS TLS; preserve mandatory FIPS policy and assess a separate supported route where required.\nCheck effective tlsmlkem (0 disables hybrid).\nAuthenticate root provisioning and verify hostname.\nTrace the caller: a group-list helper does not install settings. Apply it to the intended tls.Config only when explicitly opted in; preserve suitable defaults.\nThe TLS1.2 RSA suite is an inspection entry point, not a hybrid-suite replacement. This example permits X25519 fallback; order/defaults and connection success do not prove hybrid negotiation or PQC certificate authentication.","crypto/tlsの対応版（Go 1.24以降）とtlsmlkem設定（0はハイブリッドを無効化）を確認します。この例は非FIPS向けです。FIPS必須環境では方針を維持し、別の対応経路を評価してください。\nCAを認証済み経路で配布し、ホスト名を検証します。\nグループ一覧だけでは設定は適用されません。呼び出し先を調べ、明示的に使う場合に対象のtls.Configへ設定してください。適切な既定設定は維持します。\nTLS1.2のRSA suite自体をハイブリッドsuiteへ置換する例ではありません。X25519へのfallbackを許可する例で、順序・接続成功はハイブリッド合意やPQC証明書認証の証明ではありません。"),
        "reference.rustls-tls"=>("Select aws-lc-rs and the required rustls features; assess ring/FIPS/backend changes separately.\nAuthenticate root provisioning and preserve certificate/hostname verification.\nThis example allows X25519 fallback. Verify the negotiated hybrid group; hybrid exchange does not imply PQC certificate authentication.","aws-lc-rsと必要なfeatureを有効にしてください。ring・FIPS・別バックエンドを使う構成は別途評価が必要です。\nCAの配布元を確認し、証明書・ホスト名の検証を維持してください。\nこの例はX25519へのフォールバックを許可します。実際に合意したハイブリッドグループを確認し、証明書のPQC署名とは区別してください。"),
        "reference.openssl-c"|"reference.openssl-cxx"=>("Keep OpenSSL; check EC/ECX/ML-KEM build support and setter return values.\nProvision peer certificate/key and authenticate the CA, port and expected DNS hostname; the fourth argument is a test-only group override.\nPreserve certificate/hostname verification.\nTLS1.3 hybrid exchange is not PQC certificate authentication.","OpenSSLのEC・ECX・ML-KEMビルド対応とsetterの戻り値を確認します。\n相手側の証明書・鍵を用意し、認証済みCA・接続port・DNS名を指定します（第4引数は試験用group指定）。\n証明書・ホスト名検証を維持します。\nTLS1.3のハイブリッド鍵共有はPQC証明書認証ではありません。"),
        "reference.ruby-tls"=>("Keep Ruby OpenSSL; check groups= and group wrapper methods separately from backend support.\nProvision peer certificate/key and authenticate CA, port and expected DNS hostname; the fourth argument is test-only.\nPreserve certificate/hostname verification.\nThis is a client example. For a server, adapt native context protocol/groups, preserve its certificate/key and authentication policy, and inspect negotiation from an authenticated client.\nTLS1.3 hybrid exchange is not PQC certificate authentication.","Ruby OpenSSLのgroups=とgroupをbackend対応とは別に確認します。\n相手側の証明書・鍵を用意し、認証済みCA・port・DNS名を指定します（第4引数は試験用）。\n証明書・ホスト名検証を維持します。\nクライアント用の例です。サーバーではネイティブcontextのプロトコル・group設定を調整し、証明書・鍵・認証方針を維持してください。認証済みクライアントから合意groupを確認します。\nTLS1.3のハイブリッド鍵共有はPQC証明書認証ではありません。"),
        "reference.php-openssl-mldsa" => ("Use a supported PHP 8.5+ release and an ML-DSA-capable OpenSSL build; verify actual PHP operations and the openssl.libctx provider policy rather than relying on the system OpenSSL command.\nProvision new ML-DSA-65 keys; pass a native private-key object to sign() and only an authenticated public key to verify(). Keep private keys local and authenticate public-key provisioning. Preserve the signed bytes and transport encoding.\nAlgorithm 0 requests native signing without an external digest. The native SPKI check identifies ML-DSA-65; it does not authenticate the input or establish its original canonical encoding. JWT/TLS/certificate compatibility needs separate assessment.", "サポート対象のPHP 8.5以降とML-DSA対応OpenSSLを使い、実処理とopenssl.libctxのプロバイダー方針を確認してください。システムのOpenSSLコマンドだけで判断しないでください。\n新しいML-DSA-65鍵を用意し、sign()にはネイティブの秘密鍵、verify()には認証済み公開鍵だけを渡してください。秘密鍵は外部へ渡さず、公開鍵は認証済み経路で配布します。署名対象のバイト列と転送用エンコードを維持します。\nalgorithm 0は外部digestなしの署名です。ネイティブSPKIの型検査はML-DSA-65の確認であり、元入力の正規性や信頼性の確認ではありません。JWT・TLS・証明書の互換性は別途確認してください。"),
        "reference.openssh-client"|"reference.openssh-server"=>("Keep the selected OpenSSH client/server role; check loaded backend/build and peer support. Provision host/user keys and authenticate known_hosts transfer; set endpoint, user, port and paths. Preserve StrictHostKeyChecking and public-key authentication. Hybrid exchange does not mean PQC host-key authentication.","OpenSSHのclient/serverの役割、実際のbackend・build・相手側対応を確認します。 ホスト鍵・ユーザー鍵とknown_hostsの認証済み配布を用意し、接続先・ユーザー・port・pathを設定します。 StrictHostKeyCheckingと公開鍵認証を維持します。 PQCホスト鍵認証を示すものではありません。"),
        "reference.nginx-tls"|"reference.apache-server"=>("Keep the selected server; verify the loaded backend, X25519MLKEM768 build and peer support. Provision peer certificate/key, authenticate CA transfer and preserve CA/DNS identity verification. Adapt test paths and required endpoint resources. Hybrid exchange does not mean PQC certificate authentication.","対象serverの実際のbackend・X25519MLKEM768ビルド・相手側対応を確認します。 証明書・鍵、CAの認証済み配布とCA・DNS名検証を維持し、試験用pathと必要な接続先の構成を環境に合わせます。 PQC証明書認証を示すものではありません。"),
        "reference.haproxy-frontend"|"reference.haproxy-backend"=>("Keep the selected HAProxy frontend/backend role and verify backend/build/peer support. Provision separate frontend and origin certificate/key/CA, keep combined.pem private and verify both TLS legs. SNI supplies verified identity; verifyhost only without SNI. Adapt test endpoints/paths; hybrid exchange is not PQC authentication.","HAProxyのfrontend/backendの役割とbackend・build・相手側対応を確認します。 frontendとoriginの証明書・鍵・CAを用意し、combined.pemを非公開に保ち両方のTLS区間を検証します。 SNIが検証名を指定し、verifyhostはSNIなしの場合に使われます。 試験用接続先・pathを調整し、PQC認証とは区別します。"),
        "reference.envoy-downstream"|"reference.envoy-upstream"=>("Keep the selected non-FIPS Envoy downstream/upstream role; check BoringSSL/build/peer support. Provision separate frontend and origin certificate/key/CA. Preserve trusted_ca and explicit upstream DNS SAN checks; SNI alone is not authentication. Verify both TLS legs and adapt test endpoints/paths; hybrid exchange is not PQC authentication.","Envoyのnon-FIPS・downstream/upstreamの役割とBoringSSL・build・相手側対応を確認します。 frontendとoriginの証明書・鍵・CAを用意し、trusted_caとupstreamのDNS SAN検証を維持します。 SNIだけでは認証できません。 両TLS区間と試験用接続先・pathを確認し、PQC認証とは区別します。"),
        _=>return None,
    };
    Some(Compact {
        constraints: if lang == ReportLanguage::Ja { ja } else { en }.into(),
    })
}

/// Short, reviewed next actions; original API/version notes remain in evidence.
pub(crate) fn strategy_steps(
    doc: &ScanDocument,
    finding: &Finding,
    action: &RecommendedAction,
    lang: ReportLanguage,
) -> Option<Vec<String>> {
    if !action.code_examples.is_empty() {
        return None;
    }
    let selected = reviewed_message(doc, finding, action, lang)?;
    let Body::Message { fields, .. } = selected.body else {
        return None;
    };
    let (en, ja): (&[&str], &[&str]) = match fields.get("output_id")?.as_str() {
        "strategy.java" => (&["If using these frameworks, check JOSE algorithm identifiers, key encoding and issuer/verifier support separately from JCA/BC and certificate support.", "Test the intended releases, provider/backend, peer interoperability and rollback in an isolated environment. Keep verification enabled; resolve unsupported or unknown conditions before deployment."], &["これらのフレームワークを使う場合は、JOSEの署名方式・鍵形式・発行側と検証側の対応を確認してください。JCA・BCや証明書の対応とは分けて調べます。", "隔離した環境で配備予定版・プロバイダー・バックエンド、相手との互換性と切り戻しを試してください。検証機能を維持し、未対応・未確認の条件を導入前に解消してください。"]),
        "strategy.node" => (&["If using these libraries, check the deployed Node/browser and JOSE algorithm allowlist; typings or key generation alone do not prove JWT signing support.", "Test the intended releases, provider/backend, peer interoperability and rollback in an isolated environment. Keep verification enabled; resolve unsupported or unknown conditions before deployment."], &["これらのライブラリを使う場合は、配備先のNode・ブラウザーとJOSEの許可する署名方式を確認してください。型定義や鍵生成だけでJWT署名への対応を判断しないでください。", "隔離した環境で配備予定版・プロバイダー・バックエンド、相手との互換性と切り戻しを試してください。検証機能を維持し、未対応・未確認の条件を導入前に解消してください。"]),
        "strategy.python" => (&["If using Paramiko, check the client/server role, key exchange, host-key signatures and authentication separately; primitive API support does not prove SSH support.", "Test the intended releases, provider/backend, peer interoperability and rollback in an isolated environment. Keep verification enabled; resolve unsupported or unknown conditions before deployment."], &["Paramikoを使う場合は、クライアント・サーバーの役割、鍵交換・ホスト鍵署名・認証を確認してください。暗号APIだけでSSHの対応を判断しないでください。", "隔離した環境で配備予定版・プロバイダー・バックエンド、相手との互換性と切り戻しを試してください。検証機能を維持し、未対応・未確認の条件を導入前に解消してください。"]),
        "strategy.go" => (&["If using CIRCL, check the operation, parameter set and caller protocol. Do not substitute a KEM for signatures or application data encryption.", "Test the intended releases, provider/backend, peer interoperability and rollback in an isolated environment. Keep verification enabled; resolve unsupported or unknown conditions before deployment."], &["CIRCLを使う場合は、操作・パラメーターと呼び出し側のプロトコルを確認してください。KEMを署名やデータ暗号化へそのまま置き換えないでください。", "隔離した環境で配備予定版・プロバイダー・バックエンド、相手との互換性と切り戻しを試してください。検証機能を維持し、未対応・未確認の条件を導入前に解消してください。"]),
        "strategy.rust" => (&["If using russh/RustCrypto, check SSH identifiers, peer negotiation and host-key authentication separately from primitives, rustls providers and JWT compatibility.", "Test the intended releases, provider/backend, peer interoperability and rollback in an isolated environment. Keep verification enabled; resolve unsupported or unknown conditions before deployment."], &["russh・RustCryptoを使う場合は、SSHの方式識別子・相手との合意・ホスト鍵認証を確認してください。暗号プリミティブ、rustlsのプロバイダー、JWTの互換性とは分けて調べます。", "隔離した環境で配備予定版・プロバイダー・バックエンド、相手との互換性と切り戻しを試してください。検証機能を維持し、未対応・未確認の条件を導入前に解消してください。"]),
        "strategy.native" => (&["If using BoringSSL/liboqs, check application TLS/X.509 support separately from liboqs primitives; do not substitute BoringSSL and OpenSSL APIs.", "Test the intended releases, provider/backend, peer interoperability and rollback in an isolated environment. Keep verification enabled; resolve unsupported or unknown conditions before deployment."], &["BoringSSL・liboqsを使う場合は、暗号APIとは別にアプリのTLS・X.509対応を確認してください。BoringSSLとOpenSSLのAPIは相互に置き換えられません。", "隔離した環境で配備予定版・プロバイダー・バックエンド、相手との互換性と切り戻しを試してください。検証機能を維持し、未対応・未確認の条件を導入前に解消してください。"]),
        "strategy.php" => (&["If using these PHP libraries, identify the actual operation and whether it uses a native extension. Distinguish JWT signing, TLS, framework AES and Sodium KEM; KEM support does not establish the other capabilities.", "Test the intended releases, provider/backend, peer interoperability and rollback in an isolated environment. Keep verification enabled; resolve unsupported or unknown conditions before deployment."], &["これらのPHPライブラリを使う場合は、実際の操作とネイティブ拡張の使用有無を調べてください。JWT署名・TLS・AES暗号化・SodiumのKEMは別の用途として確認します。", "隔離した環境で配備予定版・プロバイダー・バックエンド、相手との互換性と切り戻しを試してください。検証機能を維持し、未対応・未確認の条件を導入前に解消してください。"]),
        "strategy.ruby" => (&["If using ruby-jwt/net-ssh, check JOSE identifiers/key formats separately from SSH key exchange, host-key algorithms and peer support; linked OpenSSL alone is insufficient.", "Test the intended releases, provider/backend, peer interoperability and rollback in an isolated environment. Keep verification enabled; resolve unsupported or unknown conditions before deployment."], &["ruby-jwtではJOSEの署名方式・鍵形式を、net-sshでは鍵交換・ホスト鍵方式・相手側対応を確認してください。リンク先OpenSSLの機能だけで判断しないでください。", "隔離した環境で配備予定版・プロバイダー・バックエンド、相手との互換性と切り戻しを試してください。検証機能を維持し、未対応・未確認の条件を導入前に解消してください。"]),
        "native.verify-pqc-environment" => (&["Identify the linked library, build, enabled algorithms, provider/property policy and intended operation; OpenSSL PQC does not always require oqsprovider.", "For liboqs/liboqs-cpp/oqsprovider, check compatible releases, build flags and maintenance. Prototype integration alone does not establish production suitability.", "For TLS, test peer negotiation and certificate authentication separately. Do not replace suitable AES data encryption with a KEM."], &["リンク先ライブラリ・ビルド・有効な方式・プロバイダー設定と対象操作を確認してください。OpenSSLのPQC利用すべてにoqsproviderが必要なわけではありません。", "liboqs・liboqs-cpp・oqsproviderを使う場合は、互換版・ビルドフラグ・保守状況を確認してください。試作統合だけで本番への適性を判断しないでください。", "TLSでは相手との合意と証明書認証を別々に試してください。適切なAESのデータ暗号化をKEMへ置き換えないでください。"]),
        "php.verify-pqc-environment" => (&["Identify the loaded extension/backend and operation. Check the exact PHP/libsodium build requirements for Sodium KEM; X-Wing, standalone ML-KEM and TLS hybrid groups differ.", "For ext-pqcrypto or pqcrypto_compat, check versions, algorithms, maintenance and audits separately; Composer packages are not native extensions.", "For PHP OpenSSL, test the exposed API and provider actually in use. OpenSSL capabilities alone do not prove PHP KEM/TLS support; do not replace framework AES with a KEM."], &["読み込まれる拡張・バックエンドと対象操作を確認してください。Sodium KEMはPHP・libsodiumのビルド条件を照合し、X-Wing・単体ML-KEM・TLSグループを区別します。", "ext-pqcrypto・pqcrypto_compatを使う場合は、版・対応方式・保守・監査を別々に確認してください。Composerパッケージとネイティブ拡張は別です。", "PHP OpenSSLは実際のAPI・プロバイダーで試してください。OpenSSL単体の機能からPHPのKEM・TLS対応を判断せず、フレームワークのAESをKEMへ置き換えないでください。"]),
        "dotnet.verify-pqc-environment" => (&[
            "Identify the cryptographic API and parameter in use, then check the deployed .NET, package, OS and backend.",
            "Run the intended API on that deployment; family-level IsSupported does not establish support for every parameter.",
            "For TLS, separately verify key exchange, certificate signatures and peer support.",
        ], &[
            "使っている暗号API・パラメーターと、配備先の.NET・パッケージ・OS・暗号バックエンドを確認してください。",
            "配備先で対象APIを実行して確かめてください。IsSupportedだけでは個々のパラメーターへの対応を判断できません。",
            "TLSを使う箇所は、鍵共有・証明書の署名・接続相手の対応を別途確認してください。",
        ]),
        "strategy.dotnet" => (&[
            "If these libraries are in use, check the exact API, OS/provider, permitted token algorithms and key encoding at every verifier.",
            "Test interoperability and rollback with the intended releases, keeping signature verification enabled.",
        ], &[
            "これらのライブラリを使っている場合は、API・OS・プロバイダーに加え、トークンの署名方式と鍵形式をすべての検証側で確認してください。",
            "配備予定版で相互運用性と切り戻しを試し、既存の署名検証を維持してください。",
        ]),
        _ => return None,
    };
    Some(localized_step(lang, en, ja))
}

fn localized_step(lang: ReportLanguage, en: &[&str], ja: &[&str]) -> Vec<String> {
    if lang == ReportLanguage::Ja { ja } else { en }
        .iter()
        .map(|s| (*s).to_string())
        .collect()
}

/// Optional library-family advice is ancillary, not proof that a library is used.
pub(crate) fn is_library_strategy(
    doc: &ScanDocument,
    finding: &Finding,
    action: &RecommendedAction,
    lang: ReportLanguage,
) -> bool {
    let Some(record) = reviewed_message(doc, finding, action, lang) else {
        return false;
    };
    matches!(record.body, Body::Message { fields, .. }
        if fields.get("output_id").is_some_and(|id| id.starts_with("strategy.")))
}
