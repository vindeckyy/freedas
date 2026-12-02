//! Skill registry client: push/pull skill directories as tarballs.

use std::io::Read;
use std::net::IpAddr;
use std::path::{Component, Path, PathBuf};
use std::sync::OnceLock;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

/// Percent-encode a skill name for a URL path segment (unreserved set only).
pub fn encode_skill_name(name: &str) -> String {
    let mut out = String::with_capacity(name.len());
    for b in name.as_bytes() {
        let b = *b;
        if matches!(b, b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~') {
            out.push(b as char);
        } else {
            out.push_str(&format!("%{b:02X}"));
        }
    }
    out
}

fn reject_crlf(value: &str, what: &str) -> Result<(), String> {
    if value.contains('\r') || value.contains('\n') {
        return Err(format!("{what} must not contain CR or LF"));
    }
    Ok(())
}
pub fn registry_base() -> String {
    if let Ok(url) = std::env::var("FREEDAS_REGISTRY")
        && !url.is_empty()
    {
        return url;
    }
    // Same control-plane resolution as `freedas_provider::credentials`, with
    // `/registry` appended; this crate does not depend on the provider crate.
    let base = ["FREEDAS_CONTROL_URL", "FREEDAS_API_URL"]
        .iter()
        .find_map(|var| std::env::var(var).ok().filter(|u| !u.is_empty()))
        .unwrap_or_else(|| "http://127.0.0.1:8080".to_string());
    format!("{}/registry", base.trim_end_matches('/'))
}

/// HTTPS everywhere except loopback HTTP for local dev registries. A cleartext
/// remote registry could serve both the tarball and its `x-skill-sha256`
/// header, making the integrity check self-referential.
fn registry_endpoint_ok(url: &str) -> bool {
    let Ok(u) = reqwest::Url::parse(url) else {
        return false;
    };
    if !u.username().is_empty() || u.password().is_some() {
        return false;
    }
    if u.scheme() == "https" {
        return true;
    }
    if u.scheme() != "http" {
        return false;
    }
    let Some(host) = u.host_str() else {
        return false;
    };
    if host.eq_ignore_ascii_case("localhost") {
        return true;
    }
    let bare = host
        .strip_prefix('[')
        .and_then(|s| s.strip_suffix(']'))
        .unwrap_or(host);
    bare.parse::<IpAddr>().is_ok_and(|ip| ip.is_loopback())
}

static REGISTRY_CLIENT: OnceLock<Result<reqwest::Client, String>> = OnceLock::new();

fn registry_client() -> Result<&'static reqwest::Client, String> {
    REGISTRY_CLIENT
        .get_or_init(|| {
            let policy = reqwest::redirect::Policy::custom(|attempt| {
                if attempt.previous().len() >= 5 {
                    return attempt.stop();
                }
                let url = attempt.url();
                if !matches!(url.scheme(), "http" | "https") {
                    return attempt.stop();
                }
                let first = attempt.previous().first();
                if first.is_some_and(|u| u.scheme() == "https") && url.scheme() != "https" {
                    return attempt.stop();
                }
                if url.host_str() != first.and_then(|u| u.host_str()) {
                    return attempt.stop();
                }
                attempt.follow()
            });
            reqwest::Client::builder()
                .connect_timeout(Duration::from_secs(10))
                .timeout(Duration::from_secs(30))
                .redirect(policy)
                .build()
                .map_err(|e| e.to_string())
        })
        .as_ref()
        .map_err(Clone::clone)
}

async fn read_limited_response(
    mut response: reqwest::Response,
    max_bytes: u64,
    what: &str,
) -> Result<Vec<u8>, String> {
    if response.content_length().is_some_and(|len| len > max_bytes) {
        return Err(format!("{what} exceeds {max_bytes} bytes"));
    }
    let mut out = Vec::new();
    while let Some(chunk) = response.chunk().await.map_err(|e| format!("{what}: {e}"))? {
        if out.len().saturating_add(chunk.len()) as u64 > max_bytes {
            return Err(format!("{what} exceeds {max_bytes} bytes"));
        }
        out.extend_from_slice(&chunk);
    }
    Ok(out)
}

fn check_registry_endpoint() -> Result<String, String> {
    let base = registry_base();
    if !registry_endpoint_ok(&base) {
        return Err(format!(
            "registry endpoint {base} is not https (http allowed for loopback only)"
        ));
    }
    Ok(base)
}

/// Hard caps for pulled packages: guards memory on the response body and
/// disk on unpack.
const MAX_PULL_BYTES: u64 = 64 * 1024 * 1024;
const MAX_LIST_BYTES: u64 = 4 * 1024 * 1024;
const MAX_PULL_ENTRIES: usize = 4096;
const MAX_PULL_UNPACKED: u64 = 256 * 1024 * 1024;
const MAX_SKILL_MD_BYTES: usize = 1024 * 1024;

/// Package a skill directory into a gzipped tarball in memory.
pub async fn package_skill(dir: &Path) -> Result<Vec<u8>, String> {
    tokio::task::spawn_blocking({
        let dir = dir.to_path_buf();
        move || package_blocking(&dir)
    })
    .await
    .map_err(|e| e.to_string())?
}

fn package_blocking(dir: &Path) -> Result<Vec<u8>, String> {
    if std::fs::symlink_metadata(dir)
        .map_err(|e| e.to_string())?
        .file_type()
        .is_symlink()
    {
        return Err("refusing to package symlinked skill directory".into());
    }
    let mut buf = Vec::new();
    {
        let mut tar = tar::Builder::new(&mut buf);
        for entry in walk_dir(dir) {
            let rel = entry.strip_prefix(dir).unwrap_or(&entry);
            let mut file = std::fs::File::open(&entry).map_err(|e| e.to_string())?;
            tar.append_file(rel, &mut file).map_err(|e| e.to_string())?;
        }
        tar.finish().map_err(|e| e.to_string())?;
    }
    let mut gz = flate2::write::GzEncoder::new(Vec::new(), flate2::Compression::default());
    use std::io::Write;
    gz.write_all(&buf).map_err(|e| e.to_string())?;
    gz.finish().map_err(|e| e.to_string())
}

fn walk_dir(dir: &Path) -> Vec<PathBuf> {
    let mut out = Vec::new();
    if let Ok(entries) = std::fs::read_dir(dir) {
        for e in entries.flatten() {
            let Ok(ft) = e.file_type() else {
                continue;
            };
            let p = e.path();
            if ft.is_dir() {
                out.extend(walk_dir(&p));
            } else if ft.is_file() {
                out.push(p);
            }
            // Symlinks ignored: never package a link out of the skill dir.
        }
    }
    out
}

fn sha256_hex(bytes: &[u8]) -> String {
    use sha2::Digest;
    hex::encode(sha2::Sha256::digest(bytes))
}

fn skill_description(dir: &Path) -> String {
    let Ok(text) = freedas_core::read_capped_utf8(&dir.join("SKILL.md"), MAX_SKILL_MD_BYTES, true)
    else {
        return String::new();
    };
    let (front, _) =
        freedas_agent::parse_frontmatter(&text).unwrap_or((serde_json::json!({}), String::new()));
    front["description"].as_str().unwrap_or("").to_string()
}

pub async fn push_skill(name: &str, dir: &Path, token: Option<&str>) -> Result<String, String> {
    reject_crlf(name, "skill name")?;
    let bytes = package_skill(dir).await?;
    let sha = sha256_hex(&bytes);
    let description = skill_description(dir);
    reject_crlf(&description, "skill description")?;
    let base = check_registry_endpoint()?;
    let client = registry_client()?;
    let url = format!("{}/skills/{}", base, encode_skill_name(name));
    let mut req = client
        .post(&url)
        .header("content-type", "application/octet-stream")
        .header("x-skill-sha256", sha)
        .header("x-skill-description", description)
        .body(bytes);
    if let Some(token) = token {
        req = req.bearer_auth(token);
    }
    let resp = req.send().await.map_err(|e| format!("push: {e}"))?;
    if resp.status().is_success() {
        Ok(format!("pushed skill {name}"))
    } else {
        Err(format!("push failed: {}", resp.status()))
    }
}

/// List the skills published to the workspace registry.
pub async fn list_skills(token: Option<&str>) -> Result<Vec<(String, String)>, String> {
    let base = check_registry_endpoint()?;
    let client = registry_client()?;
    let url = format!("{base}/skills");
    let mut req = client.get(&url);
    if let Some(token) = token {
        req = req.bearer_auth(token);
    }
    let resp = req.send().await.map_err(|e| format!("list: {e}"))?;
    if !resp.status().is_success() {
        return Err(format!("list failed: {}", resp.status()));
    }
    let body = read_limited_response(resp, MAX_LIST_BYTES, "list response").await?;
    let rows: Vec<serde_json::Value> = serde_json::from_slice(&body).map_err(|e| e.to_string())?;
    Ok(rows
        .into_iter()
        .map(|r| {
            (
                r["name"].as_str().unwrap_or("").to_string(),
                r["description"].as_str().unwrap_or("").to_string(),
            )
        })
        .collect())
}

struct BoundedReader<R> {
    inner: R,
    remaining: u64,
    limit: u64,
    label: &'static str,
}

impl<R: Read> Read for BoundedReader<R> {
    fn read(&mut self, buf: &mut [u8]) -> std::io::Result<usize> {
        if buf.is_empty() {
            return Ok(0);
        }
        let max = buf
            .len()
            .min(usize::try_from(self.remaining.saturating_add(1)).unwrap_or(usize::MAX));
        let n = self.inner.read(&mut buf[..max])?;
        if n as u64 > self.remaining {
            return Err(std::io::Error::other(format!(
                "{}: unpacked size exceeds {} bytes",
                self.label, self.limit
            )));
        }
        self.remaining -= n as u64;
        Ok(n)
    }
}

static STAGING_SEQ: AtomicU64 = AtomicU64::new(0);

struct StagingGuard(PathBuf);

impl Drop for StagingGuard {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn create_staging_dir(dest: &Path) -> Result<StagingGuard, String> {
    let parent = dest
        .parent()
        .filter(|p| !p.as_os_str().is_empty())
        .unwrap_or(Path::new("."));
    std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    let seq = STAGING_SEQ.fetch_add(1, Ordering::Relaxed);
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    let staging = parent.join(format!(
        ".pull-skill-{}-{nanos:x}-{seq:x}",
        std::process::id()
    ));
    let _ = std::fs::remove_dir_all(&staging);
    std::fs::create_dir_all(&staging).map_err(|e| e.to_string())?;
    Ok(StagingGuard(staging))
}

fn merge_dir_contents(src: &Path, dst: &Path, label: &'static str) -> Result<(), String> {
    std::fs::create_dir_all(dst).map_err(|e| e.to_string())?;
    for entry in std::fs::read_dir(src).map_err(|e| e.to_string())? {
        let entry = entry.map_err(|e| e.to_string())?;
        let from = entry.path();
        let to = dst.join(entry.file_name());
        let ft = entry.file_type().map_err(|e| e.to_string())?;
        if ft.is_dir() {
            if let Ok(meta) = std::fs::symlink_metadata(&to)
                && meta.file_type().is_symlink()
            {
                return Err(format!(
                    "{label}: refusing symlink destination {}",
                    to.display()
                ));
            }
            merge_dir_contents(&from, &to, label)?;
        } else {
            if let Ok(meta) = std::fs::symlink_metadata(&to)
                && (meta.file_type().is_symlink() || meta.is_dir())
            {
                return Err(format!("{label}: conflicting destination {}", to.display()));
            }
            std::fs::rename(&from, &to).map_err(|e| e.to_string())?;
        }
    }
    Ok(())
}

/// Safely unpack a `.tar.gz` stream into `dest` via atomic staging, enforcing
/// a decompressed byte limit, entry count limit, path traversal rejection, and
/// symlink/hardlink/special-entry rejection.
pub fn unpack_tar_gz_safe<R: Read>(
    reader: R,
    dest: &Path,
    max_unpacked: u64,
    max_entries: usize,
) -> Result<(), String> {
    unpack_tar_gz_with_label(
        reader,
        dest,
        max_unpacked,
        max_entries,
        "archive unpack failed",
    )
}

fn unpack_tar_gz_with_label<R: Read>(
    reader: R,
    dest: &Path,
    max_unpacked: u64,
    max_entries: usize,
    label: &'static str,
) -> Result<(), String> {
    match std::fs::symlink_metadata(dest) {
        Ok(meta) if meta.file_type().is_symlink() => {
            return Err(format!("{label}: refusing symlinked destination"));
        }
        Ok(meta) if !meta.is_dir() => {
            return Err(format!("{label}: destination is not a directory"));
        }
        Ok(_) => {}
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
        Err(e) => return Err(e.to_string()),
    }
    let staging = create_staging_dir(dest)?;
    let decoder = flate2::read::GzDecoder::new(reader);
    let bounded = BoundedReader {
        inner: decoder,
        remaining: max_unpacked,
        limit: max_unpacked,
        label,
    };
    let mut archive = tar::Archive::new(bounded);
    let mut count = 0usize;
    for entry in archive.entries().map_err(|e| e.to_string())? {
        let mut entry = entry.map_err(|e| e.to_string())?;
        count += 1;
        if count > max_entries {
            return Err(format!("{label}: more than {max_entries} entries"));
        }
        let kind = entry.header().entry_type();
        // Only regular files and directories; reject symlinks, hard links,
        // fifos, devices, and other special entries.
        if !(kind.is_file() || kind.is_dir()) {
            return Err(format!("{label}: refusing non-regular entry"));
        }
        if entry.header().size().map_err(|e| e.to_string())? > max_unpacked {
            return Err(format!(
                "{label}: unpacked size exceeds {max_unpacked} bytes"
            ));
        }
        let rel = entry.path().map_err(|e| e.to_string())?.into_owned();
        if rel.is_absolute()
            || rel.to_string_lossy().contains('\\')
            || rel
                .components()
                .any(|c| !matches!(c, Component::Normal(_) | Component::CurDir))
        {
            return Err(format!("{label}: refusing escaping entry"));
        }
        if !rel.components().any(|c| matches!(c, Component::Normal(_))) {
            if kind.is_dir() && rel.components().any(|c| matches!(c, Component::CurDir)) {
                continue;
            }
            return Err(format!("{label}: refusing invalid entry path"));
        }
        entry.unpack_in(&staging.0).map_err(|e| e.to_string())?;
    }
    if !dest.exists() {
        std::fs::rename(&staging.0, dest).map_err(|e| e.to_string())?;
    } else {
        merge_dir_contents(&staging.0, dest, label)?;
    }
    Ok(())
}

fn install_tarball_safe(
    bytes: &[u8],
    dest: &Path,
    max_unpacked: u64,
    max_entries: usize,
) -> Result<(), String> {
    unpack_tar_gz_with_label(
        std::io::Cursor::new(bytes),
        dest,
        max_unpacked,
        max_entries,
        "pull failed",
    )
}

pub async fn pull_skill(
    name: &str,
    dest: &Path,
    token: Option<&str>,
    force: bool,
) -> Result<String, String> {
    reject_crlf(name, "skill name")?;
    if let Ok(meta) = std::fs::symlink_metadata(dest)
        && meta.file_type().is_symlink()
    {
        return Err("pull failed: refusing symlinked destination".into());
    }
    if dest.exists() && !force {
        let non_empty = std::fs::read_dir(dest)
            .map(|mut d| d.next().is_some())
            .unwrap_or(false);
        if non_empty {
            return Err(format!(
                "{} already exists; pass --force to overwrite",
                dest.display()
            ));
        }
    }
    let base = check_registry_endpoint()?;
    let client = registry_client()?;
    let url = format!("{}/skills/{}", base, encode_skill_name(name));
    let mut req = client.get(&url);
    if let Some(token) = token {
        req = req.bearer_auth(token);
    }
    let resp = req.send().await.map_err(|e| format!("pull: {e}"))?;
    if !resp.status().is_success() {
        return Err(format!("pull failed: {}", resp.status()));
    }
    // An out-of-band pin beats the response header: the header is a
    // corruption check only, since a compromised registry supplies both
    // sides. `FREEDAS_SKILL_SHA256_<NAME>` (uppercased, non-alnum -> `_`)
    // pins the expected digest from a trusted channel.
    let pin_var = format!(
        "FREEDAS_SKILL_SHA256_{}",
        name.chars()
            .map(|c| if c.is_ascii_alphanumeric() {
                c.to_ascii_uppercase()
            } else {
                '_'
            })
            .collect::<String>()
    );
    let expected = match std::env::var(&pin_var).ok().filter(|s| !s.is_empty()) {
        Some(pin) => pin,
        None => resp
            .headers()
            .get("x-skill-sha256")
            .and_then(|v| v.to_str().ok())
            .filter(|s| !s.is_empty())
            .ok_or_else(|| "pull failed: missing integrity header".to_string())?
            .to_string(),
    };
    let bytes = read_limited_response(resp, MAX_PULL_BYTES, "pull package").await?;
    if !expected.trim().eq_ignore_ascii_case(&sha256_hex(&bytes)) {
        return Err("pull failed: integrity check failed".into());
    }
    install_tarball_safe(&bytes, dest, MAX_PULL_UNPACKED, MAX_PULL_ENTRIES)?;
    crate::invalidate_discovery_cache();
    Ok(format!("pulled skill {name}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn build_tgz(entries: &[(&str, &[u8], tar::EntryType, Option<&str>)]) -> Vec<u8> {
        let mut gz = flate2::write::GzEncoder::new(Vec::new(), flate2::Compression::default());
        {
            let mut tar = tar::Builder::new(&mut gz);
            for (name, data, kind, link) in entries {
                let mut header = tar::Header::new_gnu();
                header.set_size(data.len() as u64);
                header.set_mode(0o644);
                header.set_entry_type(*kind);
                if let Some(target) = link {
                    header.set_link_name(target).unwrap();
                }
                header.as_old_mut().name[..name.len()].copy_from_slice(name.as_bytes());
                header.set_cksum();
                tar.append(&header, *data).unwrap();
            }
            tar.finish().unwrap();
        }
        gz.finish().unwrap()
    }

    #[test]
    fn registry_endpoint_ok_validates_loopback_and_userinfo_strictly() {
        assert!(registry_endpoint_ok("https://registry.example.com"));
        assert!(registry_endpoint_ok("http://127.0.0.1:8080/registry"));
        assert!(registry_endpoint_ok("http://localhost:8080/registry"));
        assert!(registry_endpoint_ok("http://[::1]:8080/registry"));
        assert!(!registry_endpoint_ok("http://127.evil.com/registry"));
        assert!(!registry_endpoint_ok(
            "http://registry.example.com/registry"
        ));
        assert!(!registry_endpoint_ok(
            "https://user:pass@registry.example.com"
        ));
        assert!(!registry_endpoint_ok("ftp://registry.example.com"));
    }

    #[test]
    fn install_tarball_safe_stages_atomically_and_enforces_decompress_cap() {
        let dir = tempfile::tempdir().unwrap();
        let dest = dir.path().join("my-skill");

        // Valid entry followed by a symlink entry: staging must abort before touching `dest`.
        let bad_tgz = build_tgz(&[
            ("SKILL.md", b"# Good start\n", tar::EntryType::Regular, None),
            ("escape", b"", tar::EntryType::Symlink, Some("/etc/passwd")),
        ]);
        let err =
            install_tarball_safe(&bad_tgz, &dest, MAX_PULL_UNPACKED, MAX_PULL_ENTRIES).unwrap_err();
        assert!(err.contains("non-regular"), "{err}");
        assert!(!dest.exists(), "partial files must not land in dest");

        // Actual decompressed byte cap catches inflated streams even when limit is small.
        let bomb_tgz = build_tgz(&[("SKILL.md", &[b'x'; 256], tar::EntryType::Regular, None)]);
        let err = install_tarball_safe(&bomb_tgz, &dest, 100, MAX_PULL_ENTRIES).unwrap_err();
        assert!(err.contains("unpacked size exceeds"), "{err}");
        assert!(!dest.exists());

        // Valid tarball extracts cleanly and leaves no staging dir behind.
        let good_tgz = build_tgz(&[("SKILL.md", b"ok\n", tar::EntryType::Regular, None)]);
        install_tarball_safe(&good_tgz, &dest, MAX_PULL_UNPACKED, MAX_PULL_ENTRIES).unwrap();
        assert_eq!(
            std::fs::read_to_string(dest.join("SKILL.md")).unwrap(),
            "ok\n"
        );
        let entries: Vec<_> = std::fs::read_dir(dir.path()).unwrap().collect();
        assert_eq!(entries.len(), 1, "staging dir must be cleaned up");
    }

    #[cfg(unix)]
    #[tokio::test]
    async fn pull_skill_and_list_skills_enforce_symlink_and_endpoint_safety() {
        let dir = tempfile::tempdir().unwrap();
        let outside = dir.path().join("outside");
        std::fs::create_dir_all(&outside).unwrap();
        let link = dir.path().join("dest-link");
        std::os::unix::fs::symlink(&outside, &link).unwrap();
        let err = pull_skill("foo", &link, None, true).await.unwrap_err();
        assert!(err.contains("symlinked"), "{err}");

        // Spoofed 127.evil.com remote HTTP registry must fail closed before sending Bearer token.
        let prev = std::env::var_os("FREEDAS_REGISTRY");
        unsafe { std::env::set_var("FREEDAS_REGISTRY", "http://127.evil.com/registry") };
        let res = list_skills(Some("secret-token")).await;
        unsafe {
            match prev {
                Some(v) => std::env::set_var("FREEDAS_REGISTRY", v),
                None => std::env::remove_var("FREEDAS_REGISTRY"),
            }
        }
        assert!(res.unwrap_err().contains("not https"));
    }

    #[test]
    fn unpack_tar_gz_safe_rejects_links_traversal_and_bombs() {
        let dir = tempfile::tempdir().unwrap();

        let symlink_tgz =
            build_tgz(&[("freedas", b"", tar::EntryType::Symlink, Some("/etc/passwd"))]);
        let err = unpack_tar_gz_safe(
            std::io::Cursor::new(&symlink_tgz),
            &dir.path().join("sym"),
            MAX_PULL_UNPACKED,
            MAX_PULL_ENTRIES,
        )
        .unwrap_err();
        assert!(err.contains("non-regular"), "{err}");

        let hardlink_tgz =
            build_tgz(&[("freedas", b"", tar::EntryType::Link, Some("/etc/passwd"))]);
        let err = unpack_tar_gz_safe(
            std::io::Cursor::new(&hardlink_tgz),
            &dir.path().join("hard"),
            MAX_PULL_UNPACKED,
            MAX_PULL_ENTRIES,
        )
        .unwrap_err();
        assert!(err.contains("non-regular"), "{err}");

        for bad_name in ["../escape", "sub/../../escape", "/abs/escape"] {
            let traversal_tgz = build_tgz(&[(bad_name, b"x", tar::EntryType::Regular, None)]);
            let err = unpack_tar_gz_safe(
                std::io::Cursor::new(&traversal_tgz),
                &dir.path().join("trav"),
                MAX_PULL_UNPACKED,
                MAX_PULL_ENTRIES,
            )
            .unwrap_err();
            assert!(err.contains("escaping"), "{bad_name}: {err}");
        }

        let too_many_tgz = build_tgz(&[
            ("a", b"1", tar::EntryType::Regular, None),
            ("b", b"2", tar::EntryType::Regular, None),
        ]);
        let err = unpack_tar_gz_safe(
            std::io::Cursor::new(&too_many_tgz),
            &dir.path().join("many"),
            MAX_PULL_UNPACKED,
            1,
        )
        .unwrap_err();
        assert!(err.contains("more than 1 entries"), "{err}");

        let bomb_tgz = build_tgz(&[("freedas", &[b'A'; 4096], tar::EntryType::Regular, None)]);
        let err = unpack_tar_gz_safe(
            std::io::Cursor::new(&bomb_tgz),
            &dir.path().join("bomb"),
            1024,
            MAX_PULL_ENTRIES,
        )
        .unwrap_err();
        assert!(err.contains("unpacked size exceeds"), "{err}");

        let existing_dest = dir.path().join("upgrade-tmp");
        std::fs::create_dir_all(&existing_dest).unwrap();
        let valid_tgz = build_tgz(&[
            ("./", b"", tar::EntryType::Directory, None),
            ("./freedas", b"\x7fELF-bin", tar::EntryType::Regular, None),
        ]);
        unpack_tar_gz_safe(
            std::io::Cursor::new(&valid_tgz),
            &existing_dest,
            MAX_PULL_UNPACKED,
            MAX_PULL_ENTRIES,
        )
        .unwrap();
        assert_eq!(
            std::fs::read(existing_dest.join("freedas")).unwrap(),
            b"\x7fELF-bin"
        );
    }
}
