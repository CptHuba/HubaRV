use crate::cpu::Exception;

pub const DRAM_BASE: u32 = 0x8000_0000;
pub const DRAM_SIZE: u32 = 128 * 1024 * 1024; // 128 MB

pub struct Bus {
    pub dram: Vec<u8>,
}

impl Bus {
    pub fn new(program: Vec<u8>) -> Self {
        let mut dram = vec![0u8; DRAM_SIZE as usize];
        dram[..program.len()].copy_from_slice(&program);
        Self { dram }
    }

    fn idx(&self, addr: u32) -> Option<usize> {
        if (DRAM_BASE..DRAM_BASE + DRAM_SIZE).contains(&addr) {
            Some((addr - DRAM_BASE) as usize)
        } else {
            None
        }
    }

    pub fn load8(&self, addr: u32) -> Result<u8, Exception> {
        let i = self.idx(addr).ok_or(Exception::LoadAccessFault(addr))?;
        Ok(self.dram[i])
    }

    pub fn load16(&self, addr: u32) -> Result<u16, Exception> {
        let i = self.idx(addr).ok_or(Exception::LoadAccessFault(addr))?;
        Ok(u16::from_le_bytes([self.dram[i], self.dram[i + 1]]))
    }

    pub fn load32(&self, addr: u32) -> Result<u32, Exception> {
        let i = self.idx(addr).ok_or(Exception::LoadAccessFault(addr))?;
        Ok(u32::from_le_bytes([
            self.dram[i],
            self.dram[i + 1],
            self.dram[i + 2],
            self.dram[i + 3],
        ]))
    }

    pub fn store8(&mut self, addr: u32, val: u8) -> Result<(), Exception> {
        let i = self.idx(addr).ok_or(Exception::StoreAccessFault(addr))?;
        self.dram[i] = val;
        Ok(())
    }

    pub fn store16(&mut self, addr: u32, val: u16) -> Result<(), Exception> {
        let i = self.idx(addr).ok_or(Exception::StoreAccessFault(addr))?;
        let bytes = val.to_le_bytes();
        self.dram[i] = bytes[0];
        self.dram[i + 1] = bytes[1];
        Ok(())
    }

    pub fn store32(&mut self, addr: u32, val: u32) -> Result<(), Exception> {
        let i = self.idx(addr).ok_or(Exception::StoreAccessFault(addr))?;
        self.dram[i..i + 4].copy_from_slice(&val.to_le_bytes());
        Ok(())
    }

    /// Copy a byte slice into DRAM at the given physical address (used by ELF loader)
    pub fn load_segment(&mut self, addr: u32, data: &[u8]) -> Result<(), String> {
        let start = self
            .idx(addr)
            .ok_or_else(|| format!("address 0x{:08x} out of DRAM range", addr))?;
        let end = start + data.len();
        if end > self.dram.len() {
            return Err("segment overflows DRAM".to_string());
        }
        self.dram[start..end].copy_from_slice(data);
        Ok(())
    }
}
