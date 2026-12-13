"""Check an Android title.so against the host contract (docs/ANALYSIS.md section 7).

Rules mirror Zakuroishi NativeLibrary.java:12-29, 86-94 (ABI 4..8, required exports,
no recomp_fastmem, generation 6 current) plus tools/build-title link flags
(arm64, 16 KiB page alignment). Reads the ELF directly; never loads or runs it.
Stdlib only. Usage: python -I scripts/check-title-so.py <title.so>
"""
import struct
import sys

ABI_MIN, ABI_MAX, GENERATION = 4, 8, 6
REQUIRED = ["recomp_abi", "recomp_entries", "recomp_entry_count", "recomp_modules", "recomp_module_count"]
FORBIDDEN = ["recomp_fastmem"]
EM_AARCH64, ET_DYN, PT_LOAD, PT_DYNAMIC, DT_NEEDED, DT_STRTAB = 183, 3, 1, 2, 1, 5
SHT_DYNSYM = 11


def main(path):
    data = open(path, "rb").read()
    fails, notes = [], []
    if data[:4] != b"\x7fELF" or data[4] != 2 or data[5] != 1:
        print("FAIL not a 64-bit little-endian ELF")
        return 1
    e_type, e_machine = struct.unpack_from("<HH", data, 16)
    e_phoff, e_shoff = struct.unpack_from("<QQ", data, 32)
    e_phentsize, e_phnum, e_shentsize, e_shnum = struct.unpack_from("<HHHH", data, 54)
    if e_machine != EM_AARCH64:
        fails.append("machine %d, expected AArch64 (183)" % e_machine)
    if e_type != ET_DYN:
        fails.append("ELF type %d, expected shared object (3)" % e_type)

    loads, dynamic = [], None
    for i in range(e_phnum):
        p_type, _, p_offset, p_vaddr, _, p_filesz, _, p_align = struct.unpack_from("<IIQQQQQQ", data, e_phoff + i * e_phentsize)
        if p_type == PT_LOAD:
            loads.append((p_vaddr, p_offset, p_filesz, p_align))
        elif p_type == PT_DYNAMIC:
            dynamic = (p_offset, p_filesz)
    small = [a for (_, _, _, a) in loads if a < 16384]
    if small:
        fails.append("PT_LOAD alignment %s, expected >= 16384 (-z max-page-size=16384)" % small)
    notes.append("PT_LOAD segments: %d, alignment %s" % (len(loads), sorted({a for (_, _, _, a) in loads})))

    def at_vaddr(vaddr, size):
        for v, off, fsz, _ in loads:
            if v <= vaddr and vaddr + size <= v + fsz:
                return data[off + vaddr - v: off + vaddr - v + size]
        return None

    # dynamic symbols
    sections = [struct.unpack_from("<IIQQQQIIQQ", data, e_shoff + i * e_shentsize) for i in range(e_shnum)]
    symbols, undefined = {}, []
    for sh in sections:
        if sh[1] != SHT_DYNSYM:
            continue
        strtab = sections[sh[6]]
        for j in range(sh[5] // 24):
            st_name, st_info, _, st_shndx, st_value, st_size = struct.unpack_from("<IBBHQQ", data, sh[4] + j * 24)
            if not st_name:
                continue
            name_at = strtab[4] + st_name
            name = data[name_at:data.index(b"\0", name_at)].decode()
            if st_shndx == 0:
                undefined.append(name)
            else:
                symbols[name] = (st_value, st_size)

    for name in REQUIRED:
        if name not in symbols:
            fails.append("missing export %s" % name)
    for name in FORBIDDEN:
        if name in symbols:
            fails.append("exports %s (Pocket Native fastmem ABI, rejected by the host)" % name)

    def u32(name):
        if name not in symbols:
            return None
        raw = at_vaddr(symbols[name][0], 4)
        return struct.unpack("<I", raw)[0] if raw else None

    abi, gen = u32("recomp_abi"), u32("recomp_generation")
    if abi is None or not (ABI_MIN <= abi <= ABI_MAX):
        fails.append("recomp_abi %s, host accepts %d..%d" % (abi, ABI_MIN, ABI_MAX))
    notes.append("recomp_abi %s, recomp_generation %s%s" % (abi, gen, "" if gen == GENERATION else " (host flags < %d as outdated)" % GENERATION))
    notes.append("recomp_entry_count %s, recomp_module_count %s" % (u32("recomp_entry_count"), u32("recomp_module_count")))

    needed = []
    if dynamic:
        entries = [struct.unpack_from("<qQ", data, dynamic[0] + k * 16) for k in range(dynamic[1] // 16)]
        strtab_vaddr = next((v for (t, v) in entries if t == DT_STRTAB), None)
        for t, v in entries:
            if t == DT_NEEDED and strtab_vaddr is not None:
                raw = at_vaddr(strtab_vaddr + v, 256) or b""
                needed.append(raw.split(b"\0")[0].decode())
    notes.append("DT_NEEDED: %s" % ", ".join(needed))
    notes.append("undefined symbols (%d): %s" % (len(undefined), ", ".join(sorted(undefined)[:40]) + (" ..." if len(undefined) > 40 else "")))
    notes.append("size: %.1f MB" % (len(data) / 1e6))

    for n in notes:
        print("info", n)
    for f in fails:
        print("FAIL", f)
    print("OK: title.so meets the host contract" if not fails else "title.so does NOT meet the host contract")
    return 1 if fails else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1]))
