/// Minimal ELF32 loader
/// Loads PT_LOAD segments into the bus and finds the 'tohost' symbol address
/// Also finds the entry point for PC to start execution, and begin_signature
/// end_signature mark the region where RISCOF arch-tests write their results

pub struct ElfInfo {
    pub entry: u32,
    pub tohost_addr: Option<u32>,
    pub begin_signature: Option<u32>,
    pub end_signature: Option<u32>,
}

fn u16_at(data: &[u8], off: usize) -> u16 {
    u16::from_le_bytes([data[off], data[off + 1]])
}

fn u32_at(data: &[u8], off: usize) -> u32 {
    u32::from_le_bytes(data[off..off + 4].try_into().unwrap())
}

fn read_cstr(data: &[u8], off: usize) -> &str {
    let end = data[off..].iter().position(|&b| b == 0).unwrap_or(0);
    std::str::from_utf8(&data[off..off + end]).unwrap_or("")
}

pub fn load(data: &[u8], bus: &mut crate::bus::Bus) -> Result<ElfInfo, String> {
    if data.len() < 52 || &data[0..4] != b"\x7fELF" {
        return Err("not an ELF file".into());
    }
    if data[4] != 1 {
        return Err("only ELF32 supported".into());
    }

    let entry = u32_at(data, 24);
    let phoff = u32_at(data, 28) as usize;
    let shoff = u32_at(data, 32) as usize;
    let phentsize = u16_at(data, 42) as usize;
    let phnum = u16_at(data, 44) as usize;
    let shentsize = u16_at(data, 46) as usize;
    let shnum = u16_at(data, 48) as usize;

    // Load all PT_LOAD segments into DRAM
    for i in 0..phnum {
        let ph = phoff + i * phentsize;
        let p_type = u32_at(data, ph + 0);
        let p_offset = u32_at(data, ph + 4) as usize;
        let p_paddr = u32_at(data, ph + 12);
        let p_filesz = u32_at(data, ph + 16) as usize;

        if p_type == 1 && p_filesz > 0 {
            bus.load_segment(p_paddr, &data[p_offset..p_offset + p_filesz])
                .map_err(|e| format!("segment 0x{:08x}: {}", p_paddr, e))?;
        }
    }

    let tohost_addr = find_symbol(data, shoff, shentsize, shnum, "tohost");
    let begin_signature = find_symbol(data, shoff, shentsize, shnum, "begin_signature");
    let end_signature = find_symbol(data, shoff, shentsize, shnum, "end_signature");

    Ok(ElfInfo {
        entry,
        tohost_addr,
        begin_signature,
        end_signature,
    })
}

fn find_symbol(
    data: &[u8],
    shoff: usize,
    shentsize: usize,
    shnum: usize,
    name: &str,
) -> Option<u32> {
    for i in 0..shnum {
        let sh = shoff + i * shentsize;
        let sh_type = u32_at(data, sh + 4);

        if sh_type != 2 {
            continue;
        } // SHT_SYMTAB

        let sh_offset = u32_at(data, sh + 16) as usize;
        let sh_size = u32_at(data, sh + 20) as usize;
        let strtab_idx = u32_at(data, sh + 24) as usize; // sh_link = index of strtab section

        let strtab_sh = shoff + strtab_idx * shentsize;
        let strtab_off = u32_at(data, strtab_sh + 16) as usize;

        let num_syms = sh_size / 16; // each Elf32_Sym is 16 bytes
        for j in 0..num_syms {
            let sym = sh_offset + j * 16;
            let st_name = u32_at(data, sym + 0) as usize;
            let st_value = u32_at(data, sym + 4);

            if read_cstr(data, strtab_off + st_name) == name {
                return Some(st_value);
            }
        }
    }
    None
}
