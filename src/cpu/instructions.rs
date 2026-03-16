use crate::bus::Bus;
use crate::cpu::{Cpu, Exception};


#[derive(Debug, Clone, Copy)]
pub struct Instruction {
    pub raw: u32,
    pub opcode: u8,
    pub rd: usize,
    pub funct3: u8,
    pub rs1: usize,
    pub rs2: usize,
    pub funct7: u8,
}

#[inline(always)]
fn imm_i(raw: u32) -> i32 {
    (raw as i32) >> 20
}

#[inline(always)]
fn imm_s(raw: u32) -> i32 {
    let hi = (raw >> 25) & 0x7F;
    let lo = (raw >> 7) & 0x1F;
    (((hi << 5) | lo) << 20) as i32 >> 20
}

#[inline(always)]
fn imm_b(raw: u32) -> i32 {
    let imm = ((raw >> 31) & 1) << 12
        | ((raw >> 7) & 1) << 11
        | ((raw >> 25) & 0x3F) << 5
        | ((raw >> 8) & 0xF) << 1;
    (imm << 19) as i32 >> 19
}

#[inline(always)]
fn imm_u(raw: u32) -> i32 {
    (raw & 0xFFFFF000) as i32
}

#[inline(always)]
fn imm_j(raw: u32) -> i32 {
    let imm = ((raw >> 31) & 1) << 20
        | ((raw >> 12) & 0xFF) << 12
        | ((raw >> 20) & 1) << 11
        | ((raw >> 21) & 0x3FF) << 1;
    (imm << 11) as i32 >> 11
}

#[inline(always)]
pub fn decode(raw: u32) -> Instruction {
    Instruction {
        raw,
        opcode: (raw & 0x7F) as u8,
        rd: ((raw >> 7) & 0x1F) as usize,
        funct3: ((raw >> 12) & 0x07) as u8,
        rs1: ((raw >> 15) & 0x1F) as usize,
        rs2: ((raw >> 20) & 0x1F) as usize,
        funct7: ((raw >> 25) & 0x7F) as u8,
    }
}

impl Instruction {
    #[inline(always)]
    pub fn execute(&self, cpu: &mut Cpu, bus: &mut Bus, pc: u32) -> Result<u32, Exception> {
        let rd = self.rd;
        let rs1 = self.rs1;
        let rs2 = self.rs2;
        let raw = self.raw;
        let next = pc.wrapping_add(4);

        match self.opcode {
            // LUI
            0b0110111 => {
                cpu.set_reg(rd, imm_u(raw) as u32);
                Ok(next)
            }
            // AUIPC
            0b0010111 => {
                cpu.set_reg(rd, pc.wrapping_add(imm_u(raw) as u32));
                Ok(next)
            }
            // JAL
            0b1101111 => {
                cpu.set_reg(rd, next);
                Ok(pc.wrapping_add(imm_j(raw) as u32))
            }
            // JALR
            0b1100111 => {
                let base = cpu.reg(rs1);
                cpu.set_reg(rd, next);
                Ok(base.wrapping_add(imm_i(raw) as u32) & !1)
            }
            // Branches
            0b1100011 => {
                let a = cpu.reg(rs1);
                let b = cpu.reg(rs2);
                let taken = match self.funct3 {
                    0b000 => a == b,                   // BEQ
                    0b001 => a != b,                   // BNE
                    0b100 => (a as i32) < (b as i32),  // BLT
                    0b101 => (a as i32) >= (b as i32), // BGE
                    0b110 => a < b,                    // BLTU
                    0b111 => a >= b,                   // BGEU
                    _ => return Err(Exception::IllegalInstruction(raw)),
                };
                Ok(if taken {
                    pc.wrapping_add(imm_b(raw) as u32)
                } else {
                    next
                })
            }
            // Loads
            0b0000011 => {
                let imm = imm_i(raw);
                let addr = cpu.reg(rs1).wrapping_add(imm as u32);
                let val = match self.funct3 {
                    0b000 => bus.load8(addr)? as i8 as i32 as u32,   // LB
                    0b001 => bus.load16(addr)? as i16 as i32 as u32, // LH
                    0b010 => bus.load32(addr)?,                      // LW
                    0b100 => bus.load8(addr)? as u32,                // LBU
                    0b101 => bus.load16(addr)? as u32,               // LHU
                    _ => return Err(Exception::IllegalInstruction(raw)),
                };
                cpu.set_reg(rd, val);
                Ok(next)
            }
            // Stores
            0b0100011 => {
                let imm = imm_s(raw);
                let addr = cpu.reg(rs1).wrapping_add(imm as u32);
                match self.funct3 {
                    0b000 => bus.store8(addr, cpu.reg(rs2) as u8)?, // SB
                    0b001 => bus.store16(addr, cpu.reg(rs2) as u16)?, // SH
                    0b010 => bus.store32(addr, cpu.reg(rs2))?,      // SW
                    _ => return Err(Exception::IllegalInstruction(raw)),
                }
                Ok(next)
            }
            // I-type ALU
            0b0010011 => {
                let a = cpu.reg(rs1);
                let imm = imm_i(raw);
                let result = match self.funct3 {
                    0b000 => a.wrapping_add(imm as u32), // ADDI
                    0b010 => ((a as i32) < imm) as u32,  // SLTI
                    0b011 => (a < (imm as u32)) as u32,  // SLTIU
                    0b100 => a ^ (imm as u32),           // XORI
                    0b110 => a | (imm as u32),           // ORI
                    0b111 => a & (imm as u32),           // ANDI
                    0b001 => a << (rs2 as u32),          // SLLI (shamt in rs2 field)
                    0b101 => match self.funct7 {
                        0b0000000 => a >> (rs2 as u32),                   // SRLI
                        0b0100000 => ((a as i32) >> (rs2 as u32)) as u32, // SRAI
                        _ => return Err(Exception::IllegalInstruction(raw)),
                    },
                    _ => return Err(Exception::IllegalInstruction(raw)),
                };
                cpu.set_reg(rd, result);
                Ok(next)
            }
            // R-type ALU
            0b0110011 => {
                let a = cpu.reg(rs1);
                let b = cpu.reg(rs2);
                let result = match self.funct7 {
                    // RV32M
                    0b0000001 => match self.funct3 {
                        0b000 => a.wrapping_mul(b), // MUL
                        0b001 => {
                            let p = a as i32 as i64 * b as i32 as i64;
                            (p >> 32) as u32
                        } // MULH
                        0b010 => {
                            let p = a as i32 as i64 * b as u64 as i64;
                            (p >> 32) as u32
                        } // MULHSU
                        0b011 => {
                            let p = a as u64 * b as u64;
                            (p >> 32) as u32
                        } // MULHU
                        0b100 => {
                            // DIV
                            let sa = a as i32;
                            let sb = b as i32;
                            if sb == 0 {
                                -1i32 as u32
                            } else if sa == i32::MIN && sb == -1 {
                                i32::MIN as u32
                            } else {
                                (sa / sb) as u32
                            }
                        }
                        0b101 => {
                            if b == 0 {
                                0xFFFFFFFF
                            } else {
                                a / b
                            }
                        } // DIVU
                        0b110 => {
                            // REM
                            let sa = a as i32;
                            let sb = b as i32;
                            if sb == 0 {
                                a
                            } else if sa == i32::MIN && sb == -1 {
                                0
                            } else {
                                (sa % sb) as u32
                            }
                        }
                        0b111 => {
                            if b == 0 {
                                a
                            } else {
                                a % b
                            }
                        } // REMU
                        _ => return Err(Exception::IllegalInstruction(raw)),
                    },
                    // RV32I
                    _ => match (self.funct3, self.funct7) {
                        (0b000, 0b0000000) => a.wrapping_add(b), // ADD
                        (0b000, 0b0100000) => a.wrapping_sub(b), // SUB
                        (0b001, 0b0000000) => a << (b & 0x1F),   // SLL
                        (0b010, 0b0000000) => ((a as i32) < (b as i32)) as u32, // SLT
                        (0b011, 0b0000000) => (a < b) as u32,    // SLTU
                        (0b100, 0b0000000) => a ^ b,             // XOR
                        (0b101, 0b0000000) => a >> (b & 0x1F),   // SRL
                        (0b101, 0b0100000) => ((a as i32) >> (b & 0x1F)) as u32, // SRA
                        (0b110, 0b0000000) => a | b,             // OR
                        (0b111, 0b0000000) => a & b,             // AND
                        _ => return Err(Exception::IllegalInstruction(raw)),
                    },
                };
                cpu.set_reg(rd, result);
                Ok(next)
            }
            // FENCE
            0b0001111 => Ok(next),
            // SYSTEM (ECALL/EBREAK/Zicsr)
            0b1110011 => {
                let imm = imm_i(raw);
                match self.funct3 {
                    0b000 => match (imm as u32) & 0xFFF {
                        0x000 => Err(Exception::Ecall),
                        0x001 => Err(Exception::Ebreak),
                        0x302 => Ok(cpu.read_csr(0x341)), // MRET
                        _ => Err(Exception::IllegalInstruction(raw)),
                    },
                    // Zicsr
                    0b001 => {
                        // CSRRW
                        let csr = (imm as u32 & 0xFFF) as usize;
                        let old = cpu.read_csr(csr);
                        cpu.write_csr(csr, cpu.reg(rs1));
                        cpu.set_reg(rd, old);
                        Ok(next)
                    }
                    0b010 => {
                        // CSRRS
                        let csr = (imm as u32 & 0xFFF) as usize;
                        let old = cpu.read_csr(csr);
                        if rs1 != 0 {
                            cpu.write_csr(csr, old | cpu.reg(rs1));
                        }
                        cpu.set_reg(rd, old);
                        Ok(next)
                    }
                    0b011 => {
                        // CSRRC
                        let csr = (imm as u32 & 0xFFF) as usize;
                        let old = cpu.read_csr(csr);
                        if rs1 != 0 {
                            cpu.write_csr(csr, old & !cpu.reg(rs1));
                        }
                        cpu.set_reg(rd, old);
                        Ok(next)
                    }
                    0b101 => {
                        // CSRRWI
                        let csr = (imm as u32 & 0xFFF) as usize;
                        let old = cpu.read_csr(csr);
                        cpu.write_csr(csr, rs1 as u32);
                        cpu.set_reg(rd, old);
                        Ok(next)
                    }
                    0b110 => {
                        // CSRRSI
                        let csr = (imm as u32 & 0xFFF) as usize;
                        let old = cpu.read_csr(csr);
                        if rs1 != 0 {
                            cpu.write_csr(csr, old | rs1 as u32);
                        }
                        cpu.set_reg(rd, old);
                        Ok(next)
                    }
                    0b111 => {
                        // CSRRCI
                        let csr = (imm as u32 & 0xFFF) as usize;
                        let old = cpu.read_csr(csr);
                        if rs1 != 0 {
                            cpu.write_csr(csr, old & !(rs1 as u32));
                        }
                        cpu.set_reg(rd, old);
                        Ok(next)
                    }
                    _ => Err(Exception::IllegalInstruction(raw)),
                }
            }
            // RV32A, ignore release/acquire because single core
            // When going multicore, update
            0b0101111 => {
                let funct5 = self.funct7 >> 2;
                match funct5 {
                    0b00010 => { // LR.W
                        let addr = cpu.reg(rs1);
                        let val = bus.load32(addr)?;
                        cpu.reservation = Some(addr);
                        cpu.set_reg(rd, val);
                        Ok(next)
                    }
                    0b00011 => { // SC.W
                        let addr = cpu.reg(rs1);
                        if cpu.reservation == Some(addr) {
                            bus.store32(addr, cpu.reg(rs2))?;
                            cpu.set_reg(rd, 0); // success
                            cpu.reservation = None;
                        } else {
                            cpu.set_reg(rd, 1); // failure
                        }
                        Ok(next)
                    }
                    0b00001 => { // AMOSWAP.W
                        let addr = cpu.reg(rs1);
                        let old = bus.load32(addr)?;
                        bus.store32(addr, cpu.reg(rs2))?;
                        cpu.set_reg(rd, old);
                        Ok(next)
                    }
                    0b00000 => { // AMOADD.W
                        let addr = cpu.reg(rs1);
                        let old = bus.load32(addr)?;
                        bus.store32(addr, old.wrapping_add(cpu.reg(rs2)))?;
                        cpu.set_reg(rd, old);
                        Ok(next)
                    }
                    0b00100 => { // AMOXOR.W
                        let addr = cpu.reg(rs1);
                        let old = bus.load32(addr)?;
                        bus.store32(addr, old ^ cpu.reg(rs2))?;
                        cpu.set_reg(rd, old);
                        Ok(next)
                    }
                    0b01100 => { // AMOAND.W
                        let addr = cpu.reg(rs1);
                        let old = bus.load32(addr)?;
                        bus.store32(addr, old & cpu.reg(rs2))?;
                        cpu.set_reg(rd, old);
                        Ok(next)
                    }
                    0b01000 => { // AMOOR.W
                        let addr = cpu.reg(rs1);
                        let old = bus.load32(addr)?;
                        bus.store32(addr, old | cpu.reg(rs2))?;
                        cpu.set_reg(rd, old);
                        Ok(next)
                    }
                    0b10000 => { // AMOMIN.W
                        let addr = cpu.reg(rs1);
                        let old = bus.load32(addr)?;
                        let val = (old as i32).min(cpu.reg(rs2) as i32) as u32;
                        bus.store32(addr, val)?;
                        cpu.set_reg(rd, old);
                        Ok(next)
                    }
                    0b10100 => { // AMOMAX.W
                        let addr = cpu.reg(rs1);
                        let old = bus.load32(addr)?;
                        let val = (old as i32).max(cpu.reg(rs2) as i32) as u32;
                        bus.store32(addr, val)?;
                        cpu.set_reg(rd, old);
                        Ok(next)
                    }
                    0b11000 => { // AMOMINU.W
                        let addr = cpu.reg(rs1);
                        let old = bus.load32(addr)?;
                        bus.store32(addr, old.min(cpu.reg(rs2)))?;
                        cpu.set_reg(rd, old);
                        Ok(next)
                    }
                    0b11100 => { // AMOMAXU.W
                        let addr = cpu.reg(rs1);
                        let old = bus.load32(addr)?;
                        bus.store32(addr, old.max(cpu.reg(rs2)))?;
                        cpu.set_reg(rd, old);
                        Ok(next)
                    }
                    _ => Err(Exception::IllegalInstruction(raw)),
                }
            }
            _ => Err(Exception::IllegalInstruction(raw)),
        }
    }
}
