//! Windows shell: system tray icon + menu, global hotkeys,
//! clipboard paste insertion, balloons. No window is shown while
//! dictating; the app lives hidden in the tray (background mode),
//! exactly like the Python version. Settings are changed from the
//! tray menu (Bangla+English labels, saved immediately).
//!
//! Developer: surjolive (https://github.com/surjolive)

use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, AtomicIsize, Ordering};
use std::sync::{Mutex, OnceLock};

use windows::core::{w, PCWSTR};
use windows::Win32::Foundation::{HINSTANCE, HWND, LPARAM, LRESULT, POINT, WPARAM};
use windows::Win32::System::DataExchange::{
    CloseClipboard, EmptyClipboard, GetClipboardData, OpenClipboard, SetClipboardData,
};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::System::Memory::{GlobalAlloc, GlobalLock, GlobalUnlock, GMEM_MOVEABLE};
use windows::Win32::System::Diagnostics::Debug::MessageBeep;
use windows::Win32::System::Threading::CreateMutexW;
use windows::Win32::UI::Input::KeyboardAndMouse::{
    RegisterHotKey, SendInput, INPUT, INPUT_0, INPUT_KEYBOARD, KEYBDINPUT, KEYEVENTF_KEYUP,
    MOD_ALT, MOD_CONTROL, MOD_NOREPEAT, VIRTUAL_KEY, VK_BACK, VK_C, VK_CONTROL, VK_SPACE, VK_V,
};
use windows::Win32::UI::Shell::{
    Shell_NotifyIconW, NIF_ICON, NIF_INFO, NIF_MESSAGE, NIF_TIP, NIIF_INFO, NIM_ADD, NIM_DELETE,
    NIM_MODIFY, NOTIFYICONDATAW,
};
use windows::Win32::UI::WindowsAndMessaging::{
    AppendMenuW, CreatePopupMenu, CreateWindowExW, DefWindowProcW, DestroyMenu, DispatchMessageW,
    GetCursorPos, GetMessageW, LoadIconW, PostMessageW, PostQuitMessage,
    RegisterClassW, SetForegroundWindow, TrackPopupMenu, TranslateMessage, IDI_APPLICATION,
    IDI_EXCLAMATION, MB_ICONASTERISK, MF_CHECKED, MF_POPUP, MF_SEPARATOR, MF_STRING, MSG,
    TPM_BOTTOMALIGN, TPM_LEFTALIGN, TPM_RIGHTBUTTON, WINDOW_EX_STYLE, WM_APP, WM_COMMAND,
    WM_DESTROY, WM_HOTKEY, WM_LBUTTONDBLCLK, WM_NULL, WM_RBUTTONUP, WNDCLASSW, WS_POPUP,
};

use crate::audio;
use crate::history::HistoryStore;
use crate::pipeline::{process_utterance, Action};
use crate::recognizer::{self, Recognizer};
use crate::settings::{Settings, SettingsStore};
use crate::text::{LanguageMode, TranslateMode, VoiceCommand};
use crate::translator::maybe_translate;
use crate::updater::{self, UpdateCheck};

const WM_TRAY: u32 = WM_APP + 1;
const HOTKEY_DICTATE: i32 = 1;
const HOTKEY_COPY: i32 = 2;
const CF_UNICODETEXT: u32 = 13;

// Tray menu command IDs.
const ID_DICTATE: usize = 100;
const ID_COPY_LAST: usize = 101;
const ID_LANG_BN: usize = 110;
const ID_LANG_EN: usize = 111;
const ID_LANG_AUTO: usize = 112;
const ID_LANG_HI: usize = 113;
const ID_TR_OFF: usize = 120;
const ID_TR_BN_EN: usize = 121;
const ID_TR_EN_BN: usize = 122;
const ID_TR_AUTO: usize = 123;
const ID_SET_AUTO_UPDATE: usize = 130;
const ID_SET_HISTORY: usize = 131;
const ID_SET_PUNCT: usize = 132;
const ID_SET_CAPS: usize = 133;
const ID_SET_START_HIDDEN: usize = 134;
const ID_SET_SOUND: usize = 135;
const ID_SET_THEME: usize = 136;
const ID_CLEAR_HISTORY: usize = 137;
const ID_UPDATE_CHECK: usize = 140;
const ID_UPDATE_INSTALL: usize = 141;
const ID_ABOUT: usize = 150;
const ID_QUIT: usize = 151;

struct AppState {
    settings: Settings,
    store: SettingsStore,
    history: HistoryStore,
    language: LanguageMode,
    translate: TranslateMode,
    listening: bool,
    stop_flag: std::sync::Arc<AtomicBool>,
    last_inserted: String,
    downloaded_update: Option<PathBuf>,
    update_version: String,
}

fn state() -> &'static Mutex<AppState> {
    static STATE: OnceLock<Mutex<AppState>> = OnceLock::new();
    STATE.get_or_init(|| {
        let store = SettingsStore::new(None);
        let settings = store.load();
        let history = HistoryStore::new(None);
        let last = if settings.history_enabled {
            history.last()
        } else {
            String::new()
        };
        Mutex::new(AppState {
            language: LanguageMode::from_value(&settings.default_language),
            translate: TranslateMode::from_value(&settings.translator_default),
            settings,
            store,
            history,
            listening: false,
            stop_flag: std::sync::Arc::new(AtomicBool::new(false)),
            last_inserted: last,
            downloaded_update: None,
            update_version: String::new(),
        })
    })
}

fn recognizer() -> &'static Mutex<Box<dyn Recognizer>> {
    static REC: OnceLock<Mutex<Box<dyn Recognizer>>> = OnceLock::new();
    REC.get_or_init(|| Mutex::new(recognizer::default_recognizer()))
}

static HWND_RAW: AtomicIsize = AtomicIsize::new(0);

fn hwnd() -> HWND {
    HWND(HWND_RAW.load(Ordering::SeqCst) as *mut core::ffi::c_void)
}

fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(std::iter::once(0)).collect()
}

fn copy_wide<const N: usize>(dst: &mut [u16; N], s: &str) {
    let encoded: Vec<u16> = s.encode_utf16().take(N - 1).collect();
    dst[..encoded.len()].copy_from_slice(&encoded);
    dst[encoded.len()] = 0;
}

fn tray_data() -> NOTIFYICONDATAW {
    NOTIFYICONDATAW {
        cbSize: std::mem::size_of::<NOTIFYICONDATAW>() as u32,
        hWnd: hwnd(),
        uID: 1,
        ..Default::default()
    }
}

fn set_tooltip(text: &str, listening: bool) {
    unsafe {
        let mut data = tray_data();
        data.uFlags = NIF_TIP | NIF_ICON;
        copy_wide(&mut data.szTip, text);
        let icon_id = if listening { IDI_EXCLAMATION } else { IDI_APPLICATION };
        if let Ok(icon) = LoadIconW(None, icon_id) {
            data.hIcon = icon;
        }
        let _ = Shell_NotifyIconW(NIM_MODIFY, &data);
    }
}

fn balloon(title: &str, text: &str) {
    unsafe {
        let mut data = tray_data();
        data.uFlags = NIF_INFO;
        copy_wide(&mut data.szInfoTitle, title);
        copy_wide(&mut data.szInfo, text);
        data.dwInfoFlags = NIIF_INFO;
        let _ = Shell_NotifyIconW(NIM_MODIFY, &data);
    }
}

fn idle_tooltip() -> String {
    let s = state().lock().unwrap();
    format!(
        "KothaType {} — by surjolive\nCtrl+Alt+Space: Bolun / Speak ({})",
        crate::VERSION,
        s.language.label()
    )
}

fn beep() {
    let enabled = state().lock().unwrap().settings.sound_feedback;
    if enabled {
        unsafe {
            let _ = MessageBeep(MB_ICONASTERISK);
        }
    }
}

// --- Clipboard + insertion -------------------------------------------------

fn get_clipboard_text() -> Option<String> {
    unsafe {
        if OpenClipboard(None).is_err() {
            return None;
        }
        let result = (|| {
            let handle = GetClipboardData(CF_UNICODETEXT).ok()?;
            let ptr = GlobalLock(windows::Win32::Foundation::HGLOBAL(handle.0)) as *const u16;
            if ptr.is_null() {
                return None;
            }
            let mut len = 0usize;
            while *ptr.add(len) != 0 {
                len += 1;
            }
            let slice = std::slice::from_raw_parts(ptr, len);
            let text = String::from_utf16_lossy(slice);
            let _ = GlobalUnlock(windows::Win32::Foundation::HGLOBAL(handle.0));
            Some(text)
        })();
        let _ = CloseClipboard();
        result
    }
}

fn set_clipboard_text(text: &str) -> bool {
    unsafe {
        if OpenClipboard(None).is_err() {
            return false;
        }
        let ok = (|| {
            let _ = EmptyClipboard();
            let encoded = wide(text);
            let bytes = encoded.len() * 2;
            let mem = GlobalAlloc(GMEM_MOVEABLE, bytes).ok()?;
            let ptr = GlobalLock(mem) as *mut u16;
            if ptr.is_null() {
                return None;
            }
            std::ptr::copy_nonoverlapping(encoded.as_ptr(), ptr, encoded.len());
            let _ = GlobalUnlock(mem);
            SetClipboardData(
                CF_UNICODETEXT,
                windows::Win32::Foundation::HANDLE(mem.0),
            )
            .ok()?;
            Some(())
        })()
        .is_some();
        let _ = CloseClipboard();
        ok
    }
}

fn send_key(vk: VIRTUAL_KEY, up: bool) {
    let input = INPUT {
        r#type: INPUT_KEYBOARD,
        Anonymous: INPUT_0 {
            ki: KEYBDINPUT {
                wVk: vk,
                wScan: 0,
                dwFlags: if up { KEYEVENTF_KEYUP } else { Default::default() },
                time: 0,
                dwExtraInfo: 0,
            },
        },
    };
    unsafe {
        SendInput(&[input], std::mem::size_of::<INPUT>() as i32);
    }
}

fn press_ctrl_v() {
    send_key(VK_CONTROL, false);
    send_key(VK_V, false);
    send_key(VK_V, true);
    send_key(VK_CONTROL, true);
}

/// Insert text into the focused field via clipboard paste, restoring
/// the previous clipboard afterwards (reliable for Bangla/Unicode).
fn insert_text(text: &str) {
    let previous = get_clipboard_text();
    if set_clipboard_text(text) {
        std::thread::sleep(std::time::Duration::from_millis(40));
        press_ctrl_v();
        std::thread::sleep(std::time::Duration::from_millis(120));
        if let Some(prev) = previous {
            set_clipboard_text(&prev);
        }
    }
}

fn delete_last_inserted() {
    let last = state().lock().unwrap().last_inserted.clone();
    if last.is_empty() {
        balloon("KothaType", "Mochar moto kichu nei");
        return;
    }
    // +1 for the trailing space added when it was inserted.
    for _ in 0..(last.chars().count() + 1) {
        send_key(VK_BACK, false);
        send_key(VK_BACK, true);
    }
    state().lock().unwrap().last_inserted.clear();
}

fn copy_last() {
    let text = {
        let s = state().lock().unwrap();
        if s.last_inserted.is_empty() && s.settings.history_enabled {
            s.history.last()
        } else {
            s.last_inserted.clone()
        }
    };
    if text.is_empty() {
        balloon("KothaType", "Copy korar moto kichu nei");
    } else if set_clipboard_text(&text) {
        balloon("KothaType", &format!("📋 Copy hoyeche: {}", text));
    }
}

// --- Dictation -------------------------------------------------------------

fn toggle_dictation() {
    let (listening, stop_flag) = {
        let s = state().lock().unwrap();
        (s.listening, s.stop_flag.clone())
    };
    if listening {
        stop_flag.store(true, Ordering::SeqCst);
        return;
    }
    std::thread::spawn(dictate_once);
}

fn dictate_once() {
    let stop_flag = {
        let mut s = state().lock().unwrap();
        if s.listening {
            return;
        }
        s.listening = true;
        s.stop_flag.store(false, Ordering::SeqCst);
        s.stop_flag.clone()
    };
    beep();
    set_tooltip("🔴 Shunchi… Listening… (Ctrl+Alt+Space: Thamun)", true);

    let finish = |status: &str| {
        state().lock().unwrap().listening = false;
        set_tooltip(&idle_tooltip(), false);
        if !status.is_empty() {
            balloon("KothaType", status);
        }
        beep();
    };

    // First run: download the whisper model with progress in tooltip.
    if !recognizer::model_ready() {
        set_tooltip("⬇ Speech model download hocche… 0%", true);
        let progress = |pct: u32| {
            set_tooltip(&format!("⬇ Speech model download hocche… {}%", pct), true);
        };
        if let Err(e) = recognizer::ensure_model(&progress) {
            finish(&e);
            return;
        }
        set_tooltip("🔴 Shunchi… Listening…", true);
    }

    let samples = match audio::record::record_phrase(&stop_flag) {
        Ok(s) => s,
        Err(e) => {
            finish(&e);
            return;
        }
    };
    if !audio::has_speech(&samples) {
        finish("Kichu shona jayni, abar chesta korun");
        return;
    }
    set_tooltip("⏳ Lekha hocche… Transcribing…", true);
    let (mode, settings, translate_mode) = {
        let s = state().lock().unwrap();
        (s.language, s.settings.clone(), s.translate)
    };
    let raw = {
        let mut rec = recognizer().lock().unwrap();
        rec.transcribe(&samples, mode)
    };
    let raw = match raw {
        Ok(t) => t,
        Err(e) => {
            finish(&e);
            return;
        }
    };
    match process_utterance(&raw, &settings, translate_mode, &maybe_translate) {
        Action::Insert(text) => {
            insert_text(&format!("{} ", text));
            {
                let mut s = state().lock().unwrap();
                s.last_inserted = text.clone();
                if s.settings.history_enabled {
                    s.history.add(&text);
                }
            }
            finish("");
        }
        Action::Command(command) => {
            handle_command(command);
            finish("");
        }
        Action::OpenApp(app) => {
            match crate::launcher::launch::launch_app_by_voice(&app) {
                Some(label) => finish(&format!("🚀 {} khola hoyeche", label)),
                None => finish(&format!("'{}' app-ta pawa jayni", app)),
            }
        }
        Action::Nothing(message) => finish(&message),
    }
}

fn handle_command(command: VoiceCommand) {
    match command {
        VoiceCommand::DeleteLast => delete_last_inserted(),
        VoiceCommand::CopyLast => copy_last(),
        VoiceCommand::NewLine => insert_text("\n"),
        VoiceCommand::NewParagraph => insert_text("\n\n"),
        VoiceCommand::TranslateOn => {
            let mut s = state().lock().unwrap();
            if s.translate == TranslateMode::Off {
                s.translate = TranslateMode::Auto;
                s.settings.translator_default = s.translate.value().to_string();
                let settings = s.settings.clone();
                s.store.save(&settings);
            }
            balloon("KothaType", &format!("🌐 Translator chalu: {}", s.translate.label()));
        }
        VoiceCommand::TranslateOff => {
            let mut s = state().lock().unwrap();
            s.translate = TranslateMode::Off;
            s.settings.translator_default = "off".to_string();
            let settings = s.settings.clone();
            s.store.save(&settings);
            balloon("KothaType", "🌐 Translator bondho — ja bolben, hubohu tai lekha hobe");
        }
    }
}

// --- Updates ---------------------------------------------------------------

fn check_update(manual: bool) {
    std::thread::spawn(move || match updater::check_for_update(updater::VERSION) {
        UpdateCheck::Update(info) => {
            balloon(
                "KothaType update",
                &format!("⬇ Notun update v{} download hocche…", info.version),
            );
            let dir = std::env::temp_dir().join("kothatype-update");
            match updater::download_update(&info, &dir) {
                Ok(path) => {
                    let mut s = state().lock().unwrap();
                    s.downloaded_update = Some(path);
                    s.update_version = info.version.clone();
                    balloon(
                        "KothaType update",
                        &format!(
                            "⬇ Update v{} download hoye geche. Tray menu theke install korun, ba Quit korlei install hobe.",
                            info.version
                        ),
                    );
                }
                Err(e) => balloon("KothaType update", &format!("Update download failed: {}", e)),
            }
        }
        UpdateCheck::Current => {
            if manual {
                balloon(
                    "KothaType update",
                    &format!("Sobshesh version-i ache (v{}).", updater::VERSION),
                );
            }
        }
        UpdateCheck::NoRelease => {
            if manual {
                balloon("KothaType update", "Ekhono kono release prokash hoyni.");
            }
        }
        UpdateCheck::Error(e) => {
            if manual {
                balloon("KothaType update", &e);
            }
        }
    });
}

fn install_downloaded_update() {
    let path = state().lock().unwrap().downloaded_update.clone();
    if let Some(path) = path {
        if updater::schedule_self_replace(&path).is_some() {
            quit();
        } else {
            balloon(
                "KothaType update",
                "Dev build-e update install hoy na; official EXE bebohar korun.",
            );
        }
    }
}

fn quit() {
    // Downloaded update installs automatically on quit (Python parity).
    let path = state().lock().unwrap().downloaded_update.clone();
    if let Some(path) = path {
        let _ = updater::schedule_self_replace(&path);
    }
    unsafe {
        let data = tray_data();
        let _ = Shell_NotifyIconW(NIM_DELETE, &data);
        PostQuitMessage(0);
    }
}

// --- Tray menu -------------------------------------------------------------

unsafe fn append(menu: windows::Win32::UI::WindowsAndMessaging::HMENU, flags: u32, id: usize, label: &str) {
    let text = wide(label);
    let _ = AppendMenuW(
        menu,
        windows::Win32::UI::WindowsAndMessaging::MENU_ITEM_FLAGS(flags),
        id,
        PCWSTR(text.as_ptr()),
    );
}

fn show_menu() {
    unsafe {
        let menu = match CreatePopupMenu() {
            Ok(m) => m,
            Err(_) => return,
        };
        let (listening, language, translate, settings, has_update, update_version) = {
            let s = state().lock().unwrap();
            (
                s.listening,
                s.language,
                s.translate,
                s.settings.clone(),
                s.downloaded_update.is_some(),
                s.update_version.clone(),
            )
        };
        append(
            menu,
            MF_STRING.0,
            ID_DICTATE,
            if listening {
                "⏹ Thamun / Stop dictation"
            } else {
                "🎤 Bolun / Start dictation (Ctrl+Alt+Space)"
            },
        );
        append(menu, MF_STRING.0, ID_COPY_LAST, "📋 Sheshta copy / Copy last (Ctrl+Alt+C)");
        append(menu, MF_SEPARATOR.0, 0, "");

        if let Ok(sub) = CreatePopupMenu() {
            for (id, mode) in [
                (ID_LANG_BN, LanguageMode::Bangla),
                (ID_LANG_EN, LanguageMode::English),
                (ID_LANG_HI, LanguageMode::Hindi),
                (ID_LANG_AUTO, LanguageMode::Auto),
            ] {
                let flags = MF_STRING.0 | if language == mode { MF_CHECKED.0 } else { 0 };
                append(sub, flags, id, mode.label());
            }
            append(menu, MF_POPUP.0, sub.0 as usize, "Bhasha / Language");
        }
        if let Ok(sub) = CreatePopupMenu() {
            for (id, mode) in [
                (ID_TR_OFF, TranslateMode::Off),
                (ID_TR_BN_EN, TranslateMode::BnToEn),
                (ID_TR_EN_BN, TranslateMode::EnToBn),
                (ID_TR_AUTO, TranslateMode::Auto),
            ] {
                let flags = MF_STRING.0 | if translate == mode { MF_CHECKED.0 } else { 0 };
                append(sub, flags, id, mode.label());
            }
            append(menu, MF_POPUP.0, sub.0 as usize, "🌐 Translator (alada mode)");
        }
        if let Ok(sub) = CreatePopupMenu() {
            let check = |on: bool| MF_STRING.0 | if on { MF_CHECKED.0 } else { 0 };
            append(sub, check(settings.auto_update), ID_SET_AUTO_UPDATE, "Auto-update check");
            append(sub, check(settings.history_enabled), ID_SET_HISTORY, "History rakhun / Keep history");
            append(sub, check(settings.spoken_punctuation), ID_SET_PUNCT, "Spoken punctuation (koma, dari)");
            append(sub, check(settings.auto_capitalization), ID_SET_CAPS, "Auto-capitalization");
            append(sub, check(settings.start_hidden), ID_SET_START_HIDDEN, "Start hidden in tray");
            append(sub, check(settings.sound_feedback), ID_SET_SOUND, "Sound feedback / shobdo");
            append(
                sub,
                MF_STRING.0,
                ID_SET_THEME,
                &format!("Theme: {} (bodlate chap din)", settings.theme),
            );
            append(sub, MF_SEPARATOR.0, 0, "");
            append(sub, MF_STRING.0, ID_CLEAR_HISTORY, "🗑 History muchun / Clear history");
            append(menu, MF_POPUP.0, sub.0 as usize, "⚙ Settings / Settings");
        }
        append(menu, MF_SEPARATOR.0, 0, "");
        append(menu, MF_STRING.0, ID_UPDATE_CHECK, "🔄 Update check");
        if has_update {
            append(
                menu,
                MF_STRING.0,
                ID_UPDATE_INSTALL,
                &format!("⬇ Update install koro (v{})", update_version),
            );
        }
        append(menu, MF_STRING.0, ID_ABOUT, "ℹ About — Developer: surjolive");
        append(menu, MF_STRING.0, ID_QUIT, "Quit / Bondho korun");

        let mut point = POINT::default();
        let _ = GetCursorPos(&mut point);
        let _ = SetForegroundWindow(hwnd());
        let _ = TrackPopupMenu(
            menu,
            TPM_RIGHTBUTTON | TPM_LEFTALIGN | TPM_BOTTOMALIGN,
            point.x,
            point.y,
            0,
            hwnd(),
            None,
        );
        let _ = PostMessageW(hwnd(), WM_NULL, WPARAM(0), LPARAM(0));
        let _ = DestroyMenu(menu);
    }
}

fn save_settings() {
    let s = state().lock().unwrap();
    s.store.save(&s.settings);
}

fn handle_menu_command(id: usize) {
    match id {
        ID_DICTATE => toggle_dictation(),
        ID_COPY_LAST => copy_last(),
        ID_LANG_BN | ID_LANG_EN | ID_LANG_HI | ID_LANG_AUTO => {
            let mode = match id {
                ID_LANG_BN => LanguageMode::Bangla,
                ID_LANG_EN => LanguageMode::English,
                ID_LANG_HI => LanguageMode::Hindi,
                _ => LanguageMode::Auto,
            };
            {
                let mut s = state().lock().unwrap();
                s.language = mode;
                s.settings.default_language = mode.value().to_string();
            }
            save_settings();
            set_tooltip(&idle_tooltip(), false);
        }
        ID_TR_OFF | ID_TR_BN_EN | ID_TR_EN_BN | ID_TR_AUTO => {
            let mode = match id {
                ID_TR_BN_EN => TranslateMode::BnToEn,
                ID_TR_EN_BN => TranslateMode::EnToBn,
                ID_TR_AUTO => TranslateMode::Auto,
                _ => TranslateMode::Off,
            };
            {
                let mut s = state().lock().unwrap();
                s.translate = mode;
                s.settings.translator_default = mode.value().to_string();
            }
            save_settings();
            balloon("KothaType", mode.label());
        }
        ID_SET_AUTO_UPDATE => {
            let on = {
                let mut s = state().lock().unwrap();
                s.settings.auto_update = !s.settings.auto_update;
                s.settings.auto_update
            };
            save_settings();
            if on {
                check_update(false);
            }
        }
        ID_SET_HISTORY => {
            {
                let mut s = state().lock().unwrap();
                s.settings.history_enabled = !s.settings.history_enabled;
                if !s.settings.history_enabled {
                    s.last_inserted.clear();
                }
            }
            save_settings();
        }
        ID_SET_PUNCT => {
            state().lock().unwrap().settings.spoken_punctuation ^= true;
            save_settings();
        }
        ID_SET_CAPS => {
            state().lock().unwrap().settings.auto_capitalization ^= true;
            save_settings();
        }
        ID_SET_START_HIDDEN => {
            state().lock().unwrap().settings.start_hidden ^= true;
            save_settings();
        }
        ID_SET_SOUND => {
            state().lock().unwrap().settings.sound_feedback ^= true;
            save_settings();
        }
        ID_SET_THEME => {
            {
                let mut s = state().lock().unwrap();
                s.settings.theme = if s.settings.theme == "dark" {
                    "light".to_string()
                } else {
                    "dark".to_string()
                };
            }
            save_settings();
        }
        ID_CLEAR_HISTORY => {
            let s = state().lock().unwrap();
            s.history.clear();
            drop(s);
            state().lock().unwrap().last_inserted.clear();
            balloon("KothaType", "🗑 History muche fela hoyeche");
        }
        ID_UPDATE_CHECK => check_update(true),
        ID_UPDATE_INSTALL => install_downloaded_update(),
        ID_ABOUT => balloon(
            "KothaType",
            &format!(
                "KothaType {} (Rust) — Kotha bollei type hobe\nDeveloper: {}\nCtrl+Alt+Space: Bolun, Ctrl+Alt+C: Sheshta copy",
                crate::VERSION,
                crate::DEVELOPER
            ),
        ),
        ID_QUIT => quit(),
        _ => {}
    }
}

extern "system" fn wnd_proc(hwnd: HWND, msg: u32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    unsafe {
        match msg {
            WM_TRAY => {
                let event = lparam.0 as u32;
                if event == WM_RBUTTONUP {
                    show_menu();
                } else if event == WM_LBUTTONDBLCLK {
                    toggle_dictation();
                }
                LRESULT(0)
            }
            WM_HOTKEY => {
                match wparam.0 as i32 {
                    HOTKEY_DICTATE => toggle_dictation(),
                    HOTKEY_COPY => copy_last(),
                    _ => {}
                }
                LRESULT(0)
            }
            WM_COMMAND => {
                handle_menu_command(wparam.0 & 0xFFFF);
                LRESULT(0)
            }
            WM_DESTROY => {
                PostQuitMessage(0);
                LRESULT(0)
            }
            _ => DefWindowProcW(hwnd, msg, wparam, lparam),
        }
    }
}

pub fn run() {
    unsafe {
        // Single instance.
        let mutex_name = wide("KothaTypeRustSingleInstance");
        let _mutex = CreateMutexW(None, true, PCWSTR(mutex_name.as_ptr()));
        if windows::Win32::Foundation::GetLastError()
            == windows::Win32::Foundation::ERROR_ALREADY_EXISTS
        {
            return;
        }

        let instance: HINSTANCE = GetModuleHandleW(None)
            .map(|m| HINSTANCE(m.0))
            .unwrap_or_default();
        let class_name = w!("KothaTypeRustTray");
        let class = WNDCLASSW {
            lpfnWndProc: Some(wnd_proc),
            hInstance: instance,
            lpszClassName: class_name,
            ..Default::default()
        };
        RegisterClassW(&class);
        let window = CreateWindowExW(
            WINDOW_EX_STYLE(0),
            class_name,
            w!("KothaType"),
            WS_POPUP,
            0,
            0,
            0,
            0,
            None,
            None,
            instance,
            None,
        )
        .expect("KothaType: failed to create tray window");
        HWND_RAW.store(window.0 as isize, Ordering::SeqCst);

        let mut data = tray_data();
        data.uFlags = NIF_ICON | NIF_MESSAGE | NIF_TIP;
        data.uCallbackMessage = WM_TRAY;
        if let Ok(icon) = LoadIconW(None, IDI_APPLICATION) {
            data.hIcon = icon;
        }
        copy_wide(&mut data.szTip, &idle_tooltip());
        let _ = Shell_NotifyIconW(NIM_ADD, &data);

        let mods = MOD_CONTROL | MOD_ALT | MOD_NOREPEAT;
        let _ = RegisterHotKey(window, HOTKEY_DICTATE, mods, VK_SPACE.0 as u32);
        let _ = RegisterHotKey(window, HOTKEY_COPY, mods, VK_C.0 as u32);

        let show = std::env::args().any(|a| a == "--show")
            || !state().lock().unwrap().settings.start_hidden;
        if show {
            balloon(
                "KothaType — by surjolive",
                "Tray-te achi. Ctrl+Alt+Space chepe bolun, lekha hoye jabe. Right-click tray icon: Settings.",
            );
        }
        if state().lock().unwrap().settings.auto_update {
            check_update(false);
        }

        let mut msg = MSG::default();
        while GetMessageW(&mut msg, None, 0, 0).as_bool() {
            let _ = TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }
    }
}
