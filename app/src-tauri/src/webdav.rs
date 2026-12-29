//! Standard WebDAV sync for encrypted DuoVect portable seed files (`HWP1`).
//! Credentials are passed to `curl` via `--config -` on stdin so they never appear in CLI args.

pub const SEED_MAGIC: &[u8; 4] = b"HWP1";
#[cfg(not(target_os = "android"))]
const MAX_SEED_BYTES: usize = 16 * 1024 * 1024;

pub fn build_remote_url(base_url: &str, remote_path: &str) -> Result<String, String> {
    let base = base_url.trim().trim_end_matches('/');
    if base.is_empty() {
        return Err("请先填写 WebDAV 服务器地址".into());
    }
    let lower = base.to_ascii_lowercase();
    if !lower.starts_with("https://") && !lower.starts_with("http://") {
        return Err("WebDAV 地址必须以 https:// 或 http:// 开头".into());
    }
    let rel = remote_path
        .trim()
        .replace('\\', "/")
        .trim_start_matches('/')
        .to_owned();
    let rel = if rel.is_empty() {
        "duovect-sync.dat".to_owned()
    } else {
        rel
    };
    if rel.split('/').any(|seg| seg == "..") {
        return Err("WebDAV 远端路径不能包含 ..".into());
    }
    if rel.contains('\r') || rel.contains('\n') || base.contains('\r') || base.contains('\n') {
        return Err("WebDAV 地址或路径包含非法字符".into());
    }
    Ok(format!("{base}/{rel}"))
}

#[cfg(not(target_os = "android"))]
fn curl_escape_value(val: &str) -> String {
    val.replace('\\', "\\\\")
        .replace('"', "\\\"")
        .replace('\r', "")
        .replace('\n', "")
}

#[cfg(not(target_os = "android"))]
fn build_curl_config(url: &str, username: &str, password: &str) -> String {
    let mut cfg = format!("url = \"{}\"\n", curl_escape_value(url));
    if !username.trim().is_empty() || !password.is_empty() {
        let userpass = format!("{}:{}", username.trim(), password);
        cfg.push_str(&format!("user = \"{}\"\n", curl_escape_value(&userpass)));
    }
    cfg
}

#[cfg(not(target_os = "android"))]
fn curl_command() -> std::process::Command {
    let bin = if cfg!(windows) { "curl.exe" } else { "curl" };
    let mut cmd = std::process::Command::new(bin);
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        cmd.creation_flags(0x0800_0000); // CREATE_NO_WINDOW
    }
    cmd
}

#[cfg(not(target_os = "android"))]
fn run_curl_put_once(
    url: &str,
    username: &str,
    password: &str,
    local_path: &std::path::Path,
    proxy_port: Option<u16>,
) -> Result<(), String> {
    use std::io::Write;
    use std::process::Stdio;

    let mut cmd = curl_command();
    cmd.args([
        "-sS",
        "-L",
        "--max-time",
        "25",
        "--config",
        "-",
        "-X",
        "PUT",
        "-T",
    ])
    .arg(local_path)
    .args(["-H", "Content-Type: application/octet-stream", "-w", "%{http_code}", "-o", if cfg!(windows) { "NUL" } else { "/dev/null" }])
    .stdin(Stdio::piped())
    .stdout(Stdio::piped())
    .stderr(Stdio::piped());

    if let Some(p) = proxy_port {
        cmd.args(["-x", &format!("http://127.0.0.1:{p}")]);
    }

    let mut child = cmd.spawn().map_err(|e| format!("无法调用 curl：{e}"))?;
    if let Some(mut stdin) = child.stdin.take() {
        let cfg = build_curl_config(url, username, password);
        stdin
            .write_all(cfg.as_bytes())
            .map_err(|e| format!("写入 WebDAV 凭据失败：{e}"))?;
    }
    let output = child.wait_with_output().map_err(|e| format!("等待 curl 失败：{e}"))?;
    let code_str = String::from_utf8_lossy(&output.stdout).trim().to_owned();
    let http_code: u16 = code_str.parse().unwrap_or(0);
    if !output.status.success() {
        let err = String::from_utf8_lossy(&output.stderr).trim().to_owned();
        return Err(if err.is_empty() {
            format!("WebDAV 上传失败 (HTTP {http_code})")
        } else {
            format!("WebDAV 上传失败：{err}")
        });
    }
    if !(200..300).contains(&http_code) {
        return Err(match http_code {
            401 | 403 => format!("WebDAV 认证失败 (HTTP {http_code})，请检查用户名与应用密码"),
            404 => "WebDAV 远端目录不存在 (HTTP 404)".into(),
            _ => format!("WebDAV 服务器返回异常状态 (HTTP {http_code})"),
        });
    }
    Ok(())
}

#[cfg(not(target_os = "android"))]
fn run_curl_get_once(
    url: &str,
    username: &str,
    password: &str,
    out_path: &std::path::Path,
    proxy_port: Option<u16>,
) -> Result<Vec<u8>, String> {
    use std::io::Write;
    use std::process::Stdio;

    let mut cmd = curl_command();
    cmd.args([
        "-sS",
        "-L",
        "--max-time",
        "25",
        "--config",
        "-",
        "-o",
    ])
    .arg(out_path)
    .args(["-w", "%{http_code}"])
    .stdin(Stdio::piped())
    .stdout(Stdio::piped())
    .stderr(Stdio::piped());

    if let Some(p) = proxy_port {
        cmd.args(["-x", &format!("http://127.0.0.1:{p}")]);
    }

    let mut child = cmd.spawn().map_err(|e| format!("无法调用 curl：{e}"))?;
    if let Some(mut stdin) = child.stdin.take() {
        let cfg = build_curl_config(url, username, password);
        stdin
            .write_all(cfg.as_bytes())
            .map_err(|e| format!("写入 WebDAV 凭据失败：{e}"))?;
    }
    let output = child.wait_with_output().map_err(|e| format!("等待 curl 失败：{e}"))?;
    let code_str = String::from_utf8_lossy(&output.stdout).trim().to_owned();
    let http_code: u16 = code_str.parse().unwrap_or(0);
    if !output.status.success() {
        let err = String::from_utf8_lossy(&output.stderr).trim().to_owned();
        return Err(if err.is_empty() {
            format!("WebDAV 下载失败 (HTTP {http_code})")
        } else {
            format!("WebDAV 下载失败：{err}")
        });
    }
    if !(200..300).contains(&http_code) {
        return Err(match http_code {
            401 | 403 => format!("WebDAV 认证失败 (HTTP {http_code})，请检查用户名与应用密码"),
            404 => "远端尚未找到同步文件 (HTTP 404)".into(),
            _ => format!("WebDAV 服务器返回异常状态 (HTTP {http_code})"),
        });
    }
    let bytes = std::fs::read(out_path).map_err(|e| format!("读取下载内容失败：{e}"))?;
    if bytes.len() > MAX_SEED_BYTES {
        return Err("远端同步文件过大，已拒绝导入".into());
    }
    if bytes.len() < 4 || &bytes[..4] != SEED_MAGIC {
        return Err("远端文件不是有效的 DuoVect 加密同步包 (缺少 HWP1 文件头)".into());
    }
    Ok(bytes)
}

#[cfg(not(target_os = "android"))]
pub fn upload_encrypted_seed(
    base_url: &str,
    username: &str,
    password: &str,
    remote_path: &str,
    data: &[u8],
    proxy_port: Option<u16>,
) -> Result<String, String> {
    if data.len() < 4 || &data[..4] != SEED_MAGIC {
        return Err("待上传数据缺少 HWP1 加密文件头".into());
    }
    let url = build_remote_url(base_url, remote_path)?;
    let mut tmp = tempfile::NamedTempFile::new().map_err(|e| format!("无法创建临时文件：{e}"))?;
    use std::io::Write;
    tmp.write_all(data)
        .and_then(|_| tmp.as_file().sync_all())
        .map_err(|e| format!("写入临时同步文件失败：{e}"))?;
    let local_path = tmp.path();

    match run_curl_put_once(&url, username, password, local_path, None) {
        Ok(()) => Ok(url),
        Err(direct_err) => {
            if let Some(p) = proxy_port {
                run_curl_put_once(&url, username, password, local_path, Some(p))
                    .map(|()| url)
                    .map_err(|proxy_err| format!("{direct_err}；代理重试也失败：{proxy_err}"))
            } else {
                Err(direct_err)
            }
        }
    }
}

#[cfg(not(target_os = "android"))]
pub fn download_encrypted_seed(
    base_url: &str,
    username: &str,
    password: &str,
    remote_path: &str,
    proxy_port: Option<u16>,
) -> Result<Vec<u8>, String> {
    let url = build_remote_url(base_url, remote_path)?;
    let tmp = tempfile::NamedTempFile::new().map_err(|e| format!("无法创建临时文件：{e}"))?;
    let out_path = tmp.path();

    match run_curl_get_once(&url, username, password, out_path, None) {
        Ok(bytes) => Ok(bytes),
        Err(direct_err) => {
            if let Some(p) = proxy_port {
                run_curl_get_once(&url, username, password, out_path, Some(p))
                    .map_err(|proxy_err| format!("{direct_err}；代理重试也失败：{proxy_err}"))
            } else {
                Err(direct_err)
            }
        }
    }
}

#[cfg(target_os = "android")]
pub fn upload_encrypted_seed(
    _base_url: &str,
    _username: &str,
    _password: &str,
    _remote_path: &str,
    _data: &[u8],
    _proxy_port: Option<u16>,
) -> Result<String, String> {
    Err("WebDAV 云同步当前仅支持桌面端 (Windows / macOS)".into())
}

#[cfg(target_os = "android")]
pub fn download_encrypted_seed(
    _base_url: &str,
    _username: &str,
    _password: &str,
    _remote_path: &str,
    _proxy_port: Option<u16>,
) -> Result<Vec<u8>, String> {
    Err("WebDAV 云同步当前仅支持桌面端 (Windows / macOS)".into())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn builds_and_normalizes_remote_url() {
        assert_eq!(
            build_remote_url("https://dav.example.com/dav/", "/duovect/sync.dat").unwrap(),
            "https://dav.example.com/dav/duovect/sync.dat"
        );
        assert_eq!(
            build_remote_url("https://dav.example.com", "").unwrap(),
            "https://dav.example.com/duovect-sync.dat"
        );
        assert_eq!(
            build_remote_url("http://127.0.0.1:8080/webdav", "a\\b.dat").unwrap(),
            "http://127.0.0.1:8080/webdav/a/b.dat"
        );
    }

    #[test]
    fn rejects_invalid_scheme_empty_and_traversal() {
        assert!(build_remote_url("", "sync.dat").is_err());
        assert!(build_remote_url("ftp://dav.example.com", "sync.dat").is_err());
        assert!(build_remote_url("https://dav.example.com", "../secret.dat").is_err());
        assert!(build_remote_url("https://dav.example.com\r\nX-Test: 1", "sync.dat").is_err());
    }
}
