//! Voice-open apps on Windows: "YouTube খোলো" / "open Chrome" /
//! "Discord खोलो" launches the program. Only an exact open-pattern
//! whole utterance matches; normal dictation is never eaten.
//! Resolution order: Start Menu shortcuts (installed programs),
//! known install paths / system tools, then web URLs for web apps.
//! Not found -> status message, never a crash.
//!
//! Developer: surjolive (https://github.com/surjolive)

/// Bangla/Hindi spoken names -> the English name programs carry.
/// (Same alias map as the Android app, plus PC programs.)
pub fn alias_for(spoken: &str) -> Option<&'static str> {
    Some(match spoken.trim().to_lowercase().as_str() {
        "ইউটিউব" | "यूट्यूब" => "youtube",
        "ফেসবুক" | "फेसबुक" => "facebook",
        "হোয়াটসঅ্যাপ" | "হোয়াটস অ্যাপ" | "व्हाट्सएप" | "वाट्सएप" => "whatsapp",
        "মেসেঞ্জার" | "मैसेंजर" => "messenger",
        "টিকটক" | "টিক টক" | "टिकटॉक" => "tiktok",
        "ডিসকর্ড" | "डिस्कॉर्ड" => "discord",
        "ক্রোম" | "क्रोम" => "chrome",
        "এজ" | "মাইক্রোসফট এজ" => "edge",
        "ফায়ারফক্স" => "firefox",
        "ব্রেভ" => "brave",
        "সেটিংস" | "সেটিং" | "सेटिंग्स" => "settings",
        "ফ্রি ফায়ার" | "ফ্রিফায়ার" | "फ्री फायर" => "free fire",
        "ইনস্টাগ্রাম" | "इंस्टाग्राम" => "instagram",
        "টেলিগ্রাম" | "टेलीग्राम" => "telegram",
        "জিমেইল" | "মেইল" | "जीमेल" => "gmail",
        "ম্যাপস" | "মানচিত্র" | "मैप्स" => "maps",
        "ক্যালকুলেটর" | "कैलकुलेटर" => "calculator",
        "গুগল" | "गूगल" => "google",
        "নোটপ্যাড" | "নোটস" | "নোট" | "नोट्स" => "notepad",
        "ফাইল এক্সপ্লোরার" | "এক্সপ্লোরার" | "ফাইলস" | "ফাইল" | "फ़ाइल" => "file explorer",
        "ওবিএস" | "ও বি এস" => "obs",
        "ভিএস কোড" | "ভিজ্যুয়াল স্টুডিও কোড" => "visual studio code",
        "ওয়ার্ড" => "word",
        "এক্সেল" => "excel",
        "পাওয়ারপয়েন্ট" => "powerpoint",
        "পেইন্ট" => "paint",
        "টাস্ক ম্যানেজার" => "task manager",
        "কন্ট্রোল প্যানেল" => "control panel",
        "জুম" => "zoom",
        "স্পটিফাই" => "spotify",
        "স্টিম" => "steam",
        "ব্লুস্ট্যাকস" | "ব্লু স্ট্যাকস" => "bluestacks",
        "এলডি প্লেয়ার" => "ldplayer",
        "কথাটাইপ" => "kothatype",
        _ => return None,
    })
}

const OPEN_SUFFIXES: &[&str] = &[
    "খুলে দাও", "চালু করো", "ওপেন করো", "খোলো", "খুলো", "খুলুন",
    "खोल दो", "चालू करो", "खोलिए", "खोलो",
    "open karo", "open koro", "open",
];
const OPEN_PREFIXES: &[&str] = &["open", "launch", "খোলো", "খুলো", "खोलो"];

/// If the whole utterance is an open-app command, returns the spoken
/// app name; otherwise None (normal dictation).
pub fn parse_open_app_command(text: &str) -> Option<String> {
    let cleaned = text
        .trim()
        .to_lowercase()
        .trim_end_matches(['.', '!', '?', '।', ',', ' ', '\t', '\n'])
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ");
    if cleaned.is_empty() {
        return None;
    }
    let mut suffixes: Vec<&&str> = OPEN_SUFFIXES.iter().collect();
    suffixes.sort_by_key(|s| std::cmp::Reverse(s.len()));
    for suffix in suffixes {
        if let Some(name) = cleaned.strip_suffix(&format!(" {}", suffix)) {
            let name = name.trim();
            if !name.is_empty() && name.split(' ').count() <= 4 {
                return Some(name.to_string());
            }
        }
    }
    let mut prefixes: Vec<&&str> = OPEN_PREFIXES.iter().collect();
    prefixes.sort_by_key(|s| std::cmp::Reverse(s.len()));
    for prefix in prefixes {
        if let Some(name) = cleaned.strip_prefix(&format!("{} ", prefix)) {
            let name = name.trim();
            if !name.is_empty() && name.split(' ').count() <= 4 {
                return Some(name.to_string());
            }
        }
    }
    None
}

pub fn normalize_app_name(name: &str) -> String {
    name.to_lowercase()
        .chars()
        .filter(|c| !matches!(c, ' ' | '\t' | '-' | '_' | '.' | ',' | '\'' | '’'))
        .collect()
}

/// Best-matching label for a spoken name (alias map first, then
/// exact / prefix / contains on normalized labels).
pub fn match_app_label(spoken: &str, labels: &[String]) -> Option<String> {
    let query = alias_for(spoken).unwrap_or(spoken);
    let q = normalize_app_name(query);
    if q.is_empty() {
        return None;
    }
    let normalized: Vec<(&String, String)> =
        labels.iter().map(|l| (l, normalize_app_name(l))).collect();
    if let Some((label, _)) = normalized.iter().find(|(_, n)| *n == q) {
        return Some((*label).clone());
    }
    if let Some((label, _)) = normalized
        .iter()
        .filter(|(_, n)| n.starts_with(&q))
        .min_by_key(|(_, n)| n.len())
    {
        return Some((*label).clone());
    }
    if let Some((label, _)) = normalized
        .iter()
        .filter(|(_, n)| q.starts_with(n.as_str()) && n.len() >= 3)
        .max_by_key(|(_, n)| n.len())
    {
        return Some((*label).clone());
    }
    normalized
        .iter()
        .filter(|(_, n)| n.contains(&q))
        .min_by_key(|(_, n)| n.len())
        .map(|(label, _)| (*label).clone())
}

/// Web apps opened in the default browser when no installed program
/// matches.
pub fn web_url_for(name: &str) -> Option<&'static str> {
    Some(match normalize_app_name(name).as_str() {
        "youtube" => "https://www.youtube.com",
        "facebook" => "https://www.facebook.com",
        "whatsapp" => "https://web.whatsapp.com",
        "messenger" => "https://www.messenger.com",
        "instagram" => "https://www.instagram.com",
        "tiktok" => "https://www.tiktok.com",
        "gmail" => "https://mail.google.com",
        "google" => "https://www.google.com",
        "maps" | "googlemaps" => "https://maps.google.com",
        "telegram" => "https://web.telegram.org",
        "twitter" | "x" => "https://x.com",
        "discord" => "https://discord.com/app",
        _ => return None,
    })
}

/// System tools / shell targets by normalized name.
pub fn system_target_for(name: &str) -> Option<&'static str> {
    Some(match normalize_app_name(name).as_str() {
        "settings" => "ms-settings:",
        "calculator" => "calc.exe",
        "notepad" => "notepad.exe",
        "fileexplorer" | "explorer" => "explorer.exe",
        "paint" => "mspaint.exe",
        "taskmanager" => "taskmgr.exe",
        "controlpanel" => "control.exe",
        "word" => "winword.exe",
        "excel" => "excel.exe",
        "powerpoint" => "powerpnt.exe",
        _ => return None,
    })
}

#[cfg(windows)]
pub mod launch {
    use super::*;
    use std::path::PathBuf;
    use windows::core::PCWSTR;
    use windows::Win32::UI::Shell::ShellExecuteW;
    use windows::Win32::UI::WindowsAndMessaging::SW_SHOWNORMAL;

    fn shell_open(target: &str) -> bool {
        let op: Vec<u16> = "open".encode_utf16().chain([0]).collect();
        let file: Vec<u16> = target.encode_utf16().chain([0]).collect();
        unsafe {
            let result = ShellExecuteW(
                None,
                PCWSTR(op.as_ptr()),
                PCWSTR(file.as_ptr()),
                None,
                None,
                SW_SHOWNORMAL,
            );
            result.0 as isize > 32
        }
    }

    fn start_menu_shortcuts() -> Vec<(String, PathBuf)> {
        let mut roots = Vec::new();
        if let Ok(program_data) = std::env::var("ProgramData") {
            roots.push(
                PathBuf::from(program_data)
                    .join(r"Microsoft\Windows\Start Menu\Programs"),
            );
        }
        if let Ok(appdata) = std::env::var("APPDATA") {
            roots.push(
                PathBuf::from(appdata).join(r"Microsoft\Windows\Start Menu\Programs"),
            );
        }
        let mut out = Vec::new();
        let mut stack = roots;
        while let Some(dir) = stack.pop() {
            if let Ok(entries) = std::fs::read_dir(&dir) {
                for entry in entries.flatten() {
                    let path = entry.path();
                    if path.is_dir() {
                        stack.push(path);
                    } else if path
                        .extension()
                        .map(|e| e.eq_ignore_ascii_case("lnk"))
                        .unwrap_or(false)
                    {
                        if let Some(stem) = path.file_stem().and_then(|s| s.to_str()) {
                            out.push((stem.to_string(), path));
                        }
                    }
                }
            }
        }
        out
    }

    fn known_exe_paths(name: &str) -> Vec<PathBuf> {
        let pf = std::env::var("ProgramFiles").unwrap_or_default();
        let pf86 = std::env::var("ProgramFiles(x86)").unwrap_or_default();
        let local = std::env::var("LOCALAPPDATA").unwrap_or_default();
        let candidates: &[&str] = match normalize_app_name(name).as_str() {
            "chrome" | "googlechrome" => &[
                r"Google\Chrome\Application\chrome.exe",
            ],
            "edge" | "microsoftedge" => &[r"Microsoft\Edge\Application\msedge.exe"],
            "firefox" => &[r"Mozilla Firefox\firefox.exe"],
            "brave" => &[r"BraveSoftware\Brave-Browser\Application\brave.exe"],
            "discord" => &[r"Discord\Update.exe"],
            "obs" | "obsstudio" => &[r"obs-studio\bin\64bit\obs64.exe"],
            "visualstudiocode" | "vscode" => &[r"Microsoft VS Code\Code.exe"],
            "telegram" => &[r"Telegram Desktop\Telegram.exe"],
            "whatsapp" => &[r"WhatsApp\WhatsApp.exe"],
            "zoom" => &[r"Zoom\bin\Zoom.exe"],
            "spotify" => &[r"Spotify\Spotify.exe"],
            "steam" => &[r"Steam\steam.exe"],
            "bluestacks" => &[r"BlueStacks_nxt\HD-Player.exe"],
            "ldplayer" => &[r"LDPlayer\dnplayer.exe"],
            "freefire" => &[
                r"BlueStacks_nxt\HD-Player.exe",
                r"LDPlayer\dnplayer.exe",
            ],
            _ => &[],
        };
        let mut paths = Vec::new();
        for rel in candidates {
            for base in [&pf, &pf86, &local] {
                if !base.is_empty() {
                    paths.push(PathBuf::from(base).join(rel));
                }
            }
        }
        paths
    }

    /// Launch the app matching the spoken name. Returns a display
    /// label on success, None when nothing matches / cannot launch.
    pub fn launch_app_by_voice(spoken: &str) -> Option<String> {
        let query = alias_for(spoken).unwrap_or(spoken).to_string();
        // 1. Installed programs via Start Menu shortcuts.
        let shortcuts = start_menu_shortcuts();
        let labels: Vec<String> = shortcuts.iter().map(|(l, _)| l.clone()).collect();
        if let Some(label) = match_app_label(spoken, &labels) {
            if let Some((_, path)) = shortcuts.iter().find(|(l, _)| *l == label) {
                if shell_open(&path.to_string_lossy()) {
                    return Some(label);
                }
            }
        }
        // 2. Known install paths (Free Fire -> emulator if present).
        for path in known_exe_paths(&query) {
            if path.exists() && shell_open(&path.to_string_lossy()) {
                return Some(query.clone());
            }
        }
        // 3. System tools.
        if let Some(target) = system_target_for(&query) {
            if shell_open(target) {
                return Some(query.clone());
            }
        }
        // 4. Web apps in the default browser.
        if let Some(url) = web_url_for(&query) {
            if shell_open(url) {
                return Some(query.clone());
            }
        }
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_open_patterns() {
        assert_eq!(parse_open_app_command("YouTube খোলো").as_deref(), Some("youtube"));
        assert_eq!(parse_open_app_command("ইউটিউব খোলো").as_deref(), Some("ইউটিউব"));
        assert_eq!(parse_open_app_command("open Chrome").as_deref(), Some("chrome"));
        assert_eq!(parse_open_app_command("Discord खोलो").as_deref(), Some("discord"));
        assert_eq!(parse_open_app_command("আমি YouTube দেখি"), None);
        assert_eq!(parse_open_app_command("open"), None);
    }

    #[test]
    fn alias_and_match() {
        let labels = vec![
            "Google Chrome".to_string(),
            "Discord".to_string(),
            "OBS Studio".to_string(),
            "Visual Studio Code".to_string(),
        ];
        assert_eq!(match_app_label("ক্রোম", &labels).as_deref(), Some("Google Chrome"));
        assert_eq!(match_app_label("ডিসকর্ড", &labels).as_deref(), Some("Discord"));
        assert_eq!(match_app_label("obs", &labels).as_deref(), Some("OBS Studio"));
        assert_eq!(match_app_label("unknownthing", &labels), None);
    }

    #[test]
    fn web_and_system_targets() {
        assert_eq!(web_url_for("youtube"), Some("https://www.youtube.com"));
        assert_eq!(system_target_for("calculator"), Some("calc.exe"));
        assert_eq!(system_target_for("settings"), Some("ms-settings:"));
    }
}
