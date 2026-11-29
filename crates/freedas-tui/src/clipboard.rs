//! Clipboard integration: local tool copy with OSC 52 fallback, and lazy
//! image paste from the OS clipboard.

use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

/// Maximum raw byte length encoded into an OSC 52 terminal clipboard sequence.
pub(crate) const OSC52_MAX_BYTES: usize = 100_000;
/// Maximum combined size retained in the clipboard image temp directory (50 MiB).
pub(crate) const MAX_CLIPBOARD_TEMP_BYTES: u64 = 50 * 1024 * 1024;
/// Maximum number of files retained in the clipboard image temp directory.
pub(crate) const MAX_CLIPBOARD_TEMP_FILES: usize = 64;

static TEMP_FILE_SEQ: AtomicU64 = AtomicU64::new(0);

/// Copy `text` to the system clipboard, falling back to an OSC 52 escape
/// sequence on stdout when running over SSH or when no local clipboard command
/// is available.
pub(crate) fn copy_to_clipboard(text: &str) -> std::io::Result<()> {
    if is_ssh_session()
        && let Some(seq) = encode_osc52(text)
    {
        return write_osc52_stdout(&seq);
    }

    if try_local_clipboard_commands(text) {
        return Ok(());
    }

    if let Some(seq) = encode_osc52(text) {
        return write_osc52_stdout(&seq);
    }

    Err(std::io::Error::new(
        std::io::ErrorKind::InvalidInput,
        format!(
            "no clipboard command succeeded and payload ({} bytes) exceeds {} byte OSC 52 limit",
            text.len(),
            OSC52_MAX_BYTES
        ),
    ))
}

fn try_local_clipboard_commands(text: &str) -> bool {
    let candidates: &[(&str, &[&str])] = &[
        ("pbcopy", &[]),
        ("wl-copy", &[]),
        ("xclip", &["-selection", "clipboard"]),
        ("xsel", &["--clipboard", "--input"]),
        ("clip.exe", &[]),
    ];
    for (cmd, args) in candidates {
        let Ok(mut child) = Command::new(cmd)
            .args(*args)
            .stdin(Stdio::piped())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
        else {
            continue;
        };
        let write_ok = child
            .stdin
            .take()
            .is_some_and(|mut stdin| stdin.write_all(text.as_bytes()).is_ok());
        if write_ok && child.wait().map(|s| s.success()).unwrap_or(false) {
            return true;
        }
    }
    false
}

fn is_ssh_session() -> bool {
    ["SSH_CONNECTION", "SSH_TTY", "SSH_CLIENT"]
        .iter()
        .any(|var| std::env::var_os(var).is_some_and(|v| !v.is_empty()))
}

fn write_osc52_stdout(seq: &[u8]) -> std::io::Result<()> {
    let mut stdout = std::io::stdout().lock();
    stdout.write_all(seq)?;
    stdout.flush()
}

/// Encode `text` as an OSC 52 clipboard escape sequence, wrapping in tmux DCS
/// passthrough when `$TMUX` is set. Returns `None` if `text` exceeds
/// [`OSC52_MAX_BYTES`].
pub(crate) fn encode_osc52(text: &str) -> Option<Vec<u8>> {
    let in_tmux = std::env::var_os("TMUX").is_some_and(|v| !v.is_empty());
    encode_osc52_with_tmux(text, in_tmux)
}

/// Pure variant of [`encode_osc52`] with explicit tmux passthrough flag.
pub(crate) fn encode_osc52_with_tmux(text: &str, in_tmux: bool) -> Option<Vec<u8>> {
    if text.len() > OSC52_MAX_BYTES {
        return None;
    }
    let encoded = base64_encode(text.as_bytes());
    let mut out = Vec::with_capacity(encoded.len() + 24);
    if in_tmux {
        out.extend_from_slice(b"\x1bPtmux;\x1b\x1b]52;c;");
        out.extend_from_slice(encoded.as_bytes());
        out.extend_from_slice(b"\x07\x1b\\");
    } else {
        out.extend_from_slice(b"\x1b]52;c;");
        out.extend_from_slice(encoded.as_bytes());
        out.extend_from_slice(b"\x07");
    }
    Some(out)
}

fn base64_encode(input: &[u8]) -> String {
    const TABLE: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::with_capacity(input.len().div_ceil(3) * 4);
    for chunk in input.chunks(3) {
        let b0 = chunk[0] as u32;
        let b1 = if chunk.len() > 1 { chunk[1] as u32 } else { 0 };
        let b2 = if chunk.len() > 2 { chunk[2] as u32 } else { 0 };
        let triple = (b0 << 16) | (b1 << 8) | b2;
        out.push(TABLE[((triple >> 18) & 0x3F) as usize] as char);
        out.push(TABLE[((triple >> 12) & 0x3F) as usize] as char);
        out.push(if chunk.len() > 1 {
            TABLE[((triple >> 6) & 0x3F) as usize] as char
        } else {
            '='
        });
        out.push(if chunk.len() > 2 {
            TABLE[(triple & 0x3F) as usize] as char
        } else {
            '='
        });
    }
    out
}

/// Inspect leading magic bytes and return the canonical extension (`"png"`,
/// `"jpg"`, `"gif"`, or `"webp"`) if `bytes` matches a supported image header.
pub(crate) fn validate_image_magic(bytes: &[u8]) -> Option<&'static str> {
    if bytes.len() >= 8 && bytes.starts_with(b"\x89PNG\r\n\x1a\n") {
        return Some("png");
    }
    if bytes.len() >= 3 && bytes[0] == 0xFF && bytes[1] == 0xD8 && bytes[2] == 0xFF {
        return Some("jpg");
    }
    if bytes.len() >= 6 && (bytes.starts_with(b"GIF87a") || bytes.starts_with(b"GIF89a")) {
        return Some("gif");
    }
    if bytes.len() >= 12 && bytes.starts_with(b"RIFF") && &bytes[8..12] == b"WEBP" {
        return Some("webp");
    }
    None
}

/// Lazily extract an image from the system clipboard into `temp_dir`.
///
/// Returns `Ok(Some(path))` when an image was found, validated, and saved;
/// `Ok(None)` when the clipboard currently holds no image; or `Err(msg)` on
/// tool/validation failure. Never invoked at startup.
pub(crate) fn paste_image_from_clipboard(temp_dir: &Path) -> Result<Option<PathBuf>, String> {
    #[cfg(target_os = "macos")]
    {
        paste_image_macos(temp_dir)
    }
    #[cfg(all(unix, not(target_os = "macos")))]
    {
        paste_image_linux(temp_dir)
    }
    #[cfg(not(unix))]
    {
        let _ = temp_dir;
        Ok(None)
    }
}

#[cfg(target_os = "macos")]
fn paste_image_macos(temp_dir: &Path) -> Result<Option<PathBuf>, String> {
    ensure_temp_dir(temp_dir)?;
    let canon_dir = temp_dir
        .canonicalize()
        .map_err(|e| format!("cannot resolve temp dir: {e}"))?;
    let tmp_path = unique_temp_path(&canon_dir, "png");

    let script = r#"on run argv
  set outPath to POSIX file (item 1 of argv)
  try
    set imgData to the clipboard as «class PNGf»
  on error
    try
      set imgData to the clipboard as «class JPEG»
    on error
      try
        set imgData to the clipboard as «class GIFf»
      on error
        return "NONE"
      end try
    end try
  end try
  set f to open for access outPath with write permission
  try
    set eof f to 0
    write imgData to f
    close access f
    return "OK"
  on error errMsg
    try
      close access f
    end try
    error errMsg
  end try
end run"#;

    let output = Command::new("osascript")
        .arg("-e")
        .arg(script)
        .arg("--")
        .arg(&tmp_path)
        .stdin(Stdio::null())
        .output()
        .map_err(|e| {
            let _ = std::fs::remove_file(&tmp_path);
            format!("failed to invoke osascript: {e}")
        })?;

    if !output.status.success() {
        let _ = std::fs::remove_file(&tmp_path);
        let stderr = String::from_utf8_lossy(&output.stderr).trim().to_string();
        return Err(if stderr.is_empty() {
            "osascript clipboard read failed".to_string()
        } else {
            format!("osascript clipboard read failed: {stderr}")
        });
    }

    let reply = String::from_utf8_lossy(&output.stdout).trim().to_string();
    if reply == "NONE" {
        let _ = std::fs::remove_file(&tmp_path);
        return Ok(None);
    }

    let meta = match std::fs::metadata(&tmp_path) {
        Ok(m) => m,
        Err(_) => return Ok(None),
    };
    if meta.len() == 0 {
        let _ = std::fs::remove_file(&tmp_path);
        return Ok(None);
    }
    if meta.len() > freedas_provider::MAX_IMAGE_BYTES {
        let _ = std::fs::remove_file(&tmp_path);
        return Err(format!(
            "clipboard image exceeds {} MiB limit",
            freedas_provider::MAX_IMAGE_BYTES / (1024 * 1024)
        ));
    }

    let bytes = std::fs::read(&tmp_path).map_err(|e| {
        let _ = std::fs::remove_file(&tmp_path);
        format!("failed to read clipboard image file: {e}")
    })?;
    let Some(ext) = validate_image_magic(&bytes) else {
        let _ = std::fs::remove_file(&tmp_path);
        return Err("clipboard image has unrecognized header bytes".to_string());
    };

    let final_path = if ext == "png" {
        tmp_path
    } else {
        let renamed = tmp_path.with_extension(ext);
        std::fs::rename(&tmp_path, &renamed).map_err(|e| {
            let _ = std::fs::remove_file(&tmp_path);
            format!("failed to rename clipboard image: {e}")
        })?;
        renamed
    };

    set_private_file(&final_path);
    bound_temp_dir(
        &canon_dir,
        Some(&final_path),
        MAX_CLIPBOARD_TEMP_BYTES,
        MAX_CLIPBOARD_TEMP_FILES,
    );
    Ok(Some(final_path))
}

#[cfg(all(unix, not(target_os = "macos")))]
fn paste_image_linux(temp_dir: &Path) -> Result<Option<PathBuf>, String> {
    let has_wayland = std::env::var_os("WAYLAND_DISPLAY").is_some_and(|v| !v.is_empty());
    let has_x11 = std::env::var_os("DISPLAY").is_some_and(|v| !v.is_empty());

    if !has_wayland && !has_x11 {
        return Err(
            "no clipboard display available (WAYLAND_DISPLAY and DISPLAY are unset)".to_string(),
        );
    }

    if has_wayland {
        match run_image_capture("wl-paste", &["--type", "image/png"]) {
            Ok(Some(bytes)) => return save_validated_image(temp_dir, &bytes),
            Ok(None) => return Ok(None),
            Err(CaptureErr::NotFound) if has_x11 => {}
            Err(CaptureErr::NotFound) => {
                return Err("wl-paste not found (install wl-clipboard)".to_string());
            }
            Err(CaptureErr::Failed(msg)) => return Err(msg),
        }
    }

    if has_x11 {
        match run_image_capture(
            "xclip",
            &["-selection", "clipboard", "-t", "image/png", "-o"],
        ) {
            Ok(Some(bytes)) => return save_validated_image(temp_dir, &bytes),
            Ok(None) => return Ok(None),
            Err(CaptureErr::NotFound) => {
                return Err("xclip not found (install xclip)".to_string());
            }
            Err(CaptureErr::Failed(msg)) => return Err(msg),
        }
    }

    Ok(None)
}

#[cfg(all(unix, not(target_os = "macos")))]
enum CaptureErr {
    NotFound,
    Failed(String),
}

#[cfg(all(unix, not(target_os = "macos")))]
fn run_image_capture(cmd: &str, args: &[&str]) -> Result<Option<Vec<u8>>, CaptureErr> {
    let output = Command::new(cmd)
        .args(args)
        .stdin(Stdio::null())
        .output()
        .map_err(|e| {
            if e.kind() == std::io::ErrorKind::NotFound {
                CaptureErr::NotFound
            } else {
                CaptureErr::Failed(format!("failed to invoke {cmd}: {e}"))
            }
        })?;

    if output.status.success() {
        if output.stdout.is_empty() {
            return Ok(None);
        }
        return Ok(Some(output.stdout));
    }

    let stderr = String::from_utf8_lossy(&output.stderr).to_ascii_lowercase();
    if is_no_image_clipboard_msg(&stderr) || (stderr.trim().is_empty() && output.stdout.is_empty())
    {
        return Ok(None);
    }

    Err(CaptureErr::Failed(format!(
        "{cmd} failed: {}",
        String::from_utf8_lossy(&output.stderr).trim()
    )))
}

#[cfg(all(unix, not(target_os = "macos")))]
fn is_no_image_clipboard_msg(stderr_lower: &str) -> bool {
    [
        "no selection",
        "nothing is copied",
        "clipboard is empty",
        "not available",
        "mime type",
        "cannot convert",
        "no data",
    ]
    .iter()
    .any(|needle| stderr_lower.contains(needle))
}

#[cfg(any(all(unix, not(target_os = "macos")), test))]
fn save_validated_image(temp_dir: &Path, bytes: &[u8]) -> Result<Option<PathBuf>, String> {
    if bytes.is_empty() {
        return Ok(None);
    }
    if bytes.len() as u64 > freedas_provider::MAX_IMAGE_BYTES {
        return Err(format!(
            "clipboard image exceeds {} MiB limit",
            freedas_provider::MAX_IMAGE_BYTES / (1024 * 1024)
        ));
    }
    let ext = validate_image_magic(bytes)
        .ok_or_else(|| "clipboard image has unrecognized header bytes".to_string())?;

    ensure_temp_dir(temp_dir)?;
    let path = unique_temp_path(temp_dir, ext);
    std::fs::write(&path, bytes).map_err(|e| {
        let _ = std::fs::remove_file(&path);
        format!("failed to save clipboard image: {e}")
    })?;
    set_private_file(&path);
    bound_temp_dir(
        temp_dir,
        Some(&path),
        MAX_CLIPBOARD_TEMP_BYTES,
        MAX_CLIPBOARD_TEMP_FILES,
    );
    Ok(Some(path))
}

fn ensure_temp_dir(dir: &Path) -> Result<(), String> {
    let mut builder = std::fs::DirBuilder::new();
    builder.recursive(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::DirBuilderExt;
        builder.mode(0o700);
    }
    builder
        .create(dir)
        .map_err(|e| format!("cannot create clipboard temp dir: {e}"))
}

fn unique_temp_path(dir: &Path, ext: &str) -> PathBuf {
    let ms = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis())
        .unwrap_or(0);
    let pid = std::process::id();
    let seq = TEMP_FILE_SEQ.fetch_add(1, Ordering::Relaxed);
    dir.join(format!("clipboard-{ms}-{pid}-{seq}.{ext}"))
}

#[cfg(unix)]
fn set_private_file(path: &Path) {
    use std::os::unix::fs::PermissionsExt;
    let _ = std::fs::set_permissions(path, std::fs::Permissions::from_mode(0o600));
}

#[cfg(not(unix))]
fn set_private_file(_path: &Path) {}

/// Evict the oldest regular files in `temp_dir` (except `keep`) whenever total
/// bytes exceed `max_bytes` or file count exceeds `max_files`.
pub(crate) fn bound_temp_dir(
    temp_dir: &Path,
    keep: Option<&Path>,
    max_bytes: u64,
    max_files: usize,
) {
    let Ok(entries) = std::fs::read_dir(temp_dir) else {
        return;
    };

    let mut total_bytes = 0u64;
    let mut total_files = 0usize;
    let mut evictable: Vec<(std::time::SystemTime, PathBuf, u64)> = Vec::new();

    for entry in entries.flatten() {
        let path = entry.path();
        let Ok(meta) = std::fs::symlink_metadata(&path) else {
            continue;
        };
        if !meta.file_type().is_file() {
            continue;
        }
        let len = meta.len();
        total_bytes = total_bytes.saturating_add(len);
        total_files += 1;
        if keep.is_some_and(|k| k == path) {
            continue;
        }
        let modified = meta.modified().unwrap_or(UNIX_EPOCH);
        evictable.push((modified, path, len));
    }

    if total_bytes <= max_bytes && total_files <= max_files {
        return;
    }

    evictable.sort_by(|a, b| a.0.cmp(&b.0).then_with(|| a.1.cmp(&b.1)));
    for (_, path, len) in evictable {
        if total_bytes <= max_bytes && total_files <= max_files {
            break;
        }
        if std::fs::remove_file(&path).is_ok() {
            total_bytes = total_bytes.saturating_sub(len);
            total_files = total_files.saturating_sub(1);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    struct TestDir(PathBuf);

    impl TestDir {
        fn new(tag: &str) -> Self {
            let seq = TEMP_FILE_SEQ.fetch_add(1, Ordering::Relaxed);
            let path = std::env::temp_dir().join(format!(
                "freedas-tui-clip-{tag}-{}-{seq}",
                std::process::id()
            ));
            let _ = std::fs::remove_dir_all(&path);
            std::fs::create_dir_all(&path).unwrap();
            Self(path)
        }

        fn path(&self) -> &Path {
            &self.0
        }
    }

    impl Drop for TestDir {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }

    #[test]
    fn base64_matches_rfc4648_vectors() {
        assert_eq!(base64_encode(b""), "");
        assert_eq!(base64_encode(b"f"), "Zg==");
        assert_eq!(base64_encode(b"fo"), "Zm8=");
        assert_eq!(base64_encode(b"foo"), "Zm9v");
        assert_eq!(base64_encode(b"foob"), "Zm9vYg==");
        assert_eq!(base64_encode(b"fooba"), "Zm9vYmE=");
        assert_eq!(base64_encode(b"foobar"), "Zm9vYmFy");
    }

    #[test]
    fn osc52_encodes_plain_tmux_and_rejects_oversize() {
        assert_eq!(
            encode_osc52_with_tmux("hello", false),
            Some(b"\x1b]52;c;aGVsbG8=\x07".to_vec())
        );
        assert_eq!(
            encode_osc52_with_tmux("hello", true),
            Some(b"\x1bPtmux;\x1b\x1b]52;c;aGVsbG8=\x07\x1b\\".to_vec())
        );
        assert_eq!(
            encode_osc52_with_tmux("", false),
            Some(b"\x1b]52;c;\x07".to_vec())
        );

        let at_cap = "a".repeat(OSC52_MAX_BYTES);
        assert!(encode_osc52_with_tmux(&at_cap, false).is_some());

        let over_cap = "a".repeat(OSC52_MAX_BYTES + 1);
        assert_eq!(encode_osc52_with_tmux(&over_cap, false), None);
    }

    #[test]
    fn validates_supported_image_magic_headers() {
        assert_eq!(validate_image_magic(b"\x89PNG\r\n\x1a\n\x00"), Some("png"));
        assert_eq!(validate_image_magic(b"\xFF\xD8\xFF\xE0"), Some("jpg"));
        assert_eq!(validate_image_magic(b"GIF87a..."), Some("gif"));
        assert_eq!(validate_image_magic(b"GIF89a..."), Some("gif"));
        assert_eq!(
            validate_image_magic(b"RIFF\x12\x00\x00\x00WEBP"),
            Some("webp")
        );

        assert_eq!(validate_image_magic(b""), None);
        assert_eq!(validate_image_magic(b"\x89PNG"), None);
        assert_eq!(validate_image_magic(b"RIFF\x00\x00\x00\x00WAVE"), None);
        assert_eq!(validate_image_magic(b"plain text"), None);
    }

    #[test]
    fn save_validated_image_rejects_invalid_and_bounds_temp_dir() {
        let dir = TestDir::new("bounds");
        assert_eq!(save_validated_image(dir.path(), b"").unwrap(), None);
        assert!(save_validated_image(dir.path(), b"not-an-image").is_err());
        assert_eq!(std::fs::read_dir(dir.path()).unwrap().count(), 0);

        let p1 = save_validated_image(dir.path(), b"\x89PNG\r\n\x1a\nAAAA")
            .unwrap()
            .unwrap();
        std::thread::sleep(std::time::Duration::from_millis(20));
        let p2 = save_validated_image(dir.path(), b"\x89PNG\r\n\x1a\nBBBB")
            .unwrap()
            .unwrap();
        std::thread::sleep(std::time::Duration::from_millis(20));
        let p3 = save_validated_image(dir.path(), b"\x89PNG\r\n\x1a\nCCCC")
            .unwrap()
            .unwrap();

        bound_temp_dir(dir.path(), Some(&p3), 24, 10);
        assert!(!p1.exists(), "oldest file should be evicted");
        assert!(p2.exists(), "newer file should remain under 24B cap");
        assert!(p3.exists(), "kept file must never be evicted");

        // Also test file-count bound.
        bound_temp_dir(dir.path(), Some(&p3), 1024, 1);
        assert!(!p2.exists(), "file count cap of 1 should evict p2");
        assert!(p3.exists(), "kept file must still remain");
    }

    #[test]
    fn osc52_respects_cap_via_public_entry() {
        assert!(encode_osc52("ok").is_some());
        assert_eq!(encode_osc52(&"x".repeat(OSC52_MAX_BYTES + 1)), None);
    }
}
