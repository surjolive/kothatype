"""Windows system-tray (notification area) support via ctypes.

KothaType runs hidden in the background: no window on screen while you
dictate. The tray icon is the only visible sign; its tooltip shows
whether KothaType is listening, and right-clicking it opens a menu
(start/stop dictation, language, translator, copy last, show window,
quit). Double-clicking the icon shows the floating window.

No extra dependency: this uses Shell_NotifyIcon from shell32 directly.
The pure state/menu/tooltip logic below is platform-independent so it
can be unit-tested headless; the Win32 parts only load on Windows.

Developer: surjolive (https://github.com/surjolive)
"""
from __future__ import annotations

import sys
import threading
from dataclasses import dataclass

IS_WINDOWS = sys.platform.startswith("win")

# Tray menu command ids (also used as Win32 menu item ids).
CMD_TOGGLE_DICTATION = 1001
CMD_CYCLE_LANGUAGE = 1002
CMD_CYCLE_TRANSLATE = 1003
CMD_COPY_LAST = 1004
CMD_SHOW_WINDOW = 1005
CMD_HIDE_WINDOW = 1006
CMD_QUIT = 1007
CMD_CHECK_UPDATE = 1008
CMD_INSTALL_UPDATE = 1009
CMD_SETTINGS = 1010

# Callback names the app registers for each menu command.
COMMAND_CALLBACKS = {
    CMD_TOGGLE_DICTATION: "toggle_dictation",
    CMD_CYCLE_LANGUAGE: "cycle_language",
    CMD_CYCLE_TRANSLATE: "cycle_translate",
    CMD_COPY_LAST: "copy_last",
    CMD_SHOW_WINDOW: "show_window",
    CMD_HIDE_WINDOW: "hide_window",
    CMD_QUIT: "quit",
    CMD_CHECK_UPDATE: "check_update",
    CMD_INSTALL_UPDATE: "install_update",
    CMD_SETTINGS: "open_settings",
}


@dataclass
class TrayState:
    """What the tray icon/menu should currently communicate."""
    listening: bool = False
    window_visible: bool = False
    language_label: str = ""
    translate_label: str = ""
    update_version: str = ""  # downloaded update waiting to install

    def tooltip(self) -> str:
        if self.listening:
            text = "KothaType — 🔴 শুনছি… Listening…"
        else:
            text = "KothaType — background-এ আছে (Ctrl+Alt+Space)"
        if self.translate_label and "OFF" not in self.translate_label.upper() \
                and "বন্ধ" not in self.translate_label:
            text += f" • {self.translate_label}"
        return text[:127]  # szTip holds 128 wide chars incl. terminator

    def menu_items(self) -> list:
        """[(command_id, label), ...]; (None, None) is a separator."""
        items = [
            (CMD_TOGGLE_DICTATION,
             "⏹ Dictation বন্ধ / Stop dictation" if self.listening
             else "🎤 Dictation শুরু / Start dictation"),
            (CMD_CYCLE_LANGUAGE,
             f"🌐 ভাষা / Language: {self.language_label}".rstrip(": ")),
            (CMD_CYCLE_TRANSLATE,
             f"Translator: {self.translate_label}".rstrip(": ")),
            (CMD_COPY_LAST, "📋 শেষটা কপি / Copy last (Ctrl+Alt+C)"),
            (CMD_CHECK_UPDATE, "🔄 Update check"),
            (CMD_SETTINGS, "⚙ Settings / সেটিংস"),
        ]
        if self.update_version:
            items.append((CMD_INSTALL_UPDATE,
                          f"⬇ Update install করো (v{self.update_version})"))
        items.append((None, None))
        if self.window_visible:
            items.append((CMD_HIDE_WINDOW, "🙈 Window লুকাও / Hide window"))
        else:
            items.append((CMD_SHOW_WINDOW, "🪟 Window দেখাও / Show window"))
        items.append((CMD_QUIT, "✖ Quit / বন্ধ করো"))
        return items


def decide_start_hidden(show_flag: bool, tray_available: bool) -> bool:
    """Hidden in tray by default; --show, or no tray, means show window."""
    if show_flag:
        return False
    return bool(tray_available)


def close_action(tray_available: bool) -> str:
    """Closing the window hides to tray (app keeps running) if possible."""
    return "hide" if tray_available else "quit"


def parse_args(argv=None):
    """--show starts with the floating window visible; default is hidden."""
    import argparse
    parser = argparse.ArgumentParser(
        prog="kothatype",
        description="KothaType — system-wide Bangla/English voice typing. "
                    "Runs hidden in the system tray by default; press "
                    "Ctrl+Alt+Space anywhere to dictate.")
    parser.add_argument("--show", action="store_true",
                        help="show the floating window at startup "
                             "(default: hidden in the system tray)")
    return parser.parse_args(argv)


if IS_WINDOWS:
    import ctypes
    from ctypes import wintypes

    user32 = ctypes.windll.user32
    shell32 = ctypes.windll.shell32
    kernel32 = ctypes.windll.kernel32

    WM_DESTROY = 0x0002
    WM_CLOSE = 0x0010
    WM_NULL = 0x0000
    WM_LBUTTONDBLCLK = 0x0203
    WM_RBUTTONUP = 0x0205
    WM_CONTEXTMENU = 0x007B
    WM_APP = 0x8000
    WM_TRAYICON = WM_APP + 1

    NIM_ADD, NIM_MODIFY, NIM_DELETE = 0x00000000, 0x00000001, 0x00000002
    NIF_MESSAGE, NIF_ICON, NIF_TIP, NIF_INFO = 0x01, 0x02, 0x04, 0x10
    NIIF_INFO, NIIF_WARNING, NIIF_ERROR = 0x01, 0x02, 0x03
    MF_STRING, MF_SEPARATOR = 0x00000000, 0x00000800
    TPM_RIGHTBUTTON, TPM_RETURNCMD = 0x0002, 0x0100
    WS_POPUP = 0x80000000
    IDI_APPLICATION = 32512
    IDI_ASTERISK = 32516  # idle icon
    IDI_EXCLAMATION = 32515  # listening icon (visibly different)

    LRESULT = ctypes.c_ssize_t
    WNDPROC = ctypes.WINFUNCTYPE(LRESULT, wintypes.HWND, wintypes.UINT,
                                 wintypes.WPARAM, wintypes.LPARAM)

    class WNDCLASSW(ctypes.Structure):
        _fields_ = [("style", wintypes.UINT),
                    ("lpfnWndProc", WNDPROC),
                    ("cbClsExtra", ctypes.c_int),
                    ("cbWndExtra", ctypes.c_int),
                    ("hInstance", wintypes.HINSTANCE),
                    ("hIcon", wintypes.HICON),
                    ("hCursor", wintypes.HANDLE),
                    ("hbrBackground", wintypes.HANDLE),
                    ("lpszMenuName", wintypes.LPCWSTR),
                    ("lpszClassName", wintypes.LPCWSTR)]

    class GUID(ctypes.Structure):
        _fields_ = [("Data1", wintypes.DWORD), ("Data2", wintypes.WORD),
                    ("Data3", wintypes.WORD), ("Data4", ctypes.c_byte * 8)]

    class NOTIFYICONDATAW(ctypes.Structure):
        _fields_ = [("cbSize", wintypes.DWORD),
                    ("hWnd", wintypes.HWND),
                    ("uID", wintypes.UINT),
                    ("uFlags", wintypes.UINT),
                    ("uCallbackMessage", wintypes.UINT),
                    ("hIcon", wintypes.HICON),
                    ("szTip", wintypes.WCHAR * 128),
                    ("dwState", wintypes.DWORD),
                    ("dwStateMask", wintypes.DWORD),
                    ("szInfo", wintypes.WCHAR * 256),
                    ("uTimeout", wintypes.UINT),
                    ("szInfoTitle", wintypes.WCHAR * 64),
                    ("dwInfoFlags", wintypes.DWORD),
                    ("guidItem", GUID),
                    ("hBalloonIcon", wintypes.HICON)]

    class POINT(ctypes.Structure):
        _fields_ = [("x", ctypes.c_long), ("y", ctypes.c_long)]

    # Correct pointer-sized signatures (ctypes defaults truncate on x64).
    user32.DefWindowProcW.restype = LRESULT
    user32.DefWindowProcW.argtypes = [wintypes.HWND, wintypes.UINT,
                                      wintypes.WPARAM, wintypes.LPARAM]
    user32.CreateWindowExW.restype = wintypes.HWND
    user32.CreatePopupMenu.restype = wintypes.HMENU
    user32.LoadIconW.restype = wintypes.HICON
    kernel32.GetModuleHandleW.restype = wintypes.HMODULE


class TrayIcon:
    """System tray icon running its own Win32 message loop in a thread.

    ``callbacks`` maps names from COMMAND_CALLBACKS to callables; they are
    invoked from the tray thread, so the app must marshal to its UI
    thread itself (e.g. ``root.after(0, ...)``).
    """

    def __init__(self, callbacks: dict, state: TrayState | None = None):
        self.callbacks = dict(callbacks)
        self.state = state or TrayState()
        self.available = False
        self._hwnd = None
        self._thread = None
        self._ready = threading.Event()
        self._wndproc_ref = None  # keep the ctypes callback alive
        self._taskbar_created_msg = 0

    # -- lifecycle -----------------------------------------------------
    def start(self) -> bool:
        """Start the tray icon. Returns False where unsupported (non-Windows
        or Shell_NotifyIcon failure) so the caller can show the window."""
        if not IS_WINDOWS:
            return False
        self._thread = threading.Thread(target=self._run, daemon=True,
                                        name="kothatype-tray")
        self._thread.start()
        self._ready.wait(timeout=5)
        return self.available

    def stop(self):
        if IS_WINDOWS and self._hwnd:
            user32.PostMessageW(self._hwnd, WM_CLOSE, 0, 0)
        if self._thread is not None:
            self._thread.join(timeout=2)
        self.available = False

    # -- state / notifications -----------------------------------------
    def update(self, **changes):
        for key, value in changes.items():
            setattr(self.state, key, value)
        if self.available and self._hwnd:
            self._notify(NIM_MODIFY, NIF_ICON | NIF_TIP)

    def balloon(self, title: str, message: str, error: bool = False):
        """Tray balloon instead of a popup window (errors, copy confirm)."""
        if not (self.available and self._hwnd):
            return
        nid = self._make_nid(NIF_INFO)
        nid.szInfoTitle = title[:63]
        nid.szInfo = message[:255]
        nid.dwInfoFlags = NIIF_ERROR if error else NIIF_INFO
        shell32.Shell_NotifyIconW(NIM_MODIFY, ctypes.byref(nid))

    # -- Win32 internals ------------------------------------------------
    def _icon_handle(self):
        resource = IDI_EXCLAMATION if self.state.listening else IDI_ASTERISK
        icon = user32.LoadIconW(None, ctypes.cast(resource, wintypes.LPCWSTR))
        if not icon:
            icon = user32.LoadIconW(
                None, ctypes.cast(IDI_APPLICATION, wintypes.LPCWSTR))
        return icon

    def _make_nid(self, flags: int):
        nid = NOTIFYICONDATAW()
        nid.cbSize = ctypes.sizeof(NOTIFYICONDATAW)
        nid.hWnd = self._hwnd
        nid.uID = 1
        nid.uFlags = flags
        nid.uCallbackMessage = WM_TRAYICON
        nid.hIcon = self._icon_handle()
        nid.szTip = self.state.tooltip()
        return nid

    def _notify(self, action: int, flags: int) -> bool:
        nid = self._make_nid(flags)
        return bool(shell32.Shell_NotifyIconW(action, ctypes.byref(nid)))

    def _dispatch(self, name: str):
        callback = self.callbacks.get(name)
        if callback is not None:
            try:
                callback()
            except Exception:
                pass  # tray thread must never die on app errors

    def _show_menu(self):
        menu = user32.CreatePopupMenu()
        if not menu:
            return
        try:
            for cmd_id, label in self.state.menu_items():
                if cmd_id is None:
                    user32.AppendMenuW(menu, MF_SEPARATOR, 0, None)
                else:
                    user32.AppendMenuW(menu, MF_STRING, cmd_id, label)
            point = POINT()
            user32.GetCursorPos(ctypes.byref(point))
            # Required so the menu dismisses when clicking elsewhere.
            user32.SetForegroundWindow(self._hwnd)
            chosen = user32.TrackPopupMenu(
                menu, TPM_RIGHTBUTTON | TPM_RETURNCMD,
                point.x, point.y, 0, self._hwnd, None)
            user32.PostMessageW(self._hwnd, WM_NULL, 0, 0)
            name = COMMAND_CALLBACKS.get(int(chosen))
            if name:
                self._dispatch(name)
        finally:
            user32.DestroyMenu(menu)

    def _wndproc(self, hwnd, msg, wparam, lparam):
        if msg == WM_TRAYICON:
            if lparam in (WM_RBUTTONUP, WM_CONTEXTMENU):
                self._show_menu()
            elif lparam == WM_LBUTTONDBLCLK:
                self._dispatch("show_window")
            return 0
        if self._taskbar_created_msg and msg == self._taskbar_created_msg:
            # Explorer restarted: re-add the icon.
            self._notify(NIM_ADD, NIF_MESSAGE | NIF_ICON | NIF_TIP)
            return 0
        if msg == WM_CLOSE:
            self._notify(NIM_DELETE, 0)
            user32.DestroyWindow(hwnd)
            return 0
        if msg == WM_DESTROY:
            user32.PostQuitMessage(0)
            return 0
        return user32.DefWindowProcW(hwnd, msg, wparam, lparam)

    def _run(self):
        try:
            self._taskbar_created_msg = user32.RegisterWindowMessageW(
                "TaskbarCreated")
            self._wndproc_ref = WNDPROC(self._wndproc)
            wndclass = WNDCLASSW()
            wndclass.lpfnWndProc = self._wndproc_ref
            wndclass.hInstance = kernel32.GetModuleHandleW(None)
            wndclass.lpszClassName = "KothaTypeTrayWindow"
            if not user32.RegisterClassW(ctypes.byref(wndclass)):
                # Class may already exist from a previous run in-process.
                if kernel32.GetLastError() != 1410:  # ERROR_CLASS_ALREADY_EXISTS
                    self._ready.set()
                    return
            self._hwnd = user32.CreateWindowExW(
                0, "KothaTypeTrayWindow", "KothaType", WS_POPUP,
                0, 0, 0, 0, None, None, wndclass.hInstance, None)
            if not self._hwnd:
                self._ready.set()
                return
            # Window is created but never shown: background only.
            self.available = self._notify(
                NIM_ADD, NIF_MESSAGE | NIF_ICON | NIF_TIP)
            self._ready.set()
            if not self.available:
                return
            msg = wintypes.MSG()
            while user32.GetMessageW(ctypes.byref(msg), None, 0, 0) > 0:
                user32.TranslateMessage(ctypes.byref(msg))
                user32.DispatchMessageW(ctypes.byref(msg))
        except Exception:
            self.available = False
            self._ready.set()
        finally:
            self.available = False
            self._hwnd = None
