#!/usr/bin/env python
"""patch_exe.py — patch an EXE's icon + version info from a version spec.

Usage:
    patch_exe.py <exe_path> [icon.ico] [file_version_info.txt]
    patch_exe.py <exe_path> --ico icon.ico --version file_version_info.txt
    patch_exe.py <exe_path> --replace "Old text=>New text" ...

Defaults when omitted:
    version info  file_version_info.txt (relative to the repo root)
    icon          the "# ICON: <path>" line inside the version spec
                  (relative to the spec file), else assets\\icon.ico

Run with the WSA Installer venv (it already has pywin32 + PyInstaller):
    D:\\myproject\\wsa_installer_download\\venv\\Scripts\\python.exe scripts\\patch_exe.py ...

The executable is modified in place. Keep a backup first if you need the
original. Version info is written with PyInstaller's versioninfo writer;
icons are swapped through the Win32 resource update API.
"""

from __future__ import annotations

import os
import re
import struct
import sys

RT_ICON = 3
RT_GROUP_ICON = 14
LOAD_LIBRARY_AS_DATAFILE = 0x00000002

# Strings patched in the PE binary after the resource update (old => new).
# Kept from the original patch_flet.py flow; only applied when found.
DEFAULT_EMBEDDED_REPLACEMENTS = [
    ("Flet description", "WSA Installer"),
]


def _win32():
    try:
        import win32api  # type: ignore
        return win32api
    except ImportError:
        return None


def read_ico(ico_path: str):
    with open(ico_path, "rb") as f:
        data = f.read()
    if data[:4] != b"\x00\x00\x01\x00":
        raise ValueError(f"Not a valid .ico file: {ico_path}")
    count = struct.unpack_from("<H", data, 4)[0]
    entries = []
    for i in range(count):
        w, h, colors, reserved, planes, bpp, size, offset = struct.unpack_from(
            "<BBBBHHII", data, 6 + i * 16
        )
        icon_data = data[offset : offset + size]
        entries.append(
            {
                "w": w if w else 256,
                "h": h if h else 256,
                "colors": colors,
                "planes": planes or 1,
                "bpp": bpp or 32,
                "size": size,
                "data": icon_data,
            }
        )
    return entries


def build_group_icon(entries):
    group = struct.pack("<HHH", 0, 1, len(entries))
    for i, e in enumerate(entries):
        w = e["w"] if e["w"] < 256 else 0
        h = e["h"] if e["h"] < 256 else 0
        group += struct.pack(
            "<BBBBHHIH",
            w, h, e["colors"], 0, e["planes"], e["bpp"], e["size"], i + 1,
        )
    return group


def discover_ids(exe_path: str):
    win32api = _win32()
    icon_ids = set()
    group_ids = set()
    if win32api is None:
        return icon_ids, group_ids
    try:
        h_mod = win32api.LoadLibraryEx(exe_path, 0, LOAD_LIBRARY_AS_DATAFILE)
        for res_type in (RT_ICON, RT_GROUP_ICON):
            try:
                names = win32api.EnumResourceNames(h_mod, res_type)
                for name in names:
                    if res_type == RT_ICON:
                        icon_ids.add(name)
                    elif res_type == RT_GROUP_ICON:
                        group_ids.add(name)
            except win32api.error:
                pass
        win32api.FreeLibrary(h_mod)
    except Exception as exc:
        print(f"  [~] Discovery error: {exc}")
        return set(), set()
    return icon_ids, group_ids


def patch_icons(exe_path: str, ico_path: str) -> bool:
    win32api = _win32()
    if win32api is None:
        print("  [!] pywin32 is required to patch icons (use the WSA Installer venv).")
        return False
    entries = read_ico(ico_path)
    icon_ids, group_ids = discover_ids(exe_path)
    if not group_ids:
        group_ids.add(1)

    handle = win32api.BeginUpdateResource(exe_path, 0)
    try:
        group_data = build_group_icon(entries)
        for gid in sorted(group_ids):
            win32api.UpdateResource(handle, RT_GROUP_ICON, gid, group_data)
            print(f"  [+] Updated RT_GROUP_ICON ID={gid}")

        # Drop stale icon frames that are not part of the new icon set.
        new_ids = set(range(1, len(entries) + 1))
        for old_id in sorted(icon_ids - new_ids):
            try:
                win32api.UpdateResource(handle, RT_ICON, old_id, None)
                print(f"  [+] Removed stale RT_ICON ID={old_id}")
            except Exception:
                pass

        for i, e in enumerate(entries):
            res_id = i + 1
            win32api.UpdateResource(handle, RT_ICON, res_id, e["data"])
            print(f"  [+] Updated RT_ICON ID={res_id} ({e['w']}x{e['h']})")
    except Exception:
        win32api.EndUpdateResource(handle, 1)
        raise
    win32api.EndUpdateResource(handle, 0)
    return True


def patch_version_info(exe_path: str, version_info_path: str) -> bool:
    try:
        from PyInstaller.utils.win32 import versioninfo as _vi  # type: ignore
    except ImportError:
        print("  [!] PyInstaller is required for version info (use the WSA Installer venv).")
        return False
    info = _vi.load_version_info_from_text_file(version_info_path)
    _vi.write_version_info_to_executable(exe_path, info)
    print(f"  [+] Updated version info from {version_info_path}")
    return True


def patch_embedded_string(exe_path: str, old_str: str, new_str: str) -> bool:
    with open(exe_path, "rb") as f:
        data = bytearray(f.read())

    old_utf16 = old_str.encode("utf-16-le")
    new_utf16 = new_str.encode("utf-16-le")

    if len(new_utf16) > len(old_utf16):
        print(
            f"  [~] New string ({len(new_utf16)} bytes) longer than old "
            f"({len(old_utf16)} bytes) - skipping"
        )
        return False

    idx = data.find(old_utf16)
    if idx < 0:
        print(f"  [~] String '{old_str}' not found in binary - skipping")
        return False

    padded = new_utf16 + b"\x00" * (len(old_utf16) - len(new_utf16))
    data[idx : idx + len(old_utf16)] = padded

    with open(exe_path, "wb") as f:
        f.write(data)

    print(f"  [+] Replaced '{old_str}' -> '{new_str}' at offset 0x{idx:X}")
    return True


def parse_args(argv):
    exe = None
    ico = None
    ver = None
    replacements = list(DEFAULT_EMBEDDED_REPLACEMENTS)
    do_icon = True
    do_version = True
    do_strings = True

    i = 0
    positional = []
    while i < len(argv):
        a = argv[i]
        if a in ("-h", "--help"):
            print(__doc__)
            sys.exit(0)
        elif a == "--ico":
            i += 1
            ico = argv[i] if i < len(argv) else None
        elif a == "--version":
            i += 1
            ver = argv[i] if i < len(argv) else None
        elif a == "--replace":
            i += 1
            spec = argv[i] if i < len(argv) else ""
            if "=>" not in spec:
                print(f"Error: --replace expects OLD=>NEW, got: {spec}")
                sys.exit(2)
            old, new = spec.split("=>", 1)
            replacements.append((old, new))
        elif a == "--no-icon":
            do_icon = False
        elif a == "--no-version":
            do_version = False
        elif a == "--no-strings":
            do_strings = False
        elif a.startswith("-"):
            print(f"Error: unknown option {a}")
            sys.exit(2)
        else:
            positional.append(a)
        i += 1

    if not positional:
        print("Usage: patch_exe.py <exe_path> [icon.ico] [file_version_info.txt]")
        sys.exit(1)
    exe = positional[0]
    if ico is None and len(positional) > 1:
        ico = positional[1]
    if ver is None and len(positional) > 2:
        ver = positional[2]
    return exe, ico, ver, replacements, do_icon, do_version, do_strings


def icon_from_version_spec(ver_path: str):
    """Read an optional '# ICON: relative/or/absolute/path' line from the spec."""
    try:
        with open(ver_path, "r", encoding="utf-8-sig", errors="replace") as f:
            for line in f:
                m = re.match(r"^\s*#\s*ICON\s*:\s*(.+?)\s*$", line)
                if m:
                    raw = m.group(1).strip().strip('"').strip("'")
                    if not os.path.isabs(raw):
                        raw = os.path.join(os.path.dirname(os.path.abspath(ver_path)), raw)
                    return os.path.normpath(raw)
    except OSError:
        pass
    return None


def main():
    exe_arg, ico_arg, ver_arg, replacements, do_icon, do_version, do_strings = parse_args(
        sys.argv[1:]
    )

    exe_path = os.path.abspath(exe_arg)
    if not os.path.exists(exe_path):
        print(f"Error: {exe_path} not found")
        sys.exit(1)

    repo_root = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
    ver_path = ver_arg or os.path.join(repo_root, "file_version_info.txt")
    ico_path = ico_arg
    if ico_path is None and os.path.exists(ver_path):
        ico_path = icon_from_version_spec(ver_path)
    if ico_path is None:
        ico_path = os.path.join(repo_root, "assets", "icon.ico")

    print(f"  Patcher: {exe_path}")

    if do_icon:
        ico_abs = os.path.abspath(ico_path)
        if os.path.exists(ico_abs):
            patch_icons(exe_path, ico_abs)
        else:
            print(f"  [~] Icon not found: {ico_abs}")

    if do_version:
        ver_abs = os.path.abspath(ver_path)
        if os.path.exists(ver_abs):
            patch_version_info(exe_path, ver_abs)
        else:
            print(f"  [~] Version info not found: {ver_abs}")

    if do_strings:
        for old, new in replacements:
            patch_embedded_string(exe_path, old, new)

    print(f"  [+] Done: {exe_path}")


if __name__ == "__main__":
    main()
