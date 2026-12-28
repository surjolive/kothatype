"""Windows focused-field detection + text insertion (ctypes, no admin).

Insertion strategy: put text on the clipboard (CF_UNICODETEXT, so Bangla
works everywhere) and send Ctrl+V to the focused control; the previous
clipboard text is restored afterwards. Short ASCII may be typed with
SendInput KEYEVENTF_UNICODE instead. This works in browsers, Word, chat
apps, editors -- any app with a focused text field. It cannot type into
elevated (admin) windows unless KothaType also runs elevated, which is a
Windows security boundary (UIPI), not a bug.
"""
from __future__ import annotations
import ctypes, sys, time
from .text_insert import plan_insertion, chunk_text

IS_WINDOWS = sys.platform.startswith("win")

if IS_WINDOWS:
    user32 = ctypes.windll.user32
    kernel32 = ctypes.windll.kernel32

    class GUITHREADINFO(ctypes.Structure):
        _fields_ = [("cbSize", ctypes.c_uint), ("flags", ctypes.c_uint),
                    ("hwndActive", ctypes.c_void_p), ("hwndFocus", ctypes.c_void_p),
                    ("hwndCapture", ctypes.c_void_p), ("hwndMenuOwner", ctypes.c_void_p),
                    ("hwndMoveSize", ctypes.c_void_p), ("hwndCaret", ctypes.c_void_p),
                    ("rcCaret", ctypes.c_ulong * 4)]

    def focused_control() -> dict:
        """Describe the currently focused window/control (screen detection)."""
        hwnd = user32.GetForegroundWindow()
        info = GUITHREADINFO(); info.cbSize = ctypes.sizeof(GUITHREADINFO)
        tid = user32.GetWindowThreadProcessId(hwnd, None)
        focus = None
        if user32.GetGUIThreadInfo(tid, ctypes.byref(info)):
            focus = info.hwndFocus
        def text_of(h, fn, n=512):
            if not h: return ""
            buf = ctypes.create_unicode_buffer(n); fn(h, buf, n); return buf.value
        return {"window_title": text_of(hwnd, user32.GetWindowTextW),
                "focus_class": text_of(focus, user32.GetClassNameW, 256),
                "has_focus": bool(focus)}

    def _clipboard_get() -> str | None:
        CF_UNICODETEXT = 13
        if not user32.OpenClipboard(None): return None
        try:
            handle = user32.GetClipboardData(CF_UNICODETEXT)
            if not handle: return None
            ptr = kernel32.GlobalLock(handle)
            try: return ctypes.wstring_at(ptr)
            finally: kernel32.GlobalUnlock(handle)
        finally:
            user32.CloseClipboard()

    def _clipboard_set(text: str) -> bool:
        CF_UNICODETEXT, GMEM_MOVEABLE = 13, 0x0002
        data = text.encode("utf-16-le") + b"\x00\x00"
        handle = kernel32.GlobalAlloc(GMEM_MOVEABLE, len(data))
        if not handle: return False
        ptr = kernel32.GlobalLock(handle)
        ctypes.memmove(ptr, data, len(data)); kernel32.GlobalUnlock(handle)
        if not user32.OpenClipboard(None):
            kernel32.GlobalFree(handle); return False
        try:
            user32.EmptyClipboard()
            return bool(user32.SetClipboardData(CF_UNICODETEXT, handle))
        finally:
            user32.CloseClipboard()

    def _send_ctrl_v() -> None:
        VK_CONTROL, VK_V, KEYUP = 0x11, 0x56, 0x0002
        for vk, flags in [(VK_CONTROL, 0), (VK_V, 0), (VK_V, KEYUP), (VK_CONTROL, KEYUP)]:
            user32.keybd_event(vk, 0, flags, 0); time.sleep(0.02)

    def _type_unicode(text: str) -> None:
        KEYEVENTF_UNICODE, KEYUP = 0x0004, 0x0002
        for chunk in chunk_text(text, 100):
            for ch in chunk:
                user32.keybd_event(0, ord(ch), KEYEVENTF_UNICODE, 0)
                user32.keybd_event(0, ord(ch), KEYEVENTF_UNICODE | KEYUP, 0)

    def copy_to_clipboard(text: str) -> bool:
        """Put text on the clipboard (for the copy-last feature)."""
        return _clipboard_set(text)

    def delete_chars(count: int) -> int:
        """Send ``count`` Backspace presses (voice command: delete last)."""
        count = max(0, min(int(count), 2000))
        VK_BACK, KEYUP = 0x08, 0x0002
        for _ in range(count):
            user32.keybd_event(VK_BACK, 0, 0, 0)
            user32.keybd_event(VK_BACK, 0, KEYUP, 0)
            time.sleep(0.005)
        return count

    def insert_text(text: str) -> str:
        """Insert text into the focused field. Returns the method used."""
        method = plan_insertion(text)
        if method == "none": return method
        if method == "type":
            _type_unicode(text); return method
        previous = _clipboard_get()
        if not _clipboard_set(text):
            _type_unicode(text); return "type-fallback"
        _send_ctrl_v(); time.sleep(0.15)
        if previous is not None:
            _clipboard_set(previous)
        return "paste"
else:
    def focused_control() -> dict:
        return {"window_title": "", "focus_class": "", "has_focus": False}
    def copy_to_clipboard(text: str) -> bool:
        """Put text on the clipboard (for the copy-last feature)."""
        return _clipboard_set(text)

    def delete_chars(count: int) -> int:
        """Send ``count`` Backspace presses (voice command: delete last)."""
        count = max(0, min(int(count), 2000))
        VK_BACK, KEYUP = 0x08, 0x0002
        for _ in range(count):
            user32.keybd_event(VK_BACK, 0, 0, 0)
            user32.keybd_event(VK_BACK, 0, KEYUP, 0)
            time.sleep(0.005)
        return count

    def copy_to_clipboard(text: str) -> bool:
        return False
    def delete_chars(count: int) -> int:
        return 0
    def insert_text(text: str) -> str:
        raise RuntimeError("Text insertion requires Windows; this build is "
                           "running on a non-Windows OS.")
