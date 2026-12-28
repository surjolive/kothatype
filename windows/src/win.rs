//! Windows shell: a proper app window (mirroring the Android
//! MainActivity setup screen) plus a system tray icon. Press the big
//! ON button -- or the rarely used F9 key anywhere -- and KothaType
//! keeps listening, typing everything spoken into the focused text
//! field of whatever app is in front, until OFF/F9 is pressed again.
//! Closing the
//! window (X) only hides it to the tray; Quit lives in the tray menu.
//! All UI labels are Banglish (Latin script), like the user speaks.
//!
//! Developer: SURJO LIVE (https://github.com/surjolive)

use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, AtomicIsize, Ordering};
use std::sync::{Mutex, OnceLock};

use windows::core::{w, PCWSTR};
use windows::Win32::Foundation::{COLORREF, HINSTANCE, HWND, LPARAM, LRESULT, POINT, WPARAM};
use windows::Win32::Graphics::Gdi::{
    CreateFontW, CreateSolidBrush, InvalidateRect, SetBkMode, SetTextColor, HBRUSH, HDC, HFONT,
    TRANSPARENT,
};
use windows::Win32::System::DataExchange::{
    CloseClipboard, EmptyClipboard, GetClipboardData, OpenClipboard, SetClipboardData,
};
use windows::Win32::System::Diagnostics::Debug::MessageBeep;
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::System::Memory::{GlobalAlloc, GlobalLock, GlobalUnlock, GMEM_MOVEABLE};
use windows::Win32::System::Threading::CreateMutexW;
use windows::Win32::UI::Input::KeyboardAndMouse::{
    EnableWindow, RegisterHotKey, SendInput, UnregisterHotKey, HOT_KEY_MODIFIERS, INPUT, INPUT_0,
    INPUT_KEYBOARD, KEYBDINPUT, KEYEVENTF_KEYUP, MOD_NOREPEAT, VIRTUAL_KEY, VK_BACK, VK_CONTROL,
    VK_F9, VK_V,
};
use windows::Win32::UI::Shell::{
    Shell_NotifyIconW, NIF_ICON, NIF_INFO, NIF_MESSAGE, NIF_TIP, NIIF_INFO, NIM_ADD, NIM_DELETE,
    NIM_MODIFY, NOTIFYICONDATAW,
};
use windows::Win32::UI::WindowsAndMessaging::{
    AppendMenuW, BringWindowToTop, CreatePopupMenu, CreateWindowExW, DefWindowProcW, DestroyMenu,
    DispatchMessageW, GetCursorPos, GetDlgCtrlID, GetDlgItem, GetMessageW, LoadCursorW, LoadIconW,
    PostMessageW, PostQuitMessage, RegisterClassW, SendMessageW, SetForegroundWindow,
    SetWindowTextW, ShowWindow, TrackPopupMenu, TranslateMessage, BM_GETCHECK, BM_SETCHECK,
    BS_AUTOCHECKBOX, CW_USEDEFAULT, HMENU, IDC_ARROW, IDI_APPLICATION, IDI_EXCLAMATION,
    LB_ADDSTRING, LB_RESETCONTENT, MB_ICONASTERISK, MF_SEPARATOR, MF_STRING, MSG, SW_HIDE, SW_SHOW,
    HICON, TPM_BOTTOMALIGN, TPM_LEFTALIGN, TPM_RIGHTBUTTON, WINDOW_EX_STYLE, WINDOW_STYLE,
    WM_APP,
    WM_CLOSE, WM_COMMAND, WM_CTLCOLORSTATIC, WM_DESTROY, WM_HOTKEY, WM_LBUTTONDBLCLK, WM_LBUTTONUP,
    WM_NULL,
    WM_RBUTTONUP, WM_SETFONT, WNDCLASSW, WS_BORDER, WS_CHILD, WS_MAXIMIZEBOX, WS_OVERLAPPEDWINDOW,
    WS_TABSTOP, WS_THICKFRAME, WS_VISIBLE, WS_VSCROLL,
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
/// Posted by worker threads (dictation / voice test / updater) after
/// they change state; the UI thread re-reads state and repaints.
const WM_REFRESH: u32 = WM_APP + 2;
const CF_UNICODETEXT: u32 = 13;
/// Global F9 toggle hotkey id (RegisterHotKey / WM_HOTKEY wParam).
const HOTKEY_ID_F9: i32 = 1;

// Command IDs, shared by window controls and the tray menu.
const ID_DICTATE: usize = 100; // big ON/OFF button + tray toggle
const ID_COPY_LAST: usize = 101;
const ID_SET_AUTO_UPDATE: usize = 130;
const ID_SET_HISTORY: usize = 131;
const ID_SET_PUNCT: usize = 132;
const ID_SET_CAPS: usize = 133;
const ID_SET_SOUND: usize = 135;
const ID_CLEAR_HISTORY: usize = 137;
const ID_UPDATE_CHECK: usize = 140;
const ID_UPDATE_INSTALL: usize = 141;
const ID_QUIT: usize = 151;
const ID_OPEN_WINDOW: usize = 160;
const ID_VOICE_TEST: usize = 161;
const ID_LANG_CYCLE: usize = 162;
const ID_TR_CYCLE: usize = 163;

// Static / list control IDs (for text + colour updates).
const IDC_TITLE: usize = 200;
const IDC_SUBTITLE: usize = 201;
const IDC_STATUS: usize = 202;
const IDC_SETUP_HDR: usize = 203;
const IDC_STEP_MIC: usize = 204;
const IDC_STEP_MODEL: usize = 205;
const IDC_STEP_TRAY: usize = 206;
const IDC_SETTINGS_HDR: usize = 207;
const IDC_HISTORY_HDR: usize = 208;
const IDC_HISTORY_LIST: usize = 209;
const IDC_FOOTER: usize = 210;
const IDC_HINT: usize = 211;

// Phone setup colours (MainActivity styleStep): green / red.
const GREEN: COLORREF = COLORREF(46 | (160 << 8) | (67 << 16));
const RED: COLORREF = COLORREF(207 | (34 << 8) | (46 << 16));
const DARK: COLORREF = COLORREF(24 | (28 << 8) | (36 << 16));
const MUTED: COLORREF = COLORREF(90 | (98 << 8) | (110 << 16));

struct AppState {
    settings: Settings,
    store: SettingsStore,
    history: HistoryStore,
    language: LanguageMode,
    translate: TranslateMode,
    /// ON pressed: the continuous dictation loop is running.
    listening: bool,
    /// One-shot voice test is recording/transcribing.
    testing: bool,
    /// ON pressed again while the loop was still stopping.
    pending_start: bool,
    stop_flag: std::sync::Arc<AtomicBool>,
    last_inserted: String,
    downloaded_update: Option<PathBuf>,
    update_version: String,
    /// Status line text (written by worker threads, read by UI).
    status: String,
    /// Last voice-test result, shown at the top of the history list.
    test_result: String,
    mic_ok: bool,
    model_ok: bool,
    hint_shown: bool,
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
            testing: false,
            pending_start: false,
            stop_flag: std::sync::Arc::new(AtomicBool::new(false)),
            last_inserted: last,
            downloaded_update: None,
            update_version: String::new(),
            status: "OFF ache. ON chap diye bolun, lekha hoye jabe.".to_string(),
            test_result: String::new(),
            mic_ok: false,
            model_ok: false,
            hint_shown: false,
        })
    })
}

fn recognizer() -> &'static Mutex<Box<dyn Recognizer>> {
    static REC: OnceLock<Mutex<Box<dyn Recognizer>>> = OnceLock::new();
    REC.get_or_init(|| Mutex::new(recognizer::default_recognizer()))
}

static HWND_RAW: AtomicIsize = AtomicIsize::new(0);
static INSTANCE_RAW: AtomicIsize = AtomicIsize::new(0);
static BG_BRUSH: AtomicIsize = AtomicIsize::new(0);
static FONT_TITLE: AtomicIsize = AtomicIsize::new(0);
static FONT_BIG: AtomicIsize = AtomicIsize::new(0);
static FONT_BOLD: AtomicIsize = AtomicIsize::new(0);
static FONT_NORMAL: AtomicIsize = AtomicIsize::new(0);
static FONT_SMALL: AtomicIsize = AtomicIsize::new(0);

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

fn truncate(s: &str, max_chars: usize) -> String {
    if s.chars().count() <= max_chars {
        s.to_string()
    } else {
        let cut: String = s.chars().take(max_chars).collect();
        format!("{}...", cut.trim_end())
    }
}

/// Latin-script labels for the UI (text.rs labels use Bangla script).
fn language_label(mode: LanguageMode) -> &'static str {
    match mode {
        LanguageMode::Bangla => "Bangla",
        LanguageMode::English => "English",
        LanguageMode::Hindi => "Hindi",
        LanguageMode::Auto => "Auto (Bangla+English)",
    }
}

fn translate_label(mode: TranslateMode) -> &'static str {
    match mode {
        TranslateMode::Off => "Off",
        TranslateMode::BnToEn => "Bangla -> English",
        TranslateMode::EnToBn => "English -> Bangla",
        TranslateMode::Auto => "Auto (Bangla/English)",
    }
}

/// Set the status line from any thread and ask the UI to repaint.
fn set_status(text: &str) {
    state().lock().unwrap().status = text.to_string();
    post_refresh();
}

fn post_refresh() {
    let window = hwnd();
    if !window.0.is_null() {
        unsafe {
            let _ = PostMessageW(window, WM_REFRESH, WPARAM(0), LPARAM(0));
        }
    }
}

fn tray_data() -> NOTIFYICONDATAW {
    NOTIFYICONDATAW {
        cbSize: std::mem::size_of::<NOTIFYICONDATAW>() as u32,
        hWnd: hwnd(),
        uID: 1,
        ..Default::default()
    }
}

/// The icon embedded in the EXE by winresource (resource 1), so the
/// window and tray show the KothaType logo; generic icon as fallback.
fn app_icon() -> HICON {
    unsafe {
        let instance = HINSTANCE(INSTANCE_RAW.load(Ordering::SeqCst) as *mut core::ffi::c_void);
        LoadIconW(instance, PCWSTR(1usize as *const u16))
            .or_else(|_| LoadIconW(None, IDI_APPLICATION))
            .unwrap_or_default()
    }
}

fn set_tooltip(text: &str, listening: bool) {
    unsafe {
        let mut data = tray_data();
        data.uFlags = NIF_TIP | NIF_ICON;
        copy_wide(&mut data.szTip, &truncate(text, 120));
        data.hIcon = if listening {
            LoadIconW(None, IDI_EXCLAMATION).unwrap_or_else(|_| app_icon())
        } else {
            app_icon()
        };
        let _ = Shell_NotifyIconW(NIM_MODIFY, &data);
    }
}

fn balloon(title: &str, text: &str) {
    unsafe {
        let mut data = tray_data();
        data.uFlags = NIF_INFO;
        copy_wide(&mut data.szInfoTitle, title);
        copy_wide(&mut data.szInfo, &truncate(text, 200));
        data.dwInfoFlags = NIIF_INFO;
        let _ = Shell_NotifyIconW(NIM_MODIFY, &data);
    }
}

fn beep() {
    let enabled = state().lock().unwrap().settings.sound_feedback;
    if enabled {
        unsafe {
            let _ = MessageBeep(MB_ICONASTERISK);
        }
    }
}

/// Honest setup checks, mirroring the phone's tick/cross rows.
fn microphone_available() -> bool {
    use cpal::traits::HostTrait;
    cpal::default_host().default_input_device().is_some()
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
        set_status("Mochar moto kichu nei");
        balloon("KothaType", "Mochar moto kichu nei");
        return;
    }
    // +1 for the trailing space added when it was inserted.
    for _ in 0..(last.chars().count() + 1) {
        send_key(VK_BACK, false);
        send_key(VK_BACK, true);
    }
    state().lock().unwrap().last_inserted.clear();
    set_status("Shesh lekha muche fela hoyeche");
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
        set_status("Copy korar moto kichu nei");
        balloon("KothaType", "Copy korar moto kichu nei");
    } else if set_clipboard_text(&text) {
        set_status(&format!("Copy hoyeche: {}", truncate(&text, 60)));
        balloon("KothaType", &format!("Copy hoyeche: {}", truncate(&text, 120)));
    }
}

// --- Dictation: ON = listen + type in a loop, OFF = stop -------------------

fn toggle_dictation() {
    let (listening, testing, stop_flag) = {
        let s = state().lock().unwrap();
        (s.listening, s.testing, s.stop_flag.clone())
    };
    if testing {
        set_status("Voice test cholche, age ota shesh hote din");
        return;
    }
    if listening {
        if stop_flag.load(Ordering::SeqCst) {
            // Already stopping; ON pressed again -> restart when done.
            state().lock().unwrap().pending_start = true;
            set_status("Abar chalu hocche...");
        } else {
            stop_flag.store(true, Ordering::SeqCst);
            set_status("OFF hocche...");
        }
        return;
    }
    std::thread::spawn(dictate_loop);
}

/// Make sure the whisper model is on disk, reporting download progress
/// in the status line. Err carries a user-facing message.
fn ensure_model_with_status() -> Result<(), String> {
    if recognizer::model_ready() {
        return Ok(());
    }
    set_status("Speech model download hocche... 0% (~466 MB, prothombar internet lagbe)");
    let progress = |pct: u32| {
        set_status(&format!(
            "Speech model download hocche... {}% (~466 MB, prothombar internet lagbe)",
            pct
        ));
    };
    recognizer::ensure_model(&progress)?;
    Ok(())
}

fn dictate_loop() {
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
    set_status("ON ache, shunchi... jekono text field-e click kore bolun");

    if let Err(e) = ensure_model_with_status() {
        set_status(&e);
        balloon("KothaType", &e);
        finish_dictation();
        return;
    }

    // Keep listening phrase after phrase until OFF. Silence just
    // loops around quietly: no balloons, no error spam.
    while !stop_flag.load(Ordering::SeqCst) {
        set_status("ON ache, shunchi... bolun, lekha hoye jabe");
        let samples = match audio::record::record_phrase(&stop_flag) {
            Ok(s) => s,
            Err(e) => {
                // Mic gone/unusable: stop instead of spinning.
                set_status(&e);
                balloon("KothaType", &e);
                break;
            }
        };
        if !audio::has_speech(&samples) {
            continue; // silence (or OFF during silence): keep waiting
        }
        set_status("Lekha hocche... (transcribing)");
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
                set_status(&e);
                balloon("KothaType", &e);
                break;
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
                set_status(&format!("Lekha hoyeche: {}", truncate(&text, 60)));
            }
            Action::Command(command) => handle_voice_command(command),
            Action::OpenApp(app) => {
                match crate::launcher::launch::launch_app_by_voice(&app) {
                    Some(label) => {
                        set_status(&format!("{} khola hoyeche", label));
                        balloon("KothaType", &format!("{} khola hoyeche", label));
                    }
                    None => {
                        set_status(&format!("'{}' app-ta pawa jayni", app));
                        balloon("KothaType", &format!("'{}' app-ta pawa jayni", app));
                    }
                }
            }
            Action::Nothing(message) => set_status(&message),
        }
    }
    finish_dictation();
}

fn finish_dictation() {
    let restart = {
        let mut s = state().lock().unwrap();
        s.listening = false;
        let restart = s.pending_start;
        s.pending_start = false;
        if !restart && !s.testing {
            s.status =
                "OFF ache. ON chap diye bolun, lekha hoye jabe.".to_string();
        }
        restart
    };
    beep();
    post_refresh();
    if restart {
        std::thread::spawn(dictate_loop);
    }
}

// --- Voice test: one-shot, shows text, never inserts (phone parity) -------

fn toggle_voice_test() {
    let (listening, testing, stop_flag) = {
        let s = state().lock().unwrap();
        (s.listening, s.testing, s.stop_flag.clone())
    };
    if listening {
        set_status("Age OFF korun, tarpor voice test korun");
        return;
    }
    if testing {
        stop_flag.store(true, Ordering::SeqCst);
        set_status("Voice test thamche...");
        return;
    }
    std::thread::spawn(voice_test_once);
}

fn voice_test_once() {
    let stop_flag = {
        let mut s = state().lock().unwrap();
        if s.testing || s.listening {
            return;
        }
        s.testing = true;
        s.stop_flag.store(false, Ordering::SeqCst);
        s.stop_flag.clone()
    };
    let finish = |message: String| {
        {
            let mut s = state().lock().unwrap();
            s.testing = false;
            s.test_result = message.clone();
            s.status = message;
        }
        beep();
        post_refresh();
    };
    beep();
    set_status("Voice test: shunchi... kichu bolun");
    if let Err(e) = ensure_model_with_status() {
        finish(e);
        return;
    }
    set_status("Voice test: shunchi... kichu bolun");
    let samples = match audio::record::record_phrase(&stop_flag) {
        Ok(s) => s,
        Err(e) => {
            finish(e);
            return;
        }
    };
    if !audio::has_speech(&samples) {
        finish("Voice test: kichu shona jayni, abar chesta korun".to_string());
        return;
    }
    set_status("Voice test: lekha hocche... (transcribing)");
    let mode = state().lock().unwrap().language;
    let raw = {
        let mut rec = recognizer().lock().unwrap();
        rec.transcribe(&samples, mode)
    };
    match raw {
        Ok(text) if !text.trim().is_empty() => {
            finish(format!("Voice kaj korche! Shunechi: \"{}\"", text.trim()));
        }
        Ok(_) => finish("Voice test: kichu shona jayni, abar chesta korun".to_string()),
        Err(e) => finish(e),
    }
}

fn handle_voice_command(command: VoiceCommand) {
    match command {
        VoiceCommand::DeleteLast => delete_last_inserted(),
        VoiceCommand::CopyLast => copy_last(),
        VoiceCommand::NewLine => {
            insert_text("\n");
            set_status("Notun line deya hoyeche");
        }
        VoiceCommand::NewParagraph => {
            insert_text("\n\n");
            set_status("Notun paragraph deya hoyeche");
        }
        VoiceCommand::TranslateOn => {
            let label = {
                let mut s = state().lock().unwrap();
                if s.translate == TranslateMode::Off {
                    s.translate = TranslateMode::Auto;
                    s.settings.translator_default = s.translate.value().to_string();
                    let settings = s.settings.clone();
                    s.store.save(&settings);
                }
                translate_label(s.translate)
            };
            set_status(&format!("Translator chalu: {}", label));
            balloon("KothaType", &format!("Translator chalu: {}", label));
        }
        VoiceCommand::TranslateOff => {
            {
                let mut s = state().lock().unwrap();
                s.translate = TranslateMode::Off;
                s.settings.translator_default = "off".to_string();
                let settings = s.settings.clone();
                s.store.save(&settings);
            }
            set_status("Translator bondho, ja bolben hubohu tai lekha hobe");
            balloon(
                "KothaType",
                "Translator bondho, ja bolben hubohu tai lekha hobe",
            );
        }
    }
    post_refresh();
}

// --- Updates ---------------------------------------------------------------

fn check_update(manual: bool) {
    if manual {
        set_status("Update check hocche...");
    }
    std::thread::spawn(move || match updater::check_for_update(updater::VERSION) {
        UpdateCheck::Update(info) => {
            set_status(&format!("Notun update v{} download hocche...", info.version));
            balloon(
                "KothaType update",
                &format!("Notun update v{} download hocche...", info.version),
            );
            let dir = std::env::temp_dir().join("kothatype-update");
            match updater::download_update(&info, &dir) {
                Ok(path) => {
                    {
                        let mut s = state().lock().unwrap();
                        s.downloaded_update = Some(path);
                        s.update_version = info.version.clone();
                    }
                    set_status(&format!(
                        "Update v{} ready. 'Update install' chap din, ba Quit korlei install hobe.",
                        info.version
                    ));
                    balloon(
                        "KothaType update",
                        &format!(
                            "Update v{} download hoye geche. Window theke install korun, ba Quit korlei install hobe.",
                            info.version
                        ),
                    );
                }
                Err(e) => {
                    set_status(&format!("Update download failed: {}", e));
                    balloon("KothaType update", &format!("Update download failed: {}", e));
                }
            }
        }
        UpdateCheck::Current => {
            if manual {
                set_status(&format!(
                    "Sobshesh version-i ache (v{}).",
                    updater::VERSION
                ));
                balloon(
                    "KothaType update",
                    &format!("Sobshesh version-i ache (v{}).", updater::VERSION),
                );
            }
        }
        UpdateCheck::NoRelease => {
            if manual {
                set_status("Ekhono kono release prokash hoyni.");
                balloon("KothaType update", "Ekhono kono release prokash hoyni.");
            }
        }
        UpdateCheck::Error(e) => {
            if manual {
                set_status(&e);
                balloon("KothaType update", &e);
            }
        }
    });
}

fn install_downloaded_update() {
    let path = state().lock().unwrap().downloaded_update.take();
    match path {
        Some(path) => {
            if updater::schedule_self_replace(&path).is_some() {
                quit();
            } else {
                // Put it back: quit() would still try, but tell the user.
                state().lock().unwrap().downloaded_update = Some(path);
                set_status("Dev build-e update install hoy na; official EXE bebohar korun.");
                balloon(
                    "KothaType update",
                    "Dev build-e update install hoy na; official EXE bebohar korun.",
                );
            }
        }
        None => set_status("Install korar moto update download hoyni, age Update check korun"),
    }
}

fn quit() {
    // Downloaded update installs automatically on quit (phone parity).
    let (path, stop_flag) = {
        let mut s = state().lock().unwrap();
        (s.downloaded_update.take(), s.stop_flag.clone())
    };
    stop_flag.store(true, Ordering::SeqCst);
    if let Some(path) = path {
        let _ = updater::schedule_self_replace(&path);
    }
    unsafe {
        let _ = UnregisterHotKey(hwnd(), HOTKEY_ID_F9);
        let data = tray_data();
        let _ = Shell_NotifyIconW(NIM_DELETE, &data);
        PostQuitMessage(0);
    }
}

// --- Window controls ---------------------------------------------------------

fn font_of(slot: &AtomicIsize) -> isize {
    slot.load(Ordering::SeqCst)
}

unsafe fn add_control(
    class: PCWSTR,
    text: &str,
    style: u32,
    x: i32,
    y: i32,
    width: i32,
    height: i32,
    id: usize,
    font: isize,
) {
    let label = wide(text);
    let instance = HINSTANCE(INSTANCE_RAW.load(Ordering::SeqCst) as *mut core::ffi::c_void);
    if let Ok(child) = CreateWindowExW(
        WINDOW_EX_STYLE(0),
        class,
        PCWSTR(label.as_ptr()),
        WINDOW_STYLE(style),
        x,
        y,
        width,
        height,
        hwnd(),
        HMENU(id as *mut core::ffi::c_void),
        instance,
        None,
    ) {
        SendMessageW(child, WM_SETFONT, WPARAM(font as usize), LPARAM(1));
    }
}

const CHILD: u32 = WS_CHILD.0 | WS_VISIBLE.0;
// SS_LEFT = 0 (not exported by the windows crate); statics wrap text.
const STATIC_STYLE: u32 = CHILD;
const BUTTON_STYLE: u32 = CHILD | WS_TABSTOP.0;
const CHECK_STYLE: u32 = CHILD | WS_TABSTOP.0 | BS_AUTOCHECKBOX as u32;
const LIST_STYLE: u32 = CHILD | WS_BORDER.0 | WS_VSCROLL.0 | 0x0001; // LBS_NOTIFY

/// Layout mirrors the phone MainActivity top-to-bottom: title header,
/// status, setup tick/cross rows, voice test, settings, history,
/// copy/update, developer credit. Fixed size, no scrolling needed.
unsafe fn create_controls() {
    let title = font_of(&FONT_TITLE);
    let big = font_of(&FONT_BIG);
    let bold = font_of(&FONT_BOLD);
    let normal = font_of(&FONT_NORMAL);
    let small = font_of(&FONT_SMALL);
    // Client area is ~524x761 (540x800 window minus caption/borders).
    // Every row below fits inside it with margin: status gets two
    // lines so long messages wrap instead of hiding under the ON
    // button, checkbox columns are wide enough for their labels, and
    // the bottom hint gets three full lines (v1.5.1 clipped all three).
    let (x, w) = (16, 492);
    let (half, x2) = (240, 268);

    add_control(w!("STATIC"), "KothaType", STATIC_STYLE, x, 6, w, 36, IDC_TITLE, title);
    add_control(
        w!("STATIC"),
        "Kotha bollei type hobe, jekono app-er text field-e",
        STATIC_STYLE, x, 46, w, 20, IDC_SUBTITLE, normal,
    );
    add_control(w!("STATIC"), "", STATIC_STYLE, x, 70, w, 40, IDC_STATUS, bold);
    add_control(w!("BUTTON"), "", BUTTON_STYLE, x, 116, w, 48, ID_DICTATE, big);

    add_control(
        w!("STATIC"),
        "Setup (tick = hoye geche, cross = baki ache):",
        STATIC_STYLE, x, 172, w, 20, IDC_SETUP_HDR, bold,
    );
    add_control(w!("STATIC"), "", STATIC_STYLE, x, 196, w, 20, IDC_STEP_MIC, normal);
    add_control(w!("STATIC"), "", STATIC_STYLE, x, 218, w, 20, IDC_STEP_MODEL, normal);
    add_control(w!("STATIC"), "", STATIC_STYLE, x, 240, w, 20, IDC_STEP_TRAY, normal);

    add_control(w!("BUTTON"), "", BUTTON_STYLE, x, 266, w, 34, ID_VOICE_TEST, normal);
    add_control(w!("BUTTON"), "", BUTTON_STYLE, x, 306, w, 34, ID_LANG_CYCLE, normal);
    add_control(w!("BUTTON"), "", BUTTON_STYLE, x, 346, w, 34, ID_TR_CYCLE, normal);

    add_control(w!("STATIC"), "Settings", STATIC_STYLE, x, 388, w, 20, IDC_SETTINGS_HDR, bold);
    add_control(w!("BUTTON"), "Auto-update check", CHECK_STYLE, x, 412, half, 22, ID_SET_AUTO_UPDATE, small);
    add_control(w!("BUTTON"), "History rakhun", CHECK_STYLE, x2, 412, half, 22, ID_SET_HISTORY, small);
    add_control(w!("BUTTON"), "Punctuation (koma, dari)", CHECK_STYLE, x, 436, half, 22, ID_SET_PUNCT, small);
    add_control(w!("BUTTON"), "Auto-capitalization", CHECK_STYLE, x2, 436, half, 22, ID_SET_CAPS, small);
    add_control(w!("BUTTON"), "Sound feedback (shobdo)", CHECK_STYLE, x, 460, half, 22, ID_SET_SOUND, small);

    add_control(
        w!("STATIC"),
        "Shesh lekha / History",
        STATIC_STYLE, x, 490, w, 20, IDC_HISTORY_HDR, bold,
    );
    add_control(w!("LISTBOX"), "", LIST_STYLE, x, 514, w, 66, IDC_HISTORY_LIST, small);
    add_control(w!("BUTTON"), "Sheshta copy / Copy last", BUTTON_STYLE, x, 586, half, 34, ID_COPY_LAST, normal);
    add_control(w!("BUTTON"), "History muchun", BUTTON_STYLE, x2, 586, half, 34, ID_CLEAR_HISTORY, normal);
    add_control(w!("BUTTON"), "Update check", BUTTON_STYLE, x, 626, half, 34, ID_UPDATE_CHECK, normal);
    add_control(w!("BUTTON"), "Update install", BUTTON_STYLE, x2, 626, half, 34, ID_UPDATE_INSTALL, normal);

    add_control(
        w!("STATIC"),
        &format!("Developer: SURJO LIVE  |  Publisher: SURJO LIVE  |  Version {}", crate::VERSION),
        STATIC_STYLE, x, 668, w, 20, IDC_FOOTER, bold,
    );
    add_control(
        w!("STATIC"),
        "F9 chaple ON/OFF. ON kore jekono jaygay click kore bolun. Window X chaple tray-te thakbe, bondho hobe na; tray icon-e click korle abar khulbe.",
        STATIC_STYLE, x, 692, w, 52, IDC_HINT, small,
    );
}

unsafe fn set_control_text(id: usize, text: &str) {
    if let Ok(child) = GetDlgItem(hwnd(), id as i32) {
        let label = wide(text);
        let _ = SetWindowTextW(child, PCWSTR(label.as_ptr()));
    }
}

unsafe fn set_checked(id: usize, on: bool) {
    if let Ok(child) = GetDlgItem(hwnd(), id as i32) {
        SendMessageW(child, BM_SETCHECK, WPARAM(if on { 1 } else { 0 }), LPARAM(0));
    }
}

unsafe fn is_checked(id: usize) -> bool {
    match GetDlgItem(hwnd(), id as i32) {
        Ok(child) => SendMessageW(child, BM_GETCHECK, WPARAM(0), LPARAM(0)).0 != 0,
        Err(_) => false,
    }
}

/// UI thread only: repaint every control from current state.
fn refresh_ui() {
    // Setup checks outside the lock (cpal enumeration + file stat).
    let mic_ok = microphone_available();
    let model_ok = recognizer::model_ready();
    let snap = {
        let mut s = state().lock().unwrap();
        s.mic_ok = mic_ok;
        s.model_ok = model_ok;
        (
            s.status.clone(),
            s.listening,
            s.testing,
            s.language,
            s.translate,
            s.settings.clone(),
            s.test_result.clone(),
            if s.settings.history_enabled {
                s.history.load()
            } else {
                Vec::new()
            },
            s.downloaded_update.is_some(),
            s.update_version.clone(),
        )
    };
    let (status, listening, testing, language, translate, settings, test_result, items, has_update, update_version) = snap;
    unsafe {
        set_control_text(IDC_STATUS, &status);
        set_control_text(
            ID_DICTATE,
            if listening {
                "ON ache, shunchi... OFF korte chap din"
            } else {
                "ON korun, bollei type hobe"
            },
        );
        set_control_text(
            IDC_STEP_MIC,
            if mic_ok {
                "\u{2705} 1. Microphone pawa geche"
            } else {
                "\u{274C} 1. Microphone pawa jayni, mic lagan / permission din"
            },
        );
        set_control_text(
            IDC_STEP_MODEL,
            if model_ok {
                "\u{2705} 2. Speech model ready (offline cholbe)"
            } else {
                "\u{274C} 2. Speech model download hoyni, ON chaple ~466 MB download hobe"
            },
        );
        set_control_text(IDC_STEP_TRAY, "\u{2705} 3. App cholche (tray-teo ache)");
        set_control_text(
            ID_VOICE_TEST,
            if testing {
                "Voice test shunchi... bolun (thamte chap din)"
            } else {
                "Voice test, chap diye bolun (type hobe na)"
            },
        );
        set_control_text(
            ID_LANG_CYCLE,
            &format!("Bhasha: {} (bodlate chap din)", language_label(language)),
        );
        set_control_text(
            ID_TR_CYCLE,
            &format!(
                "Translator: {} (bodlate chap din)",
                translate_label(translate)
            ),
        );
        set_checked(ID_SET_AUTO_UPDATE, settings.auto_update);
        set_checked(ID_SET_HISTORY, settings.history_enabled);
        set_checked(ID_SET_PUNCT, settings.spoken_punctuation);
        set_checked(ID_SET_CAPS, settings.auto_capitalization);
        set_checked(ID_SET_SOUND, settings.sound_feedback);

        if let Ok(list) = GetDlgItem(hwnd(), IDC_HISTORY_LIST as i32) {
            SendMessageW(list, LB_RESETCONTENT, WPARAM(0), LPARAM(0));
            let mut lines: Vec<String> = Vec::new();
            if !test_result.is_empty() {
                lines.push(format!("Voice test: {}", test_result));
            }
            for item in &items {
                lines.push(format!("\u{2022} {}", item.text));
            }
            if lines.is_empty() {
                lines.push("(ekhono kichu nei)".to_string());
            }
            for line in lines {
                let text = wide(&line);
                SendMessageW(
                    list,
                    LB_ADDSTRING,
                    WPARAM(0),
                    LPARAM(text.as_ptr() as isize),
                );
            }
        }

        let install_label = if has_update {
            format!("Update install (v{})", update_version)
        } else {
            "Update install".to_string()
        };
        set_control_text(ID_UPDATE_INSTALL, &install_label);
        if let Ok(button) = GetDlgItem(hwnd(), ID_UPDATE_INSTALL as i32) {
            let _ = EnableWindow(button, has_update);
        }
        let _ = InvalidateRect(hwnd(), None, true);
    }
    let tooltip = if listening {
        format!("KothaType {}: ON, shunchi ({})", crate::VERSION, language_label(language))
    } else {
        format!(
            "KothaType {}: OFF, click kore window khulun ({})",
            crate::VERSION,
            language_label(language)
        )
    };
    set_tooltip(&tooltip, listening);
}

fn show_window() {
    unsafe {
        let _ = ShowWindow(hwnd(), SW_SHOW);
        let _ = BringWindowToTop(hwnd());
        let _ = SetForegroundWindow(hwnd());
    }
    refresh_ui();
}

// --- Tray menu ---------------------------------------------------------------

unsafe fn append(menu: HMENU, flags: u32, id: usize, label: &str) {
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
        let (listening, has_update, update_version) = {
            let s = state().lock().unwrap();
            (
                s.listening,
                s.downloaded_update.is_some(),
                s.update_version.clone(),
            )
        };
        append(menu, MF_STRING.0, ID_OPEN_WINDOW, "Window khulun / Open window");
        append(
            menu,
            MF_STRING.0,
            ID_DICTATE,
            if listening {
                "OFF korun / Stop listening (F9)"
            } else {
                "ON korun / Start listening (F9)"
            },
        );
        append(menu, MF_STRING.0, ID_COPY_LAST, "Sheshta copy / Copy last");
        append(menu, MF_SEPARATOR.0, 0, "");
        append(menu, MF_STRING.0, ID_UPDATE_CHECK, "Update check");
        if has_update {
            append(
                menu,
                MF_STRING.0,
                ID_UPDATE_INSTALL,
                &format!("Update install korun (v{})", update_version),
            );
        }
        append(menu, MF_SEPARATOR.0, 0, "");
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

/// Handles both window controls and tray menu items (same IDs).
fn handle_ui_command(id: usize) {
    match id {
        ID_OPEN_WINDOW => show_window(),
        ID_DICTATE => toggle_dictation(),
        ID_VOICE_TEST => toggle_voice_test(),
        ID_COPY_LAST => copy_last(),
        ID_LANG_CYCLE => {
            let mode = {
                let mut s = state().lock().unwrap();
                s.language = s.language.next();
                s.settings.default_language = s.language.value().to_string();
                s.language
            };
            save_settings();
            set_status(&format!("Bhasha: {}", language_label(mode)));
        }
        ID_TR_CYCLE => {
            let mode = {
                let mut s = state().lock().unwrap();
                s.translate = s.translate.next();
                s.settings.translator_default = s.translate.value().to_string();
                s.translate
            };
            save_settings();
            set_status(&format!("Translator: {}", translate_label(mode)));
        }
        ID_SET_AUTO_UPDATE => {
            let on = unsafe { is_checked(id) };
            state().lock().unwrap().settings.auto_update = on;
            save_settings();
            if on {
                check_update(false);
            }
        }
        ID_SET_HISTORY => {
            let on = unsafe { is_checked(id) };
            {
                let mut s = state().lock().unwrap();
                s.settings.history_enabled = on;
                if !on {
                    s.last_inserted.clear();
                }
            }
            save_settings();
        }
        ID_SET_PUNCT => {
            state().lock().unwrap().settings.spoken_punctuation =
                unsafe { is_checked(id) };
            save_settings();
        }
        ID_SET_CAPS => {
            state().lock().unwrap().settings.auto_capitalization =
                unsafe { is_checked(id) };
            save_settings();
        }
        ID_SET_SOUND => {
            state().lock().unwrap().settings.sound_feedback = unsafe { is_checked(id) };
            save_settings();
        }
        ID_CLEAR_HISTORY => {
            {
                let mut s = state().lock().unwrap();
                s.history.clear();
                s.last_inserted.clear();
                s.test_result.clear();
            }
            set_status("History muche fela hoyeche");
        }
        ID_UPDATE_CHECK => check_update(true),
        ID_UPDATE_INSTALL => install_downloaded_update(),
        ID_QUIT => quit(),
        _ => {}
    }
    post_refresh();
}

extern "system" fn wnd_proc(window: HWND, msg: u32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    unsafe {
        match msg {
            WM_TRAY => {
                let event = lparam.0 as u32;
                if event == WM_RBUTTONUP {
                    show_menu();
                } else if event == WM_LBUTTONUP || event == WM_LBUTTONDBLCLK {
                    show_window();
                }
                LRESULT(0)
            }
            WM_REFRESH => {
                refresh_ui();
                LRESULT(0)
            }
            WM_COMMAND => {
                handle_ui_command(wparam.0 & 0xFFFF);
                LRESULT(0)
            }
            WM_HOTKEY => {
                // F9 anywhere toggles ON/OFF, same as the big button.
                if wparam.0 as i32 == HOTKEY_ID_F9 {
                    toggle_dictation();
                    post_refresh();
                }
                LRESULT(0)
            }
            WM_CLOSE => {
                // X only hides to the tray; the app keeps running.
                let _ = ShowWindow(window, SW_HIDE);
                let first = {
                    let mut s = state().lock().unwrap();
                    let first = !s.hint_shown;
                    s.hint_shown = true;
                    first
                };
                if first {
                    balloon(
                        "KothaType tray-te ache",
                        "App bondho hoyni. Tray icon-e click korle window abar khulbe, right-click-e Quit ache.",
                    );
                }
                LRESULT(0)
            }
            WM_CTLCOLORSTATIC => {
                let hdc = HDC(wparam.0 as *mut core::ffi::c_void);
                let control = HWND(lparam.0 as *mut core::ffi::c_void);
                let id = GetDlgCtrlID(control) as usize;
                let (mic_ok, model_ok, listening, testing) = {
                    let s = state().lock().unwrap();
                    (s.mic_ok, s.model_ok, s.listening, s.testing)
                };
                let color = match id {
                    IDC_STEP_MIC => {
                        if mic_ok { GREEN } else { RED }
                    }
                    IDC_STEP_MODEL => {
                        if model_ok { GREEN } else { RED }
                    }
                    IDC_STEP_TRAY => GREEN,
                    IDC_STATUS => {
                        if listening || testing { GREEN } else { DARK }
                    }
                    IDC_SUBTITLE | IDC_HINT => MUTED,
                    _ => DARK,
                };
                SetBkMode(hdc, TRANSPARENT);
                SetTextColor(hdc, color);
                LRESULT(BG_BRUSH.load(Ordering::SeqCst))
            }
            WM_DESTROY => {
                PostQuitMessage(0);
                LRESULT(0)
            }
            _ => DefWindowProcW(window, msg, wparam, lparam),
        }
    }
}

unsafe fn make_font(height: i32, weight: i32) -> isize {
    // Segoe UI, the standard Windows UI font; negative height = pixels.
    let face = w!("Segoe UI");
    let font: HFONT = CreateFontW(
        height, 0, 0, 0, weight, 0, 0, 0,
        1, // DEFAULT_CHARSET
        0, // OUT_DEFAULT_PRECIS
        0, // CLIP_DEFAULT_PRECIS
        0, // DEFAULT_QUALITY
        0, // DEFAULT_PITCH | FF_DONTCARE
        face,
    );
    font.0 as isize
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
        INSTANCE_RAW.store(instance.0 as isize, Ordering::SeqCst);

        // Light background so the window is never a black box, plus
        // fonts kept for the app's lifetime (never deleted).
        let brush: HBRUSH = CreateSolidBrush(COLORREF(245 | (247 << 8) | (250 << 16)));
        BG_BRUSH.store(brush.0 as isize, Ordering::SeqCst);
        FONT_TITLE.store(make_font(-30, 700), Ordering::SeqCst);
        FONT_BIG.store(make_font(-20, 700), Ordering::SeqCst);
        FONT_BOLD.store(make_font(-16, 700), Ordering::SeqCst);
        FONT_NORMAL.store(make_font(-15, 400), Ordering::SeqCst);
        FONT_SMALL.store(make_font(-14, 400), Ordering::SeqCst);

        let class_name = w!("KothaTypeRustWindow");
        let class = WNDCLASSW {
            lpfnWndProc: Some(wnd_proc),
            hInstance: instance,
            hIcon: app_icon(),
            hCursor: LoadCursorW(None, IDC_ARROW).unwrap_or_default(),
            hbrBackground: brush,
            lpszClassName: class_name,
            ..Default::default()
        };
        RegisterClassW(&class);

        // Fixed-size overlapped window: caption + system menu +
        // minimize, no resize/maximize (layout is absolute).
        let style = WINDOW_STYLE(
            WS_OVERLAPPEDWINDOW.0 & !WS_THICKFRAME.0 & !WS_MAXIMIZEBOX.0,
        );
        let window = CreateWindowExW(
            WINDOW_EX_STYLE(0),
            class_name,
            w!("KothaType"),
            style,
            CW_USEDEFAULT,
            CW_USEDEFAULT,
            540,
            800,
            None,
            None,
            instance,
            None,
        )
        .expect("KothaType: failed to create main window");
        HWND_RAW.store(window.0 as isize, Ordering::SeqCst);
        // F9 (rarely used) toggles ON/OFF from anywhere; MOD_NOREPEAT
        // so holding the key down does not flap ON/OFF. If another app
        // already owns F9 this fails quietly and the button still works.
        let _ = RegisterHotKey(
            window,
            HOTKEY_ID_F9,
            HOT_KEY_MODIFIERS(MOD_NOREPEAT.0),
            VK_F9.0 as u32,
        );
        create_controls();

        let mut data = tray_data();
        data.uFlags = NIF_ICON | NIF_MESSAGE | NIF_TIP;
        data.uCallbackMessage = WM_TRAY;
        data.hIcon = app_icon();
        copy_wide(&mut data.szTip, "KothaType: OFF, click kore window khulun");
        let _ = Shell_NotifyIconW(NIM_ADD, &data);

        // The window always shows on launch, like the phone app.
        refresh_ui();
        let _ = ShowWindow(window, SW_SHOW);
        let _ = SetForegroundWindow(window);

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
