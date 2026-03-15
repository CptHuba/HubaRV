pub mod instructions;

pub struct Cpu {
    pub regs: [u32; 32], // x0..x31  (x0 hardwired to 0)
    pub pc: u32,
    pub csrs: [u32; 4096], // CSR file (12-bit address space)
    pub fregs: [u32; 32],
}

impl Cpu {
    pub fn new(entry: u32) -> Self {
        let mut regs = [0u32; 32];
        regs[2] = crate::bus::DRAM_BASE + crate::bus::DRAM_SIZE; // x2 = stack pointer
        Self {
            regs,
            pc: entry,
            csrs: [0u32; 4096],
            fregs: [0u32; 32],
        }
    }

    pub fn reg(&self, idx: usize) -> u32 {
        self.regs[idx] // x0 stays 0 because set_reg guards writes
    }

    pub fn set_reg(&mut self, idx: usize, val: u32) {
        if idx != 0 {
            //prevent x0 to be changed (hardwired 0)
            self.regs[idx] = val;
        }
    }

    pub fn freg(&self, idx: usize) -> u32 {
        self.fregs[idx]
    }

    pub fn set_freg(&mut self, idx: usize, val: u32) {
        self.fregs[idx] = val;
    }

    pub fn read_csr(&self, csr: usize) -> u32 {
        match csr {
            0x001 => self.csrs[0x003] & 0x1F,       // fflags = fcsr[4:0]
            0x002 => (self.csrs[0x003] >> 5) & 0x7, // frm = fcsr[7:5]
            0xf14 => 0,                             // mhartid always 0 (single core)
            _ => self.csrs[csr],
        }
    }

    pub fn write_csr(&mut self, csr: usize, val: u32) {
        match csr {
            0x001 => self.csrs[0x003] = (self.csrs[0x003] & !0x1F) | (val & 0x1F), // fflags
            0x002 => self.csrs[0x003] = (self.csrs[0x003] & !0xE0) | ((val & 0x7) << 5), // frm
            0x003 => self.csrs[0x003] = val & 0xFF,                                // fcsr
            0xf14 => {} // mhartid read-only
            _ => self.csrs[csr] = val,
        }
    }

    pub fn step(&mut self, bus: &mut crate::bus::Bus) -> Result<(), Exception> {
        let raw = bus.load32(self.pc)?;
        let inst = instructions::decode(raw);
        let next_pc = inst.execute(self, bus, self.pc)?;
        self.pc = next_pc;
        Ok(())
    }
}

#[derive(Debug)]
pub enum Exception {
    IllegalInstruction(u32),
    LoadAccessFault(u32),
    StoreAccessFault(u32),
    Ecall,
    Ebreak,
}
