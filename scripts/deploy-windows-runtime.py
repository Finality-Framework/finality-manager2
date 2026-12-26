#!/usr/bin/env python3
"""Copy every non-system DLL needed by a Windows deployment directory.

The Qt/Windows packages used by the project keep their runtime dependencies in
several directories (Qt's bin directory, the MinGW runtime directory, or the
deploy directory itself).  This script walks PE imports recursively, copies
missing DLLs from those directories and fails if a required third-party DLL is
still unresolved.
"""

from __future__ import annotations

import os
import re
import shutil
import subprocess
import sys
from pathlib import Path

SYSTEM_DLLS = {
    "advapi32.dll",
    "authz.dll",
    "avrt.dll",
    "bcrypt.dll",
    "bcryptprimitives.dll",
    "cfgmgr32.dll",
    "comctl32.dll",
    "comdlg32.dll",
    "crypt32.dll",
    "d2d1.dll",
    "d3d11.dll",
    "d3d12.dll",
    "d3d9.dll",
    "d3dcompiler_47.dll",
    "dbghelp.dll",
    "dnsapi.dll",
    "dwmapi.dll",
    "dwrite.dll",
    "dxgi.dll",
    "dxva2.dll",
    "evr.dll",
    "gdi32.dll",
    "glu32.dll",
    "hid.dll",
    "imagehlp.dll",
    "imm32.dll",
    "iphlpapi.dll",
    "kernel32.dll",
    "mf.dll",
    "mfplat.dll",
    "mfplay.dll",
    "mfreadwrite.dll",
    "mftransform.dll",
    "mfuuid.dll",
    "mpr.dll",
    "mscms.dll",
    "msimg32.dll",
    "msvcp_win.dll",
    "msvcrt.dll",
    "ncrypt.dll",
    "netapi32.dll",
    "netutils.dll",
    "normaliz.dll",
    "ntdll.dll",
    "ntdsapi.dll",
    "odbc32.dll",
    "ole32.dll",
    "oleacc.dll",
    "oleaut32.dll",
    "opengl32.dll",
    "pdh.dll",
    "powrprof.dll",
    "propsys.dll",
    "psapi.dll",
    "rpcrt4.dll",
    "sechost.dll",
    "secur32.dll",
    "setupapi.dll",
    "shcore.dll",
    "shell32.dll",
    "shlwapi.dll",
    "strmiids.dll",
    "ucrtbase.dll",
    "urlmon.dll",
    "user32.dll",
    "userenv.dll",
    "usp10.dll",
    "uxtheme.dll",
    "version.dll",
    "wbemuuid.dll",
    "winhttp.dll",
    "wininet.dll",
    "winmm.dll",
    "winspool.drv",
    "wintrust.dll",
    "wldap32.dll",
    "ws2_32.dll",
    "wtsapi32.dll",
}


def is_system_dll(name: str) -> bool:
    lower = name.lower()
    return (
        lower in SYSTEM_DLLS
        or lower.startswith("api-ms-win-")
        or lower.startswith("ext-ms-win-")
    )


def build_index(directory: Path) -> dict[str, Path]:
    index: dict[str, Path] = {}
    if not directory.is_dir():
        return index
    for entry in sorted(directory.iterdir()):
        if entry.is_file() and entry.suffix.lower() == ".dll":
            index[entry.name.lower()] = entry
    return index


def read_imports(objdump: str, path: Path) -> list[str]:
    result = subprocess.run(
        [objdump, "-p", str(path)],
        capture_output=True,
        text=True,
        check=False,
    )
    if result.returncode != 0:
        raise RuntimeError(
            f"objdump failed for {path}: {result.stderr.strip() or result.returncode}"
        )
    return [
        line.strip()
        for line in re.findall(r"DLL Name:\s*(\S+)", result.stdout)
        if line.strip()
    ]


def main() -> int:
    if len(sys.argv) < 4:
        print(
            f"usage: {sys.argv[0]} DEPLOY_DIR QT_BIN_DIR RUNTIME_DIR [EXTRA_DIR ...]",
            file=sys.stderr,
        )
        return 2

    deploy = Path(sys.argv[1]).resolve()
    search_dirs = [Path(arg).resolve() for arg in sys.argv[2:]]
    if not deploy.is_dir():
        print(f"error: deploy directory not found: {deploy}", file=sys.stderr)
        return 1

    objdump = os.environ.get("OBJDUMP") or os.environ.get("WIN_OBJDUMP") or "x86_64-w64-mingw32-objdump"
    indexes: dict[Path, dict[str, Path]] = {}
    for directory in search_dirs:
        indexes[directory] = build_index(directory)
    deploy_index = build_index(deploy)
    indexes[deploy] = deploy_index

    queue: list[Path] = sorted(
        path
        for path in deploy.rglob("*")
        if path.is_file() and path.suffix.lower() in {".exe", ".dll"}
    )
    seen: set[Path] = set()
    missing: dict[str, set[str]] = {}
    copied: list[str] = []
    crt_msvcrt: set[str] = set()
    crt_ucrt: set[str] = set()

    while queue:
        path = queue.pop(0)
        if path in seen:
            continue
        seen.add(path)
        relative = str(path.relative_to(deploy))
        for dll in read_imports(objdump, path):
            lower = dll.lower()
            if lower == "msvcrt.dll":
                crt_msvcrt.add(relative)
            elif lower == "ucrtbase.dll" or lower.startswith("api-ms-win-crt"):
                crt_ucrt.add(relative)
            if lower in deploy_index:
                dependency = deploy_index[lower]
                if dependency not in seen:
                    queue.append(dependency)
                continue
            source = None
            for directory, index in indexes.items():
                if lower in index:
                    source = index[lower]
                    break
            if source is None:
                if not is_system_dll(dll):
                    missing.setdefault(dll, set()).add(str(path.relative_to(deploy)))
                continue
            destination = deploy / source.name
            shutil.copy2(source, destination)
            deploy_index[lower] = destination
            indexes[deploy] = deploy_index
            copied.append(source.name)
            if destination not in seen:
                queue.append(destination)

    if missing:
        print("error: unresolved DLL imports in Windows deployment:", file=sys.stderr)
        for dll, importers in sorted(missing.items()):
            print(
                f"  {dll} <- {', '.join(sorted(importers))}",
                file=sys.stderr,
            )
        return 1

    if crt_msvcrt and crt_ucrt:
        print(
            "error: Windows deployment mixes MSVCRT and UCRT C runtimes; "
            "the executable and Qt must be built with the same CRT",
            file=sys.stderr,
        )
        print(
            "  msvcrt users: " + ", ".join(sorted(crt_msvcrt)[:12]),
            file=sys.stderr,
        )
        print(
            "  ucrt users: " + ", ".join(sorted(crt_ucrt)[:12]),
            file=sys.stderr,
        )
        return 1

    crt = "ucrt" if crt_ucrt else ("msvcrt" if crt_msvcrt else "unknown")
    print(
        f"resolved Windows runtime ({crt}): {len(seen)} PE files checked, "
        f"{len(copied)} DLLs copied"
    )
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
