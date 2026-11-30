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

/// Parse `(width, height)` pixels from PNG, GIF, WebP, or JPEG header bytes.
pub(crate) fn parse_image_dimensions(bytes: &[u8]) -> Option<(u32, u32)> {
    if bytes.len() >= 24 && bytes.starts_with(b"\x89PNG\r\n\x1a\n") && &bytes[12..16] == b"IHDR" {
        let w = u32::from_be_bytes([bytes[16], bytes[17], bytes[18], bytes[19]]);
        let h = u32::from_be_bytes([bytes[20], bytes[21], bytes[22], bytes[23]]);
        return (w > 0 && h > 0).then_some((w, h));
    }
    if bytes.len() >= 10 && (bytes.starts_with(b"GIF87a") || bytes.starts_with(b"GIF89a")) {
        let w = u16::from_le_bytes([bytes[6], bytes[7]]) as u32;
        let h = u16::from_le_bytes([bytes[8], bytes[9]]) as u32;
        return (w > 0 && h > 0).then_some((w, h));
    }
    if bytes.len() >= 30 && bytes.starts_with(b"RIFF") && &bytes[8..12] == b"WEBP" {
        if &bytes[12..16] == b"VP8 " && bytes[23..26] == [0x9d, 0x01, 0x2a] {
            let w = (u16::from_le_bytes([bytes[26], bytes[27]]) & 0x3FFF) as u32;
            let h = (u16::from_le_bytes([bytes[28], bytes[29]]) & 0x3FFF) as u32;
            return (w > 0 && h > 0).then_some((w, h));
        }
        if &bytes[12..16] == b"VP8L" && bytes[20] == 0x2f {
            let b = u32::from_le_bytes([bytes[21], bytes[22], bytes[23], bytes[24]]);
            let w = (b & 0x3FFF) + 1;
            let h = ((b >> 14) & 0x3FFF) + 1;
            return Some((w, h));
        }
        if &bytes[12..16] == b"VP8X" {
            let w = (bytes[24] as u32 | ((bytes[25] as u32) << 8) | ((bytes[26] as u32) << 16)) + 1;
            let h = (bytes[27] as u32 | ((bytes[28] as u32) << 8) | ((bytes[29] as u32) << 16)) + 1;
            return Some((w, h));
        }
    }
    if bytes.len() >= 4 && bytes[0] == 0xFF && bytes[1] == 0xD8 {
        let mut i = 2usize;
        while i < bytes.len() {
            if bytes[i] != 0xFF {
                i += 1;
                continue;
            }
            while i < bytes.len() && bytes[i] == 0xFF {
                i += 1;
            }
            if i >= bytes.len() {
                break;
            }
            let marker = bytes[i];
            i += 1;
            if marker == 0xD8 || marker == 0xD9 || marker == 0x01 || (0xD0..=0xD7).contains(&marker)
            {
                continue;
            }
            if marker == 0xDA || i + 2 > bytes.len() {
                break;
            }
            let seg_len = u16::from_be_bytes([bytes[i], bytes[i + 1]]) as usize;
            if seg_len < 2 || i + seg_len > bytes.len() {
                break;
            }
            if matches!(marker, 0xC0..=0xC3 | 0xC5..=0xC7 | 0xC9..=0xCB | 0xCD..=0xCF)
                && seg_len >= 7
            {
                let h = u16::from_be_bytes([bytes[i + 3], bytes[i + 4]]) as u32;
                let w = u16::from_be_bytes([bytes[i + 5], bytes[i + 6]]) as u32;
                return (w > 0 && h > 0).then_some((w, h));
            }
            i += seg_len;
        }
    }
    None
}

/// Read up to 64 KiB from a regular image file to extract pixel dimensions.
pub(crate) fn read_image_dimensions(path: &Path) -> Option<(u32, u32)> {
    use std::io::Read;
    let meta = std::fs::metadata(path).ok()?;
    if !meta.is_file() {
        return None;
    }
    let mut file = std::fs::File::open(path).ok()?;
    let mut buf = [0u8; 64 * 1024];
    let mut read_total = 0usize;
    while read_total < buf.len() {
        match file.read(&mut buf[read_total..]) {
            Ok(0) => break,
            Ok(n) => read_total += n,
            Err(e) if e.kind() == std::io::ErrorKind::Interrupted => continue,
            Err(_) => break,
        }
    }
    parse_image_dimensions(&buf[..read_total])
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
    paste_image_linux_with(temp_dir, has_wayland, has_x11, run_image_capture)
}

#[cfg(any(all(unix, not(target_os = "macos")), test))]
const LINUX_IMAGE_MIMES: &[&str] = &["image/png", "image/jpeg", "image/webp", "image/gif"];

#[cfg(any(all(unix, not(target_os = "macos")), test))]
fn paste_image_linux_with<F>(
    temp_dir: &Path,
    has_wayland: bool,
    has_x11: bool,
    mut capture: F,
) -> Result<Option<PathBuf>, String>
where
    F: FnMut(&str, &[&str]) -> Result<Option<Vec<u8>>, CaptureErr>,
{
    if !has_wayland && !has_x11 {
        return Err(
            "no clipboard display available (WAYLAND_DISPLAY and DISPLAY are unset)".to_string(),
        );
    }

    if has_wayland {
        let mut wl_not_found = false;
        for mime in LINUX_IMAGE_MIMES {
            match capture("wl-paste", &["--type", mime]) {
                Ok(Some(bytes)) => return save_validated_image(temp_dir, &bytes),
                Ok(None) => {}
                Err(CaptureErr::NotFound) => {
                    wl_not_found = true;
                    break;
                }
                Err(CaptureErr::Failed(msg)) => return Err(msg),
            }
        }
        if wl_not_found && !has_x11 {
            return Err("wl-paste not found (install wl-clipboard)".to_string());
        }
        if !wl_not_found && !has_x11 {
            return Ok(None);
        }
    }

    if has_x11 {
        let mut xclip_not_found = false;
        for mime in LINUX_IMAGE_MIMES {
            match capture("xclip", &["-selection", "clipboard", "-t", mime, "-o"]) {
                Ok(Some(bytes)) => return save_validated_image(temp_dir, &bytes),
                Ok(None) => {}
                Err(CaptureErr::NotFound) => {
                    xclip_not_found = true;
                    break;
                }
                Err(CaptureErr::Failed(msg)) => return Err(msg),
            }
        }
        if xclip_not_found {
            match capture("xsel", &["--clipboard", "--output"]) {
                Ok(Some(bytes)) => {
                    if validate_image_magic(&bytes).is_some() {
                        return save_validated_image(temp_dir, &bytes);
                    }
                    // xsel cannot filter by image MIME type; plain text means no image.
                    return Ok(None);
                }
                Ok(None) => return Ok(None),
                Err(CaptureErr::NotFound) => {
                    return Err("neither xclip nor xsel found (install xclip or xsel)".to_string());
                }
                Err(CaptureErr::Failed(msg)) => return Err(msg),
            }
        }
    }

    Ok(None)
}

#[cfg(any(all(unix, not(target_os = "macos")), test))]
#[derive(Debug)]
enum CaptureErr {
    NotFound,
    #[cfg_attr(not(all(unix, not(target_os = "macos"))), allow(dead_code))]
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

#[cfg(any(all(unix, not(target_os = "macos")), test))]
#[cfg_attr(not(all(unix, not(target_os = "macos"))), allow(dead_code))]
fn is_no_image_clipboard_msg(stderr_lower: &str) -> bool {
    [
        "no selection",
        "nothing is copied",
        "clipboard is empty",
        "not available",
        "mime type",
        "cannot convert",
        "no data",
        "no owner",
        "does not exist",
        "zero-length",
        "target ",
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

    #[test]
    fn parses_png_gif_webp_and_jpeg_dimensions() {
        // 1x2 PNG IHDR
        let mut png = b"\x89PNG\r\n\x1a\n\x00\x00\x00\x0dIHDR".to_vec();
        png.extend_from_slice(&640u32.to_be_bytes());
        png.extend_from_slice(&480u32.to_be_bytes());
        assert_eq!(parse_image_dimensions(&png), Some((640, 480)));

        // GIF89a 320x240
        let mut gif = b"GIF89a".to_vec();
        gif.extend_from_slice(&320u16.to_le_bytes());
        gif.extend_from_slice(&240u16.to_le_bytes());
        assert_eq!(parse_image_dimensions(&gif), Some((320, 240)));

        // WebP VP8X 800x600 (stored as dim - 1 in 24-bit LE)
        let mut webp = b"RIFF\x20\x00\x00\x00WEBPVP8X\x0a\x00\x00\x00\x00\x00\x00\x00".to_vec();
        webp.extend_from_slice(&[799u16.to_le_bytes()[0], 799u16.to_le_bytes()[1], 0]);
        webp.extend_from_slice(&[599u16.to_le_bytes()[0], 599u16.to_le_bytes()[1], 0]);
        assert_eq!(parse_image_dimensions(&webp), Some((800, 600)));

        // JPEG SOF0 1024x768 after an APP0 segment
        let jpeg: &[u8] = &[
            0xFF, 0xD8, 0xFF, 0xE0, 0x00, 0x04, 0x00, 0x00, 0xFF, 0xC0, 0x00, 0x0B, 0x08, 0x03,
            0x00, 0x04, 0x00, 0x03, 0x01, 0x11, 0x00,
        ];
        assert_eq!(parse_image_dimensions(jpeg), Some((1024, 768)));

        assert_eq!(parse_image_dimensions(b"not an image"), None);
    }

    #[test]
    fn paste_image_linux_falls_back_across_mimes_and_xclip_to_xsel() {
        let dir = TestDir::new("linux-fallback");
        let jpeg_bytes = vec![0xFF, 0xD8, 0xFF, 0xE0, 0x00, 0x10];
        let webp_bytes = b"RIFF\x12\x00\x00\x00WEBPVP8 ".to_vec();

        // Wayland falls back from image/png -> image/jpeg.
        let mut seen = Vec::new();
        let saved_jpg = paste_image_linux_with(dir.path(), true, false, |cmd, args| {
            seen.push((cmd.to_string(), args.join(" ")));
            if args == ["--type", "image/jpeg"] {
                Ok(Some(jpeg_bytes.clone()))
            } else {
                Ok(None)
            }
        })
        .unwrap()
        .unwrap();
        assert_eq!(saved_jpg.extension().and_then(|e| e.to_str()), Some("jpg"));
        assert_eq!(
            seen,
            vec![
                ("wl-paste".to_string(), "--type image/png".to_string()),
                ("wl-paste".to_string(), "--type image/jpeg".to_string()),
            ]
        );

        // X11 xclip checks PNG -> JPEG -> WebP.
        let saved_webp = paste_image_linux_with(dir.path(), false, true, |cmd, args| {
            if cmd == "xclip" && args.contains(&"image/webp") {
                Ok(Some(webp_bytes.clone()))
            } else {
                Ok(None)
            }
        })
        .unwrap()
        .unwrap();
        assert_eq!(
            saved_webp.extension().and_then(|e| e.to_str()),
            Some("webp")
        );

        // When xclip is missing, falls back to xsel: image succeeds, plain text returns Ok(None).
        let saved_xsel = paste_image_linux_with(dir.path(), false, true, |cmd, _args| match cmd {
            "xclip" => Err(CaptureErr::NotFound),
            "xsel" => Ok(Some(jpeg_bytes.clone())),
            _ => Ok(None),
        })
        .unwrap()
        .unwrap();
        assert_eq!(saved_xsel.extension().and_then(|e| e.to_str()), Some("jpg"));

        let text_only = paste_image_linux_with(dir.path(), false, true, |cmd, _args| match cmd {
            "xclip" => Err(CaptureErr::NotFound),
            "xsel" => Ok(Some(b"plain clipboard text".to_vec())),
            _ => Ok(None),
        })
        .unwrap();
        assert_eq!(text_only, None);

        // Both xclip and xsel missing reports clear error.
        let err = paste_image_linux_with(dir.path(), false, true, |_cmd, _args| {
            Err(CaptureErr::NotFound)
        })
        .unwrap_err();
        assert!(err.contains("xsel"), "{err}");
    }
}
