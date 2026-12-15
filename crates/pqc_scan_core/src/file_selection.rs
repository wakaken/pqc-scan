//! Pre-inspection policies. Secret-key paths and keystores are always excluded;
//! the media/binary opt-out cannot override the data-minimization boundary.
use std::path::Path;
#[derive(Debug, Clone, Copy, Default)]
pub struct FileSelection {
    pub include_non_scannable: bool,
}
pub(crate) const POLICY_LABEL: &str = "known non-scannable media, archives and binary data";
/// Path-only exclusion: do not open a file to decide whether it holds secrets.
/// Generic PEM/DER/ASC files are ambiguous and still require bounded public inspection.
pub fn is_secret_key_path(path: &Path) -> bool {
    let name = path
        .file_name()
        .unwrap_or_default()
        .to_string_lossy()
        .to_ascii_lowercase();
    let ext = path
        .extension()
        .unwrap_or_default()
        .to_string_lossy()
        .to_ascii_lowercase();
    if matches!(
        ext.as_str(),
        "key"
            | "p8"
            | "pk8"
            | "pkcs8"
            | "pkcs1"
            | "ppk"
            | "pvk"
            | "snk"
            | "p12"
            | "pfx"
            | "pkcs12"
            | "jks"
            | "jceks"
            | "bcfks"
            | "bks"
            | "uber"
            | "keystore"
            | "truststore"
            | "keytab"
            | "kdb"
            | "kdbx"
    ) {
        return true;
    }
    if matches!(name.as_str(), "secring.gpg" | "secring.pgp") {
        return true;
    }
    // Preserve public sidecars and source/configuration files using these names.
    let stem = if matches!(ext.as_str(), "pem" | "der" | "asc") {
        path.file_stem()
            .unwrap_or_default()
            .to_string_lossy()
            .to_ascii_lowercase()
    } else if path.extension().is_none() {
        name
    } else {
        return false;
    };
    private_key_basename(stem)
}

fn private_key_basename(stem: String) -> bool {
    matches!(
        stem.as_str(),
        "id_rsa"
            | "id_dsa"
            | "id_ecdsa"
            | "id_ed25519"
            | "id_ecdsa_sk"
            | "id_ed25519_sk"
            | "id_ed448"
            | "id_xmss"
            | "identity"
            | "privkey"
            | "private"
            | "privatekey"
            | "private_key"
            | "private-key"
    ) || stem.starts_with("ssh_host_") && stem.ends_with("_key")
        || ["privkey", "privatekey", "private_key", "private-key"]
            .iter()
            .any(|prefix| {
                stem.strip_prefix(prefix).is_some_and(|tail| {
                    tail.starts_with(['-', '_', '.'])
                        || !tail.is_empty() && tail.bytes().all(|b| b.is_ascii_digit())
                })
            })
}

pub(crate) const SECRET_POLICY_LABEL: &str =
    "known secret-key files and keystores (always excluded before reading)";

pub(crate) fn known_extension(path: &Path) -> bool {
    let ext = path
        .extension()
        .and_then(|s| s.to_str())
        .unwrap_or("")
        .to_ascii_lowercase();
    matches!(
        ext.as_str(),
        "png"
            | "jpg"
            | "jpeg"
            | "gif"
            | "bmp"
            | "ico"
            | "webp"
            | "tif"
            | "tiff"
            | "heic"
            | "heif"
            | "avif"
            | "jxl"
            | "jp2"
            | "icns"
            | "psd"
            | "dds"
            | "cur"
            | "tga"
            | "exr"
            | "ktx"
            | "j2c"
            | "pfm"
            | "glb"
            | "mp3"
            | "mp4"
            | "wav"
            | "webm"
            | "mov"
            | "avi"
            | "ogg"
            | "oga"
            | "flac"
            | "woff"
            | "woff2"
            | "ttf"
            | "otf"
            | "eot"
            | "zip"
            | "gz"
            | "tgz"
            | "tar"
            | "xz"
            | "lzma"
            | "bz2"
            | "zst"
            | "z"
            | "br"
            | "lz4"
            | "7z"
            | "rar"
            | "jar"
            | "war"
            | "ear"
            | "egg"
            | "whl"
            | "wasm"
            | "exe"
            | "dll"
            | "so"
            | "dylib"
            | "o"
            | "obj"
            | "class"
            | "pyc"
            | "pyc-tpl"
            | "mo"
            | "pb"
            | "binpb"
            | "desc"
            | "pdf"
    )
}
pub(crate) fn protects_crypto(path: &Path) -> bool {
    let ext = path
        .extension()
        .and_then(|s| s.to_str())
        .unwrap_or("")
        .to_ascii_lowercase();
    matches!(
        ext.as_str(),
        "pem" | "crt" | "cer" | "der" | "pub" | "asc" | "kbx"
    )
}
pub(crate) fn non_text(path: &Path, bytes: &[u8]) -> bool {
    !protects_crypto(path)
        && !crate::text_encoding::has_wide_bom(bytes)
        && crate::text_encoding::decode(bytes).is_none()
}

const DEFAULT_EXCLUDES: &[&str] = &[".git", "node_modules", "target", "dist", "docs"];

pub(crate) enum FileCheck {
    TooLarge,
    InspectContent,
    Select,
}

#[derive(Debug, Clone, serde::Serialize)]
pub struct InspectionScope {
    #[serde(skip)]
    selection: ScanSelection,
    max_file_size_bytes: usize,
    git_ignore: bool,
    git_global: bool,
    git_exclude: bool,
    default_excludes: Vec<&'static str>,
    markdown_excluded: bool,
}

impl InspectionScope {
    pub(crate) fn new(max_file_size_bytes: usize, selection: ScanSelection) -> Self {
        let mut default_excludes = DEFAULT_EXCLUDES.to_vec();
        default_excludes.push(SECRET_POLICY_LABEL);
        if !selection.files.include_non_scannable {
            default_excludes.push(POLICY_LABEL);
        }
        if selection.exclude_tests {
            default_excludes.extend([
                TEST_POLICY_LABEL,
                "syntax-proven Rust inline test findings (explicit opt-out)",
            ]);
        }
        Self {
            selection,
            max_file_size_bytes,
            git_ignore: true,
            git_global: true,
            git_exclude: true,
            default_excludes,
            markdown_excluded: true,
        }
    }

    pub(crate) fn register_root_policy(&mut self) {
        self.default_excludes
            .push("root .pqcignore patterns (explicit opt-out)");
    }

    // The root file's name is in scope, its ancestors are not. Display labels
    // in default_excludes must never become directory matching patterns.
    pub(crate) fn excludes(&self, root: &Path, path: &Path, custom: impl FnOnce() -> bool) -> bool {
        is_secret_key_path(path)
            || (self.selection.exclude_tests && test_path(root, path))
            || self.excluded_by_default(root, path)
            || custom()
            || (!self.selection.files.include_non_scannable && known_extension(path))
    }

    fn excluded_by_default(&self, root: &Path, path: &Path) -> bool {
        let relative = if path == root {
            path.file_name().map(Path::new).unwrap_or(path)
        } else {
            path.strip_prefix(root).unwrap_or(path)
        };
        relative.components().any(|c| {
            let value = c.as_os_str().to_string_lossy();
            DEFAULT_EXCLUDES
                .iter()
                .any(|name| value.eq_ignore_ascii_case(name))
        }) || (self.markdown_excluded
            && relative
                .extension()
                .is_some_and(|ext| ext.eq_ignore_ascii_case("md")))
    }
    pub(crate) fn check_file(&self, path: &Path, size: u64) -> FileCheck {
        if size > self.max_file_size_bytes as u64 {
            FileCheck::TooLarge
        } else if self.selection.files.include_non_scannable || protects_crypto(path) {
            FileCheck::Select
        } else {
            FileCheck::InspectContent
        }
    }

    pub fn max_file_size_bytes(&self) -> usize {
        self.max_file_size_bytes
    }
    pub fn default_excludes(&self) -> &[&'static str] {
        &self.default_excludes
    }
    pub fn markdown_excluded(&self) -> bool {
        self.markdown_excluded
    }
    pub fn git_ignore(&self) -> bool {
        self.git_ignore
    }
    pub fn git_global(&self) -> bool {
        self.git_global
    }
    pub fn git_exclude(&self) -> bool {
        self.git_exclude
    }
}

/// Additive scan scope; existing FileSelection callers keep their defaults.
#[derive(Debug, Clone, Copy, Default)]
pub struct ScanSelection {
    pub files: FileSelection,
    pub exclude_tests: bool,
}
impl From<FileSelection> for ScanSelection {
    fn from(files: FileSelection) -> Self {
        Self {
            files,
            exclude_tests: false,
        }
    }
}
pub(crate) const TEST_POLICY_LABEL: &str =
    "test directories and test filename conventions (explicit opt-out)";

/// Conservative path convention matching, relative to the selected root.
/// Inline tests are handled separately by syntax-proven detector ranges.
pub fn is_test_path(path: &Path) -> bool {
    test_path(Path::new(""), path)
}

pub(crate) fn test_path(root: &Path, path: &Path) -> bool {
    let relative = path.strip_prefix(root).unwrap_or(path);
    let test_dir = |s: &str| {
        matches!(
            s,
            "test"
                | "tests"
                | "__tests__"
                | "__test__"
                | "spec"
                | "specs"
                | "testsuite"
                | "test-suite"
                | "test-framework"
        )
    };
    if relative.parent().is_some_and(|parent| {
        parent
            .components()
            .any(|c| c.as_os_str().to_str().is_some_and(test_dir))
    }) {
        return true;
    }
    let name = path.file_name().and_then(|s| s.to_str()).unwrap_or("");
    test_filename(name) || name.ends_with("Test.java") || name.ends_with("Tests.java")
}

fn test_filename(name: &str) -> bool {
    matches!(name, "tests.py" | "tests.rs")
        || name.starts_with("test_") && name.ends_with(".py")
        || name.ends_with("_test.py")
        || name.ends_with("_test.go")
        || name.ends_with("_spec.rb")
        || name.ends_with("_test.rb")
        || ["js", "jsx", "ts", "tsx", "mjs", "cjs", "mts", "cts"]
            .iter()
            .any(|ext| {
                name.ends_with(&format!(".test.{ext}")) || name.ends_with(&format!(".spec.{ext}"))
            })
}

#[cfg(test)]
mod test_selection_tests {
    use super::*;
    #[test]
    fn matches_conventions_without_matching_ancestors_or_similar_names() {
        let root = Path::new("/tests/customer-app");
        for relative in [
            "tests/token.py",
            "testsuite/keys/example.pem",
            "test-suite/data/key.pem",
            "test-framework/oauth/src/main/java/Key.java",
            "src/test/java/Key.java",
            "__tests__/jwt.ts",
            "spec/key_spec.rb",
            "test_key.py",
            "key_test.go",
            "key.test.ts",
            "key.spec.js",
            "KeyTest.java",
            "key_test.rb",
            "src/tests.rs",
            "app/tests.py",
            "key.test.mts",
            "key.spec.cts",
        ] {
            assert!(test_path(root, &root.join(relative)), "{relative}");
        }
        for relative in [
            "src/main.py",
            "contest.py",
            "src/testsuite-client/key.py",
            "src/testing/key.py",
            "testdata/key.py",
            "src/lib.rs",
            "latest.js",
            "Key.java",
        ] {
            assert!(!test_path(root, &root.join(relative)), "{relative}");
        }
        assert!(test_path(
            Path::new("/app/test_key.py"),
            Path::new("/app/test_key.py")
        ));
    }
}

#[cfg(test)]
mod secret_path_tests {
    use super::*;

    #[test]
    fn recognizes_secret_paths_but_keeps_public_and_source_paths() {
        for name in [
            "id_rsa",
            "ID_ED25519",
            "id_ecdsa_sk",
            "id_ed25519_sk",
            "id_dsa.pem",
            "ssh_host_ecdsa_key",
            "privkey.pem",
            "privkey1.pem",
            "private-key.der",
            "private_key_backup.pem",
            "server.KEY",
            "key.p8",
            "key.pk8",
            "key.pkcs8",
            "key.pkcs1",
            "putty.ppk",
            "key.pvk",
            "key.snk",
            "private.asc",
            "secring.gpg",
            "secring.pgp",
            "bundle.p12",
            "bundle.PFX",
            "store.pkcs12",
            "trust.jks",
            "store.jceks",
            "store.bcfks",
            "store.bks",
            "store.uber",
            "store.keystore",
            "store.truststore",
            "server.keytab",
            "store.kdb",
            "store.kdbx",
        ] {
            assert!(is_secret_key_path(Path::new(name)), "{name}");
        }
        for name in [
            "id_rsa.pub",
            "ssh_host_ed25519_key.pub",
            "public.pem",
            "public.asc",
            "pubring.gpg",
            "public.der",
            "public.crt",
            "public.cer",
            "authorized_keys",
            "private_key.rs",
            "private_key.py",
            "private-key.conf",
            "key.pem",
            "id_rsa.js",
            "private.pem.pub",
        ] {
            assert!(!is_secret_key_path(Path::new(name)), "{name}");
        }
    }
}

#[test]
fn file_limits_are_inclusive_and_never_narrow_metadata_sizes() {
    let path = Path::new("code.rs");
    let scope = InspectionScope::new(4, ScanSelection::default());
    assert!(matches!(
        scope.check_file(path, 4),
        FileCheck::InspectContent
    ));
    for size in [5, 1u64 << 32, u64::MAX] {
        assert!(matches!(scope.check_file(path, size), FileCheck::TooLarge));
        assert!(matches!(
            scope.check_file(Path::new("cert.der"), size),
            FileCheck::TooLarge
        ));
    }
    assert!(matches!(
        scope.check_file(Path::new("cert.der"), 4),
        FileCheck::Select
    ));
    assert!(!scope.excludes(Path::new(""), Path::new(POLICY_LABEL), || false));
    assert!(
        scope.excludes(Path::new(""), Path::new("secret.key"), || panic!(
            "secret path reached custom matcher"
        ))
    );
}
