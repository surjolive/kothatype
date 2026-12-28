//! Automatic update from GitHub Releases (no API key).
//! Same scheme as the Python updater: check
//! api.github.com/repos/surjolive/kothatype/releases/latest, download
//! the KothaType.exe asset in the background, install on tray-menu
//! click or on quit via a batch script that waits for this process to
//! exit, replaces the EXE, relaunches, and deletes itself.
//! Every failure becomes a status result; never crashes dictation.
//!
//! Developer: surjolive (https://github.com/surjolive)

use std::io::Read;
use std::path::PathBuf;

pub const VERSION: &str = env!("CARGO_PKG_VERSION");
pub const RELEASES_LATEST_URL: &str =
    "https://api.github.com/repos/surjolive/kothatype/releases/latest";
pub const ASSET_NAME: &str = "KothaType.exe";

pub fn parse_version(text: &str) -> Vec<u64> {
    let t = text.trim().trim_start_matches('v');
    let mut parts = Vec::new();
    for part in t.split('.') {
        let digits: String = part.chars().take_while(|c| c.is_ascii_digit()).collect();
        if digits.is_empty() {
            break;
        }
        match digits.parse::<u64>() {
            Ok(n) => parts.push(n),
            Err(_) => break,
        }
    }
    parts
}

pub fn is_newer(latest: &str, current: &str) -> bool {
    let (new, old) = (parse_version(latest), parse_version(current));
    if new.is_empty() || old.is_empty() {
        return false;
    }
    let width = new.len().max(old.len());
    let pad = |v: &Vec<u64>| {
        let mut v = v.clone();
        v.resize(width, 0);
        v
    };
    pad(&new) > pad(&old)
}

#[derive(Debug, Clone, PartialEq)]
pub struct UpdateInfo {
    pub version: String,
    pub tag: String,
    pub download_url: String,
    pub size: u64,
    pub html_url: String,
}

#[derive(Debug, Clone, PartialEq)]
pub enum UpdateCheck {
    Update(UpdateInfo),
    Current,
    NoRelease,
    Error(String),
}

pub fn select_asset<'a>(assets: &'a [serde_json::Value]) -> Option<&'a serde_json::Value> {
    let usable = |a: &&serde_json::Value| {
        a.get("browser_download_url")
            .and_then(|v| v.as_str())
            .map(|s| !s.is_empty())
            .unwrap_or(false)
    };
    assets
        .iter()
        .filter(usable)
        .find(|a| a.get("name").and_then(|v| v.as_str()) == Some(ASSET_NAME))
        .or_else(|| {
            assets.iter().filter(usable).find(|a| {
                a.get("name")
                    .and_then(|v| v.as_str())
                    .map(|n| n.to_lowercase().ends_with(".exe"))
                    .unwrap_or(false)
            })
        })
}

pub fn check_from_payload(payload: &serde_json::Value, current: &str) -> UpdateCheck {
    let tag = payload
        .get("tag_name")
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .to_string();
    if !is_newer(&tag, current) {
        return UpdateCheck::Current;
    }
    let assets = payload
        .get("assets")
        .and_then(|v| v.as_array())
        .cloned()
        .unwrap_or_default();
    match select_asset(&assets) {
        None => UpdateCheck::Error(format!(
            "নতুন version {} আছে, কিন্তু {} পাওয়া যায়নি।",
            tag, ASSET_NAME
        )),
        Some(asset) => UpdateCheck::Update(UpdateInfo {
            version: parse_version(&tag)
                .iter()
                .map(|n| n.to_string())
                .collect::<Vec<_>>()
                .join("."),
            tag,
            download_url: asset["browser_download_url"].as_str().unwrap_or("").to_string(),
            size: asset.get("size").and_then(|v| v.as_u64()).unwrap_or(0),
            html_url: payload
                .get("html_url")
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .to_string(),
        }),
    }
}

pub fn check_for_update(current: &str) -> UpdateCheck {
    let agent = ureq::AgentBuilder::new()
        .timeout(std::time::Duration::from_secs(10))
        .build();
    let response = agent
        .get(RELEASES_LATEST_URL)
        .set(
            "User-Agent",
            &format!("KothaType/{} (+https://github.com/surjolive/kothatype)", VERSION),
        )
        .set("Accept", "application/vnd.github+json")
        .call();
    match response {
        Ok(r) => match r.into_json::<serde_json::Value>() {
            Ok(payload) => check_from_payload(&payload, current),
            Err(e) => UpdateCheck::Error(format!("Update check failed: {}", e)),
        },
        Err(ureq::Error::Status(404, _)) => UpdateCheck::NoRelease,
        Err(e) => UpdateCheck::Error(format!("Update check failed: {}", e)),
    }
}

pub fn download_update(info: &UpdateInfo, dest_dir: &std::path::Path) -> Result<PathBuf, String> {
    std::fs::create_dir_all(dest_dir).map_err(|e| e.to_string())?;
    let final_path = dest_dir.join(format!("KothaType-{}.exe", info.version));
    let part = dest_dir.join(format!("KothaType-{}.exe.part", info.version));
    let agent = ureq::AgentBuilder::new()
        .timeout(std::time::Duration::from_secs(180))
        .build();
    let response = agent
        .get(&info.download_url)
        .set("User-Agent", &format!("KothaType/{}", VERSION))
        .call()
        .map_err(|e| e.to_string())?;
    let mut reader = response.into_reader();
    let mut file = std::fs::File::create(&part).map_err(|e| e.to_string())?;
    std::io::copy(&mut reader, &mut file).map_err(|e| e.to_string())?;
    drop(file);
    let size = std::fs::metadata(&part).map(|m| m.len()).unwrap_or(0);
    if size == 0 {
        let _ = std::fs::remove_file(&part);
        return Err("Downloaded update is empty.".to_string());
    }
    if info.size > 0 && size != info.size {
        let _ = std::fs::remove_file(&part);
        return Err(format!(
            "Downloaded update size mismatch: {} != {}.",
            size, info.size
        ));
    }
    std::fs::rename(&part, &final_path).map_err(|e| e.to_string())?;
    Ok(final_path)
}

pub fn build_replace_script(new_exe: &str, target_exe: &str, pid: u32) -> String {
    format!(
        "@echo off\r\n\
         rem KothaType auto-update: replace the EXE after it exits.\r\n\
         :wait\r\n\
         tasklist /FI \"PID eq {pid}\" 2>nul | findstr /C:\" {pid} \" >nul\r\n\
         if not errorlevel 1 (\r\n  timeout /t 1 /nobreak >nul\r\n  goto wait\r\n)\r\n\
         copy /Y \"{new_exe}\" \"{target_exe}\" >nul\r\n\
         if errorlevel 1 (\r\n  timeout /t 2 /nobreak >nul\r\n  copy /Y \"{new_exe}\" \"{target_exe}\" >nul\r\n)\r\n\
         start \"\" \"{target_exe}\"\r\n\
         del \"{new_exe}\" >nul 2>&1\r\n\
         del \"%~f0\" >nul 2>&1\r\n",
        pid = pid,
        new_exe = new_exe,
        target_exe = target_exe
    )
}

/// Launch the replace script for the running EXE. In dev builds
/// (debug_assertions) nothing is replaced.
pub fn schedule_self_replace(new_exe: &std::path::Path) -> Option<PathBuf> {
    if cfg!(debug_assertions) {
        return None;
    }
    let target = std::env::current_exe().ok()?;
    let dir = std::env::temp_dir().join(format!("kothatype-update-{}", std::process::id()));
    std::fs::create_dir_all(&dir).ok()?;
    let script = dir.join("update.bat");
    let body = build_replace_script(
        &new_exe.to_string_lossy(),
        &target.to_string_lossy(),
        std::process::id(),
    );
    std::fs::write(&script, body).ok()?;
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        std::process::Command::new("cmd")
            .args(["/c", &script.to_string_lossy()])
            .creation_flags(CREATE_NO_WINDOW)
            .spawn()
            .ok()?;
    }
    #[cfg(windows)]
    {
        Some(script)
    }
    #[cfg(not(windows))]
    {
        let _ = script;
        None
    }
}

pub fn read_to_string_limited<R: Read>(mut r: R, limit: usize) -> String {
    let mut buf = vec![0u8; limit];
    let n = r.read(&mut buf).unwrap_or(0);
    String::from_utf8_lossy(&buf[..n]).to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn version_compare() {
        assert!(is_newer("v1.4.0", "1.3.0"));
        assert!(is_newer("1.3.1", "1.3.0"));
        assert!(!is_newer("v1.3.0", "1.3.0"));
        assert!(!is_newer("v1.2.9", "1.3.0"));
        assert!(!is_newer("junk", "1.3.0"));
    }

    #[test]
    fn payload_selection() {
        let payload = serde_json::json!({
            "tag_name": "v1.4.0",
            "html_url": "https://example.invalid/release",
            "assets": [
                {"name": "KothaType.apk", "browser_download_url": "https://x/apk", "size": 10},
                {"name": "KothaType.exe", "browser_download_url": "https://x/exe", "size": 42}
            ]
        });
        match check_from_payload(&payload, "1.3.0") {
            UpdateCheck::Update(info) => {
                assert_eq!(info.version, "1.4.0");
                assert_eq!(info.download_url, "https://x/exe");
                assert_eq!(info.size, 42);
            }
            other => panic!("expected update, got {:?}", other),
        }
        assert_eq!(check_from_payload(&payload, "1.4.0"), UpdateCheck::Current);
    }

    #[test]
    fn replace_script_waits_and_relaunches() {
        let s = build_replace_script(r"C:\tmp\new.exe", r"C:\app\KothaType.exe", 1234);
        assert!(s.contains("PID eq 1234"));
        assert!(s.contains(r#"copy /Y "C:\tmp\new.exe" "C:\app\KothaType.exe""#));
        assert!(s.contains(r#"start "" "C:\app\KothaType.exe""#));
    }
}
