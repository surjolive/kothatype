"""Build KothaType.exe with PyInstaller:  python build_exe.py"""
import subprocess, sys
cmd = [sys.executable, "-m", "PyInstaller", "--onefile", "--windowed",
       "--name", "KothaType", "--collect-all", "speech_recognition",
       "kothatype/__main__.py"]
raise SystemExit(subprocess.call(cmd))
