const PAYLOAD_LIMIT: usize = 32 * 1024 * 1024;

pub(crate) fn encode(value: &impl serde::Serialize) -> Option<Vec<u8>> {
    struct Limited(Vec<u8>);
    impl std::io::Write for Limited {
        fn write(&mut self, bytes: &[u8]) -> std::io::Result<usize> {
            if bytes.len() > PAYLOAD_LIMIT.saturating_sub(self.0.len()) {
                return Err(std::io::Error::other("cache_limit"));
            }
            self.0.extend_from_slice(bytes);
            Ok(bytes.len())
        }
        fn flush(&mut self) -> std::io::Result<()> {
            Ok(())
        }
    }
    let mut writer = Limited(Vec::new());
    serde_json::to_writer(&mut writer, value).ok()?;
    Some(writer.0)
}

// Private authenticated derivative, never an authority for package contents.
// Original file hashes are checked before lookup. A compromised local user/key
// is outside this owner-private cache boundary, as is collector authentication.
#[cfg(any(target_os = "linux", target_os = "macos"))]
mod unix {
    use cap_fs_ext::{FollowSymlinks, OpenOptionsFollowExt};
    use cap_std::fs::{Dir, MetadataExt, OpenOptions, OpenOptionsExt};
    use hmac::{Hmac, KeyInit, Mac};
    use sha2_cache::Sha256;
    use std::{
        io::{Read, Write},
        os::{
            fd::AsRawFd,
            unix::fs::{DirBuilderExt, OpenOptionsExt as StdOptionsExt},
        },
        path::Path,
    };

    const LIMIT: usize = super::PAYLOAD_LIMIT;
    const ENTRIES: usize = 32;
    const MAGIC: &[u8] = b"PQC-KB-CACHE-1\n";
    pub struct Cache {
        dir: Dir,
        key: [u8; 32],
    }
    fn private(meta: &cap_std::fs::Metadata, directory: bool) -> bool {
        meta.uid() == unsafe { libc::geteuid() }
            && meta.mode() & 0o7777 == if directory { 0o700 } else { 0o600 }
            && if directory {
                meta.is_dir()
            } else {
                meta.is_file() && meta.nlink() == 1
            }
    }
    // Darwin ACLs can grant access beyond mode bits. SDK sys/acl.h supplies
    // ACL_TYPE_EXTENDED=0x100 and ACL_FIRST_ENTRY=0. Reject any extended ACL.
    #[cfg(target_os = "macos")]
    fn private_acl(fd: std::os::fd::RawFd) -> bool {
        use std::ffi::c_void;
        unsafe extern "C" {
            fn acl_get_fd_np(fd: i32, kind: i32) -> *mut c_void;
            fn acl_valid(acl: *mut c_void) -> i32;
            fn acl_get_entry(acl: *mut c_void, entry_id: i32, entry: *mut *mut c_void) -> i32;
            fn acl_free(acl: *mut c_void) -> i32;
        }
        // macOS acl_get_entry returns -1/EINVAL at the end, rather than the
        // POSIX zero-at-end convention; validate the ACL before checking emptiness.
        unsafe {
            let acl = acl_get_fd_np(fd, 0x100);
            if acl.is_null() {
                return std::io::Error::last_os_error().raw_os_error() == Some(libc::ENOENT);
            }
            let mut entry = std::ptr::null_mut();
            let valid = acl_valid(acl) == 0;
            let result = acl_get_entry(acl, 0, &mut entry);
            let empty = result == -1
                && std::io::Error::last_os_error().raw_os_error() == Some(libc::EINVAL);
            acl_free(acl);
            valid && empty
        }
    }
    #[cfg(target_os = "linux")]
    fn private_acl(_: std::os::fd::RawFd) -> bool {
        true
    }
    fn options() -> OpenOptions {
        let mut o = OpenOptions::new();
        o.read(true)
            .follow(FollowSymlinks::No)
            .custom_flags(libc::O_NONBLOCK);
        o
    }
    fn read(dir: &Dir, name: &str, limit: usize) -> Option<Vec<u8>> {
        let file = dir.open_with(name, &options()).ok()?;
        let meta = file.metadata().ok()?;
        if !private(&meta, false) || !private_acl(file.as_raw_fd()) || meta.len() > limit as u64 {
            return None;
        }
        let mut bytes = Vec::new();
        file.take((limit + 1) as u64).read_to_end(&mut bytes).ok()?;
        (bytes.len() <= limit).then_some(bytes)
    }
    fn create(dir: &Dir, name: &str) -> Option<cap_std::fs::File> {
        let mut o = OpenOptions::new();
        o.write(true)
            .create_new(true)
            .mode(0o600)
            .follow(FollowSymlinks::No)
            .custom_flags(libc::O_NONBLOCK);
        let file = dir.open_with(name, &o).ok()?;
        if !file.metadata().is_ok_and(|m| private(&m, false)) || !private_acl(file.as_raw_fd()) {
            let _ = dir.remove_file(name);
            return None;
        }
        Some(file)
    }
    impl Cache {
        pub fn open(path: &Path) -> Option<Self> {
            // O_NOFOLLOW protects the selected cache root too. All later access
            // stays relative to this checked descriptor, even if it is renamed.
            std::fs::DirBuilder::new()
                .recursive(true)
                .mode(0o700)
                .create(path)
                .ok()?;
            let file = std::fs::OpenOptions::new()
                .read(true)
                .custom_flags(libc::O_NOFOLLOW | libc::O_DIRECTORY | libc::O_NONBLOCK)
                .open(path)
                .ok()?;
            let dir = Dir::from_std_file(file);
            if !private(&dir.dir_metadata().ok()?, true) || !private_acl(dir.as_raw_fd()) {
                return None;
            }
            if let Some(mut file) = create(&dir, "key") {
                let mut key = [0u8; 32];
                if getrandom::fill(&mut key).is_err()
                    || file.write_all(&key).is_err()
                    || file.sync_all().is_err()
                {
                    let _ = dir.remove_file("key");
                    return None;
                }
            }
            let bytes = read(&dir, "key", 32)?;
            let key = bytes.try_into().ok()?;
            Some(Self { dir, key })
        }
        fn name(package: &str) -> String {
            format!(
                "{}.bin",
                crate::sha256(format!("{}:{package}", crate::cache_engine_id()).as_bytes())
            )
        }
        fn mac(&self, package: &str) -> Hmac<Sha256> {
            let mut mac = Hmac::<Sha256>::new_from_slice(&self.key).expect("fixed HMAC key");
            for part in [
                MAGIC,
                crate::cache_engine_id().as_bytes(),
                package.as_bytes(),
            ] {
                mac.update(&(part.len() as u64).to_be_bytes());
                mac.update(part);
            }
            mac
        }
        pub fn read(&self, package: &str) -> Option<Vec<u8>> {
            let bytes = read(&self.dir, &Self::name(package), LIMIT + MAGIC.len() + 32)?;
            let rest = bytes.strip_prefix(MAGIC)?;
            if rest.len() < 32 {
                return None;
            }
            let (tag, payload) = rest.split_at(32);
            let mut mac = self.mac(package);
            mac.update(payload);
            mac.verify_slice(tag).ok()?;
            Some(payload.to_vec())
        }
        pub fn write(&self, package: &str, payload: &[u8]) {
            if payload.len() > LIMIT {
                return;
            }
            let mut o = options();
            o.write(true).create(true).mode(0o600);
            let Ok(lock) = self.dir.open_with("writer.lock", &o) else {
                return;
            };
            if !lock.metadata().is_ok_and(|m| private(&m, false)) || !private_acl(lock.as_raw_fd())
            {
                return;
            }
            // The descriptor holds the lock through publication; process death
            // releases it. Readers never wait and failed writers cannot block scans.
            if unsafe { libc::flock(lock.as_raw_fd(), libc::LOCK_EX | libc::LOCK_NB) } != 0 {
                return;
            }
            let name = Self::name(package);
            let Ok(entries) = self.dir.entries() else {
                return;
            };
            let mut count = 0;
            for (i, entry) in entries.enumerate() {
                if i > ENTRIES + 4 {
                    return;
                }
                let Ok(entry) = entry else {
                    return;
                };
                count_cache_file(&mut count, entry);
            }
            if count >= ENTRIES && self.dir.symlink_metadata(&name).is_err() {
                return;
            }
            let mut random = [0u8; 16];
            if getrandom::fill(&mut random).is_err() {
                return;
            }
            let temporary = format!("temp-{}", hex::encode(random));
            let Some(mut file) = create(&self.dir, &temporary) else {
                return;
            };
            let mut mac = self.mac(package);
            mac.update(payload);
            let tag = mac.finalize().into_bytes();
            let publish = || -> std::io::Result<()> {
                file.write_all(MAGIC)?;
                file.write_all(&tag)?;
                file.write_all(payload)?;
                file.sync_all()?;
                self.dir.rename(&temporary, &self.dir, &name)
            };
            let _ = {
                let mut publish = publish;
                publish()
            };
            let _ = self.dir.remove_file(&temporary);
        }
    }

    fn count_cache_file(count: &mut usize, entry: cap_std::fs::DirEntry) {
        if entry
            .file_name()
            .to_str()
            .is_some_and(|n| n.ends_with(".bin"))
        {
            *count += 1;
        }
    }
}
#[cfg(any(target_os = "linux", target_os = "macos"))]
pub(crate) use unix::Cache;

// Never assume POSIX ownership/mode guarantees on another platform.
#[cfg(not(any(target_os = "linux", target_os = "macos")))]
pub(crate) struct Cache;
#[cfg(not(any(target_os = "linux", target_os = "macos")))]
impl Cache {
    pub fn open(_: &std::path::Path) -> Option<Self> {
        None
    }
    pub fn read(&self, _: &str) -> Option<Vec<u8>> {
        None
    }
    pub fn write(&self, _: &str, _: &[u8]) {}
}

#[cfg(all(test, any(target_os = "linux", target_os = "macos")))]
mod tests {
    use super::Cache;
    use std::{
        os::unix::fs::{symlink, PermissionsExt},
        path::PathBuf,
    };
    struct Temp(PathBuf);
    impl Temp {
        fn new() -> Self {
            let mut random = [0; 16];
            getrandom::fill(&mut random).unwrap();
            Self(std::env::temp_dir().join(format!("pqc-private-cache-{}", hex::encode(random))))
        }
        fn entry(&self) -> PathBuf {
            std::fs::read_dir(&self.0)
                .unwrap()
                .map(|p| p.unwrap().path())
                .find(|p| p.extension().is_some_and(|e| e == "bin"))
                .unwrap()
        }
    }
    impl Drop for Temp {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }
    #[test]
    fn authenticated_cache_rejects_corruption_foreign_content_and_unsafe_files() {
        let temp = Temp::new();
        let cache = Cache::open(&temp.0).expect("private directory supported");
        cache.write("package-a", b"validated payload");
        assert_eq!(cache.read("package-a").unwrap(), b"validated payload");
        assert!(cache.read("package-b").is_none());
        let path = temp.entry();
        let valid = std::fs::read(&path).unwrap();
        for bytes in [b"partial".to_vec(), {
            let mut b = valid.clone();
            *b.last_mut().unwrap() ^= 1;
            b
        }] {
            std::fs::write(&path, bytes).unwrap();
            assert!(cache.read("package-a").is_none());
        }
        // A valid tag made for another engine must not authenticate here,
        // even if it is copied to this engine's expected filename.
        use hmac::{Hmac, KeyInit, Mac};
        let key = std::fs::read(temp.0.join("key")).unwrap();
        let mut foreign = Hmac::<sha2_cache::Sha256>::new_from_slice(&key).unwrap();
        for part in [
            b"PQC-KB-CACHE-1\n".as_slice(),
            b"foreign-engine",
            b"package-a",
        ] {
            foreign.update(&(part.len() as u64).to_be_bytes());
            foreign.update(part);
        }
        foreign.update(b"validated payload");
        let mut bytes = b"PQC-KB-CACHE-1\n".to_vec();
        bytes.extend(foreign.finalize().into_bytes());
        bytes.extend(b"validated payload");
        std::fs::write(&path, bytes).unwrap();
        assert!(cache.read("package-a").is_none());
        std::fs::OpenOptions::new()
            .write(true)
            .open(&path)
            .unwrap()
            .set_len((32 * 1024 * 1024 + 128) as u64)
            .unwrap();
        assert!(cache.read("package-a").is_none());
        std::fs::write(&path, &valid).unwrap();
        std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o644)).unwrap();
        assert!(cache.read("package-a").is_none());
        std::fs::remove_file(&path).unwrap();
        symlink(temp.0.join("key"), &path).unwrap();
        assert!(cache.read("package-a").is_none());
        std::fs::remove_file(&path).unwrap();
        let key = temp.0.join("key");
        std::fs::hard_link(&key, temp.0.join("key-link")).unwrap();
        assert!(Cache::open(&temp.0).is_none());
    }
    #[test]
    fn cache_handles_new_process_keys_capacity_and_interrupted_writes() {
        let temp = Temp::new();
        let cache = Cache::open(&temp.0).unwrap();
        cache.write("same", b"before");
        drop(cache);
        let cache = Cache::open(&temp.0).unwrap();
        assert_eq!(cache.read("same").unwrap(), b"before");
        std::fs::write(temp.0.join("temp-interrupted"), b"partial").unwrap();
        assert_eq!(cache.read("same").unwrap(), b"before");
        for i in 0..40 {
            cache.write(&format!("package-{i}"), b"bounded");
        }
        assert_eq!(
            std::fs::read_dir(&temp.0)
                .unwrap()
                .filter(|p| p
                    .as_ref()
                    .unwrap()
                    .path()
                    .extension()
                    .is_some_and(|e| e == "bin"))
                .count(),
            32
        );
        cache.write("same", b"replaced");
        assert_eq!(cache.read("same").unwrap(), b"replaced");
    }
    #[test]
    fn unavailable_root_key_and_permissions_never_become_cache_authority() {
        let temp = Temp::new();
        std::fs::create_dir(&temp.0).unwrap();
        std::fs::set_permissions(&temp.0, std::fs::Permissions::from_mode(0o755)).unwrap();
        assert!(Cache::open(&temp.0).is_none());
        std::fs::set_permissions(&temp.0, std::fs::Permissions::from_mode(0o700)).unwrap();
        std::fs::write(temp.0.join("key"), b"unfinished").unwrap();
        std::fs::set_permissions(temp.0.join("key"), std::fs::Permissions::from_mode(0o600))
            .unwrap();
        assert!(Cache::open(&temp.0).is_none());
        let link = Temp::new();
        symlink(&temp.0, &link.0).unwrap();
        assert!(Cache::open(&link.0).is_none());
        std::fs::remove_file(&link.0).unwrap();
    }
    #[test]
    fn writer_contention_never_waits_or_publishes_partial_entries() {
        use std::os::fd::AsRawFd;
        let temp = Temp::new();
        let cache = Cache::open(&temp.0).unwrap();
        let lock = std::fs::OpenOptions::new()
            .create(true)
            .truncate(false)
            .read(true)
            .write(true)
            .open(temp.0.join("writer.lock"))
            .unwrap();
        std::fs::set_permissions(
            temp.0.join("writer.lock"),
            std::fs::Permissions::from_mode(0o600),
        )
        .unwrap();
        assert_eq!(
            unsafe { libc::flock(lock.as_raw_fd(), libc::LOCK_EX | libc::LOCK_NB) },
            0
        );
        cache.write("locked", b"data");
        assert!(cache.read("locked").is_none());
        drop(lock);
        cache.write("locked", b"data");
        assert_eq!(cache.read("locked").unwrap(), b"data");
    }
    #[test]
    fn cache_encoding_stops_at_the_payload_limit() {
        struct Large;
        impl serde::Serialize for Large {
            fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
                let chunk = "x".repeat(65536);
                serializer.collect_seq((0..1024).map(|_| &chunk))
            }
        }
        assert!(super::encode(&Large).is_none());
    }
    #[cfg(target_os = "macos")]
    #[test]
    fn extended_acl_cannot_borrow_private_mode_bits() {
        let temp = Temp::new();
        let cache = Cache::open(&temp.0).unwrap();
        cache.write("a", b"payload");
        let key = temp.0.join("key");
        assert!(std::process::Command::new("/bin/chmod")
            .args(["+a", "everyone allow read"])
            .arg(&key)
            .status()
            .unwrap()
            .success());
        assert!(Cache::open(&temp.0).is_none());
    }
}
