"""Automatic update from GitHub Releases (no API key, stdlib only).

On startup KothaType quietly asks GitHub for the latest release of
surjolive/kothatype. If a newer version exists, the new KothaType.exe
is downloaded in the background and a tray balloon says so. The update
is installed when the user clicks "⬇ Update install করো" in the tray
menu, or automatically when quitting with a downloaded update pending:
a small batch script waits for this process to exit, replaces the EXE,
relaunches the new version, and deletes itself.

In dev mode (running from Python source, not the frozen EXE) nothing is
ever replaced; the update is only reported.

Every network/parse failure is swallowed into a status result — the
updater must never crash or block dictation.

Developer: surjolive (https://github.com/surjolive)
"""
from __future__ import annotations

import json
import os
import re
import subprocess
import sys
import tempfile
import urllib.error
import urllib.request
from dataclasses import dataclass
from pathlib import Path

from . import __version__

RELEASES_LATEST_URL = (
    "https://api.github.com/repos/surjolive/kothatype/releases/latest")
ASSET_NAME = "KothaType.exe"
USER_AGENT = f"KothaType/{__version__} (+https://github.com/surjolive/kothatype)"


def parse_version(text) -> tuple:
    """'v1.3.0' -> (1, 3, 0); unparseable -> ()."""
    match = re.match(r"^\s*v?(\d+(?:\.\d+)*)", str(text or ""))
    if not match:
        return ()
    return tuple(int(part) for part in match.group(1).split("."))


def is_newer(latest, current) -> bool:
    """True if version `latest` is strictly newer than `current`."""
    new, old = parse_version(latest), parse_version(current)
    if not new or not old:
        return False
    width = max(len(new), len(old))
    return new + (0,) * (width - len(new)) > old + (0,) * (width - len(old))


@dataclass
class UpdateInfo:
    version: str          # e.g. "1.3.0" (no leading v)
    tag: str              # e.g. "v1.3.0"
    download_url: str     # browser_download_url of KothaType.exe
    size: int = 0         # asset size in bytes, 0 if unknown
    html_url: str = ""    # release page, for dev-mode reporting


@dataclass
class UpdateCheck:
    # status: "update" (newer available), "current" (up to date),
    # "no_release" (nothing published yet), "error" (offline etc.)
    status: str
    info: UpdateInfo | None = None
    message: str = ""


def select_asset(assets) -> dict | None:
    """Pick the KothaType.exe asset from a release's asset list."""
    assets = [a for a in (assets or []) if isinstance(a, dict)]
    for asset in assets:
        if asset.get("name") == ASSET_NAME and asset.get("browser_download_url"):
            return asset
    for asset in assets:  # fallback: any .exe asset
        if str(asset.get("name", "")).lower().endswith(".exe") \
                and asset.get("browser_download_url"):
            return asset
    return None


def _open(url, opener, timeout):
    request = urllib.request.Request(
        url, headers={"User-Agent": USER_AGENT,
                      "Accept": "application/vnd.github+json"})
    return opener(request, timeout=timeout)


def check_for_update(current: str = __version__, opener=None,
                     timeout: float = 10) -> UpdateCheck:
    """Ask GitHub for the latest release. Never raises."""
    opener = opener or urllib.request.urlopen
    try:
        with _open(RELEASES_LATEST_URL, opener, timeout) as response:
            payload = json.loads(response.read().decode("utf-8"))
    except urllib.error.HTTPError as exc:
        if exc.code == 404:
            return UpdateCheck("no_release",
                               message="এখনো কোনো release প্রকাশ হয়নি।")
        return UpdateCheck("error", message=f"Update check failed: HTTP {exc.code}")
    except Exception as exc:  # offline, DNS, bad JSON, timeout...
        return UpdateCheck("error", message=f"Update check failed: {exc}")
    tag = str(payload.get("tag_name") or "")
    if not is_newer(tag, current):
        return UpdateCheck("current",
                           message=f"সবশেষ version-ই আছে (v{current})।")
    asset = select_asset(payload.get("assets"))
    if asset is None:
        return UpdateCheck(
            "error",
            message=f"নতুন version {tag} আছে, কিন্তু {ASSET_NAME} পাওয়া যায়নি।")
    version = ".".join(str(p) for p in parse_version(tag))
    return UpdateCheck("update", info=UpdateInfo(
        version=version, tag=tag,
        download_url=asset["browser_download_url"],
        size=int(asset.get("size") or 0),
        html_url=str(payload.get("html_url") or "")))


def download_update(info: UpdateInfo, dest_dir=None, opener=None,
                    timeout: float = 120) -> Path:
    """Download the new EXE to a temp file; verify it is non-empty (and
    matches the published size when known). Raises on failure — the
    caller turns that into a status message."""
    opener = opener or urllib.request.urlopen
    dest_dir = Path(dest_dir or tempfile.mkdtemp(prefix="kothatype-update-"))
    dest_dir.mkdir(parents=True, exist_ok=True)
    final = dest_dir / f"KothaType-{info.version}.exe"
    part = dest_dir / (final.name + ".part")
    with _open(info.download_url, opener, timeout) as response, \
            open(part, "wb") as handle:
        while True:
            chunk = response.read(1024 * 256)
            if not chunk:
                break
            handle.write(chunk)
    size = part.stat().st_size
    if size <= 0:
        part.unlink(missing_ok=True)
        raise IOError("Downloaded update is empty.")
    if info.size and size != info.size:
        part.unlink(missing_ok=True)
        raise IOError(f"Downloaded update size mismatch: {size} != {info.size}.")
    part.replace(final)
    return final


def is_frozen() -> bool:
    """True when running as the packaged KothaType.exe (PyInstaller)."""
    return bool(getattr(sys, "frozen", False))


def build_replace_script(new_exe, target_exe, pid: int) -> str:
    """Batch script: wait for `pid` to exit, replace the EXE, relaunch,
    clean up. Paths are quoted; %~f0 is the script itself."""
    return (
        "@echo off\r\n"
        "rem KothaType auto-update: replace the EXE after it exits.\r\n"
        ":wait\r\n"
        f'tasklist /FI "PID eq {int(pid)}" 2>nul | findstr /C:" {int(pid)} " >nul\r\n'
        "if not errorlevel 1 (\r\n"
        "  timeout /t 1 /nobreak >nul\r\n"
        "  goto wait\r\n"
        ")\r\n"
        f'copy /Y "{new_exe}" "{target_exe}" >nul\r\n'
        "if errorlevel 1 (\r\n"
        "  timeout /t 2 /nobreak >nul\r\n"
        f'  copy /Y "{new_exe}" "{target_exe}" >nul\r\n'
        ")\r\n"
        f'start "" "{target_exe}"\r\n'
        f'del "{new_exe}" >nul 2>&1\r\n'
        'del "%~f0" >nul 2>&1\r\n'
    )


def schedule_self_replace(new_exe, target_exe=None, pid=None,
                          popen=None) -> Path | None:
    """Launch the replace script for the running EXE.

    Returns the script path, or None in dev mode (not frozen), where
    replacing sys.executable would clobber the Python interpreter.
    """
    if not is_frozen():
        return None
    target = Path(target_exe or sys.executable)
    script = Path(tempfile.mkdtemp(prefix="kothatype-update-")) / "update.bat"
    script.write_text(build_replace_script(new_exe, target, pid or os.getpid()),
                      encoding="utf-8")
    popen = popen or subprocess.Popen
    kwargs = {}
    if sys.platform.startswith("win"):
        kwargs["creationflags"] = getattr(subprocess, "CREATE_NO_WINDOW", 0)
    popen(["cmd", "/c", str(script)], **kwargs)
    return script
