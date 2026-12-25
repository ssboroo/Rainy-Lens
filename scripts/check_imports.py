"""Fail if a Windows PE imports non-system DLLs that stock PCs may lack."""
from __future__ import annotations

import argparse
import struct
import sys
from pathlib import Path

SYSTEM_DLLS = {
    "advapi32.dll",
    "bcrypt.dll",
    "bcryptprimitives.dll",
    "combase.dll",
    "comctl32.dll",
    "comdlg32.dll",
    "crypt32.dll",
    "dwmapi.dll",
    "gdi32.dll",
    "imm32.dll",
    "kernel32.dll",
    "msvcrt.dll",
    "ntdll.dll",
    "ole32.dll",
    "oleaut32.dll",
    "rpcrt4.dll",
    "sechost.dll",
    "setupapi.dll",
    "shell32.dll",
    "shlwapi.dll",
    "user32.dll",
    "uxtheme.dll",
    "version.dll",
    "winhttp.dll",
    "winmm.dll",
    "ws2_32.dll",
}
FORBIDDEN_PREFIXES = (
    "libgcc",
    "libwinpthread",
    "libstdc++",
    "vcruntime",
    "msvcp",
    "concrt",
    "vcomp",
)


def _u16(data: bytes, off: int) -> int:
    return struct.unpack_from("<H", data, off)[0]


def _u32(data: bytes, off: int) -> int:
    return struct.unpack_from("<I", data, off)[0]


def pe_imports(path: Path) -> list[str]:
    data = path.read_bytes()
    if data[:2] != b"MZ":
        raise ValueError(f"{path} is not a PE file")
    pe = _u32(data, 0x3C)
    if data[pe : pe + 4] != b"PE\0\0":
        raise ValueError(f"{path} has no PE header")
    magic = _u16(data, pe + 24)
    if magic == 0x10B:
        dd_off = pe + 24 + 96
    elif magic == 0x20B:
        dd_off = pe + 24 + 112
    else:
        raise ValueError(f"{path} has unknown optional header magic {magic:#x}")
    import_rva = _u32(data, dd_off + 8)
    if import_rva == 0:
        return []
    nsec = _u16(data, pe + 6)
    opt_size = _u16(data, pe + 20)
    sec_off = pe + 24 + opt_size
    sections = []
    for i in range(nsec):
        off = sec_off + i * 40
        va = _u32(data, off + 12)
        raw_size = _u32(data, off + 16)
        raw_ptr = _u32(data, off + 20)
        vsize = _u32(data, off + 8)
        sections.append((va, max(vsize, raw_size), raw_ptr))

    def rva_to_off(rva: int) -> int:
        for va, size, raw in sections:
            if va <= rva < va + size:
                return raw + (rva - va)
        raise ValueError(f"RVA {rva:#x} not in any section of {path}")

    names = []
    desc = rva_to_off(import_rva)
    while True:
        name_rva = _u32(data, desc + 12)
        if name_rva == 0 and _u32(data, desc) == 0:
            break
        name_off = rva_to_off(name_rva)
        end = data.index(b"\0", name_off)
        names.append(data[name_off:end].decode("ascii", "replace"))
        desc += 20
    return names


def is_system_dll(name: str) -> bool:
    lower = name.lower()
    if lower in SYSTEM_DLLS:
        return True
    return lower.startswith("api-ms-win-") or lower.startswith("ext-ms-")


def problems(path: Path) -> list[str]:
    found = []
    for dll in pe_imports(path):
        lower = dll.lower()
        if any(lower.startswith(prefix) for prefix in FORBIDDEN_PREFIXES):
            found.append(dll)
        elif not is_system_dll(dll):
            found.append(dll)
    return found


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("binaries", nargs="+", type=Path)
    args = parser.parse_args(argv)
    failed = False
    for binary in args.binaries:
        dlls = pe_imports(binary)
        print(f"{binary}: {', '.join(dlls) if dlls else '(no imports)'}")
        bad = problems(binary)
        if bad:
            failed = True
            print(f"UNBUNDLED DLLS in {binary}: {', '.join(bad)}", file=sys.stderr)
    return 1 if failed else 0


if __name__ == "__main__":
    raise SystemExit(main())
