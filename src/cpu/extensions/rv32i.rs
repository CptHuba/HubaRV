use super::Instruction;
use crate::bus::Bus;
use crate::cpu::{Cpu, Exception};

//Instruction set

#[derive(Debug)]
pub enum Inst {
    // R-type
    Add { rd: usize, rs1: usize, rs2: usize },
    Sub { rd: usize, rs1: usize, rs2: usize },
    Sll { rd: usize, rs1: usize, rs2: usize },
    Slt { rd: usize, rs1: usize, rs2: usize },
    Sltu { rd: usize, rs1: usize, rs2: usize },
    Xor { rd: usize, rs1: usize, rs2: usize },
    Srl { rd: usize, rs1: usize, rs2: usize },
    Sra { rd: usize, rs1: usize, rs2: usize },
    Or { rd: usize, rs1: usize, rs2: usize },
    And { rd: usize, rs1: usize, rs2: usize },

    // I-type
    Addi { rd: usize, rs1: usize, imm: i32 },
    Slti { rd: usize, rs1: usize, imm: i32 },
    Sltiu { rd: usize, rs1: usize, imm: i32 },
    Xori { rd: usize, rs1: usize, imm: i32 },
    Ori { rd: usize, rs1: usize, imm: i32 },
    Andi { rd: usize, rs1: usize, imm: i32 },
    Slli { rd: usize, rs1: usize, shamt: u32 },
    Srli { rd: usize, rs1: usize, shamt: u32 },
    Srai { rd: usize, rs1: usize, shamt: u32 },

    // Loads
    Lb { rd: usize, rs1: usize, imm: i32 },
    Lh { rd: usize, rs1: usize, imm: i32 },
    Lw { rd: usize, rs1: usize, imm: i32 },
    Lbu { rd: usize, rs1: usize, imm: i32 },
    Lhu { rd: usize, rs1: usize, imm: i32 },

    // Stores
    Sb { rs1: usize, rs2: usize, imm: i32 },
    Sh { rs1: usize, rs2: usize, imm: i32 },
    Sw { rs1: usize, rs2: usize, imm: i32 },

    // Branches
    Beq { rs1: usize, rs2: usize, imm: i32 },
    Bne { rs1: usize, rs2: usize, imm: i32 },
    Blt { rs1: usize, rs2: usize, imm: i32 },
    Bge { rs1: usize, rs2: usize, imm: i32 },
    Bltu { rs1: usize, rs2: usize, imm: i32 },
    Bgeu { rs1: usize, rs2: usize, imm: i32 },

    // U-type
    Lui { rd: usize, imm: u32 },
    Auipc { rd: usize, imm: u32 },

    // Jumps
    Jal { rd: usize, imm: i32 },
    Jalr { rd: usize, rs1: usize, imm: i32 },

    // System
    Ecall,
    Ebreak,
    Fence, // memory ordering (NOP)
}

//Decode

pub fn try_decode(raw: u32) -> Option<Instruction> {
    let opcode = raw & 0x7F;
    let rd = ((raw >> 7) & 0x1F) as usize;
    let funct3 = (raw >> 12) & 0x07;
    let rs1 = ((raw >> 15) & 0x1F) as usize;
    let rs2 = ((raw >> 20) & 0x1F) as usize;
    let funct7 = (raw >> 25) & 0x7F;

    let inst = match opcode {
        0b0110111 => Inst::Lui {
            rd,
            imm: imm_u(raw),
        },
        0b0010111 => Inst::Auipc {
            rd,
            imm: imm_u(raw),
        },
        0b1101111 => Inst::Jal {
            rd,
            imm: imm_j(raw),
        },
        0b1100111 => Inst::Jalr {
            rd,
            rs1,
            imm: imm_i(raw),
        },

        0b1100011 => match funct3 {
            0b000 => Inst::Beq {
                rs1,
                rs2,
                imm: imm_b(raw),
            },
            0b001 => Inst::Bne {
                rs1,
                rs2,
                imm: imm_b(raw),
            },
            0b100 => Inst::Blt {
                rs1,
                rs2,
                imm: imm_b(raw),
            },
            0b101 => Inst::Bge {
                rs1,
                rs2,
                imm: imm_b(raw),
            },
            0b110 => Inst::Bltu {
                rs1,
                rs2,
                imm: imm_b(raw),
            },
            0b111 => Inst::Bgeu {
                rs1,
                rs2,
                imm: imm_b(raw),
            },
            _ => return None,
        },

        0b0000011 => match funct3 {
            0b000 => Inst::Lb {
                rd,
                rs1,
                imm: imm_i(raw),
            },
            0b001 => Inst::Lh {
                rd,
                rs1,
                imm: imm_i(raw),
            },
            0b010 => Inst::Lw {
                rd,
                rs1,
                imm: imm_i(raw),
            },
            0b100 => Inst::Lbu {
                rd,
                rs1,
                imm: imm_i(raw),
            },
            0b101 => Inst::Lhu {
                rd,
                rs1,
                imm: imm_i(raw),
            },
            _ => return None,
        },

        0b0100011 => match funct3 {
            0b000 => Inst::Sb {
                rs1,
                rs2,
                imm: imm_s(raw),
            },
            0b001 => Inst::Sh {
                rs1,
                rs2,
                imm: imm_s(raw),
            },
            0b010 => Inst::Sw {
                rs1,
                rs2,
                imm: imm_s(raw),
            },
            _ => return None,
        },

        0b0010011 => match funct3 {
            0b000 => Inst::Addi {
                rd,
                rs1,
                imm: imm_i(raw),
            },
            0b010 => Inst::Slti {
                rd,
                rs1,
                imm: imm_i(raw),
            },
            0b011 => Inst::Sltiu {
                rd,
                rs1,
                imm: imm_i(raw),
            },
            0b100 => Inst::Xori {
                rd,
                rs1,
                imm: imm_i(raw),
            },
            0b110 => Inst::Ori {
                rd,
                rs1,
                imm: imm_i(raw),
            },
            0b111 => Inst::Andi {
                rd,
                rs1,
                imm: imm_i(raw),
            },
            0b001 => Inst::Slli {
                rd,
                rs1,
                shamt: rs2 as u32,
            },
            0b101 => match funct7 {
                0b0000000 => Inst::Srli {
                    rd,
                    rs1,
                    shamt: rs2 as u32,
                },
                0b0100000 => Inst::Srai {
                    rd,
                    rs1,
                    shamt: rs2 as u32,
                },
                _ => return None,
            },
            _ => return None,
        },

        // R-type: funct7=0b0000001 is RV32M
        0b0110011 if funct7 != 0b0000001 => match (funct3, funct7) {
            (0b000, 0b0000000) => Inst::Add { rd, rs1, rs2 },
            (0b000, 0b0100000) => Inst::Sub { rd, rs1, rs2 },
            (0b001, 0b0000000) => Inst::Sll { rd, rs1, rs2 },
            (0b010, 0b0000000) => Inst::Slt { rd, rs1, rs2 },
            (0b011, 0b0000000) => Inst::Sltu { rd, rs1, rs2 },
            (0b100, 0b0000000) => Inst::Xor { rd, rs1, rs2 },
            (0b101, 0b0000000) => Inst::Srl { rd, rs1, rs2 },
            (0b101, 0b0100000) => Inst::Sra { rd, rs1, rs2 },
            (0b110, 0b0000000) => Inst::Or { rd, rs1, rs2 },
            (0b111, 0b0000000) => Inst::And { rd, rs1, rs2 },
            _ => return None,
        },

        0b0001111 => Inst::Fence,

        // ECALL / EBREAK funct3=000, csr field encodes which
        0b1110011 if funct3 == 0b000 => match (raw >> 20) & 0xFFF {
            0x000 => Inst::Ecall,
            0x001 => Inst::Ebreak,
            _ => return None,
        },

        _ => return None,
    };

    Some(Instruction::Rv32i(inst))
}

//Execute

pub fn execute(inst: &Inst, cpu: &mut Cpu, bus: &mut Bus, pc: u32) -> Result<u32, Exception> {
    match inst {
        Inst::Lui { rd, imm } => {
            cpu.set_reg(*rd, *imm);
            Ok(pc.wrapping_add(4))
        }

        Inst::Auipc { rd, imm } => {
            cpu.set_reg(*rd, pc.wrapping_add(*imm));
            Ok(pc.wrapping_add(4))
        }

        Inst::Jal { rd, imm } => {
            cpu.set_reg(*rd, pc.wrapping_add(4));
            Ok(pc.wrapping_add(*imm as u32))
        }

        Inst::Jalr { rd, rs1, imm } => {
            let base = cpu.reg(*rs1); // read rs1 BEFORE writing rd (handles rd == rs1)
            cpu.set_reg(*rd, pc.wrapping_add(4));
            Ok(base.wrapping_add(*imm as u32) & !1)
        }

        Inst::Beq { rs1, rs2, imm } => Ok(if cpu.reg(*rs1) == cpu.reg(*rs2) { pc.wrapping_add(*imm as u32) } else { pc.wrapping_add(4) }),
        Inst::Bne { rs1, rs2, imm } => Ok(if cpu.reg(*rs1) != cpu.reg(*rs2) { pc.wrapping_add(*imm as u32) } else { pc.wrapping_add(4) }),
        Inst::Blt { rs1, rs2, imm } => Ok(if (cpu.reg(*rs1) as i32) < (cpu.reg(*rs2) as i32) { pc.wrapping_add(*imm as u32) } else { pc.wrapping_add(4) }),
        Inst::Bge { rs1, rs2, imm } => Ok(if (cpu.reg(*rs1) as i32) >= (cpu.reg(*rs2) as i32) { pc.wrapping_add(*imm as u32) } else { pc.wrapping_add(4) }),
        Inst::Bltu { rs1, rs2, imm } => Ok(if cpu.reg(*rs1) < cpu.reg(*rs2) { pc.wrapping_add(*imm as u32) } else { pc.wrapping_add(4) }),
        Inst::Bgeu { rs1, rs2, imm } => Ok(if cpu.reg(*rs1) >= cpu.reg(*rs2) { pc.wrapping_add(*imm as u32) } else { pc.wrapping_add(4) }),

        Inst::Lb { rd, rs1, imm } => {
            let v = bus.load8(cpu.reg(*rs1).wrapping_add(*imm as u32))? as i8 as i32 as u32;
            cpu.set_reg(*rd, v);
            Ok(pc.wrapping_add(4))
        }
        Inst::Lh { rd, rs1, imm } => {
            let v = bus.load16(cpu.reg(*rs1).wrapping_add(*imm as u32))? as i16 as i32 as u32;
            cpu.set_reg(*rd, v);
            Ok(pc.wrapping_add(4))
        }
        Inst::Lw { rd, rs1, imm } => {
            let v = bus.load32(cpu.reg(*rs1).wrapping_add(*imm as u32))?;
            cpu.set_reg(*rd, v);
            Ok(pc.wrapping_add(4))
        }
        Inst::Lbu { rd, rs1, imm } => {
            let v = bus.load8(cpu.reg(*rs1).wrapping_add(*imm as u32))? as u32;
            cpu.set_reg(*rd, v);
            Ok(pc.wrapping_add(4))
        }
        Inst::Lhu { rd, rs1, imm } => {
            let v = bus.load16(cpu.reg(*rs1).wrapping_add(*imm as u32))? as u32;
            cpu.set_reg(*rd, v);
            Ok(pc.wrapping_add(4))
        }

        Inst::Sb { rs1, rs2, imm } => {
            bus.store8(cpu.reg(*rs1).wrapping_add(*imm as u32), cpu.reg(*rs2) as u8)?;
            Ok(pc.wrapping_add(4))
        }
        Inst::Sh { rs1, rs2, imm } => {
            bus.store16(cpu.reg(*rs1).wrapping_add(*imm as u32), cpu.reg(*rs2) as u16)?;
            Ok(pc.wrapping_add(4))
        }
        Inst::Sw { rs1, rs2, imm } => {
            bus.store32(cpu.reg(*rs1).wrapping_add(*imm as u32), cpu.reg(*rs2))?;
            Ok(pc.wrapping_add(4))
        }

        Inst::Addi { rd, rs1, imm } => {
            cpu.set_reg(*rd, cpu.reg(*rs1).wrapping_add(*imm as u32));
            Ok(pc.wrapping_add(4))
        }
        Inst::Slti { rd, rs1, imm } => {
            cpu.set_reg(*rd, ((cpu.reg(*rs1) as i32) < *imm) as u32);
            Ok(pc.wrapping_add(4))
        }
        Inst::Sltiu { rd, rs1, imm } => {
            cpu.set_reg(*rd, (cpu.reg(*rs1) < (*imm as u32)) as u32);
            Ok(pc.wrapping_add(4))
        }
        Inst::Xori { rd, rs1, imm } => {
            cpu.set_reg(*rd, cpu.reg(*rs1) ^ (*imm as u32));
            Ok(pc.wrapping_add(4))
        }
        Inst::Ori { rd, rs1, imm } => {
            cpu.set_reg(*rd, cpu.reg(*rs1) | (*imm as u32));
            Ok(pc.wrapping_add(4))
        }
        Inst::Andi { rd, rs1, imm } => {
            cpu.set_reg(*rd, cpu.reg(*rs1) & (*imm as u32));
            Ok(pc.wrapping_add(4))
        }
        Inst::Slli { rd, rs1, shamt } => {
            cpu.set_reg(*rd, cpu.reg(*rs1) << shamt);
            Ok(pc.wrapping_add(4))
        }
        Inst::Srli { rd, rs1, shamt } => {
            cpu.set_reg(*rd, cpu.reg(*rs1) >> shamt);
            Ok(pc.wrapping_add(4))
        }
        Inst::Srai { rd, rs1, shamt } => {
            cpu.set_reg(*rd, ((cpu.reg(*rs1) as i32) >> shamt) as u32);
            Ok(pc.wrapping_add(4))
        }

        Inst::Add { rd, rs1, rs2 } => {
            cpu.set_reg(*rd, cpu.reg(*rs1).wrapping_add(cpu.reg(*rs2)));
            Ok(pc.wrapping_add(4))
        }
        Inst::Sub { rd, rs1, rs2 } => {
            cpu.set_reg(*rd, cpu.reg(*rs1).wrapping_sub(cpu.reg(*rs2)));
            Ok(pc.wrapping_add(4))
        }
        Inst::Sll { rd, rs1, rs2 } => {
            cpu.set_reg(*rd, cpu.reg(*rs1) << (cpu.reg(*rs2) & 0x1F));
            Ok(pc.wrapping_add(4))
        }
        Inst::Slt { rd, rs1, rs2 } => {
            cpu.set_reg(
                *rd,
                ((cpu.reg(*rs1) as i32) < (cpu.reg(*rs2) as i32)) as u32,
            );
            Ok(pc.wrapping_add(4))
        }
        Inst::Sltu { rd, rs1, rs2 } => {
            cpu.set_reg(*rd, (cpu.reg(*rs1) < cpu.reg(*rs2)) as u32);
            Ok(pc.wrapping_add(4))
        }
        Inst::Xor { rd, rs1, rs2 } => {
            cpu.set_reg(*rd, cpu.reg(*rs1) ^ cpu.reg(*rs2));
            Ok(pc.wrapping_add(4))
        }
        Inst::Srl { rd, rs1, rs2 } => {
            cpu.set_reg(*rd, cpu.reg(*rs1) >> (cpu.reg(*rs2) & 0x1F));
            Ok(pc.wrapping_add(4))
        }
        Inst::Sra { rd, rs1, rs2 } => {
            cpu.set_reg(
                *rd,
                ((cpu.reg(*rs1) as i32) >> (cpu.reg(*rs2) & 0x1F)) as u32,
            );
            Ok(pc.wrapping_add(4))
        }
        Inst::Or { rd, rs1, rs2 } => {
            cpu.set_reg(*rd, cpu.reg(*rs1) | cpu.reg(*rs2));
            Ok(pc.wrapping_add(4))
        }
        Inst::And { rd, rs1, rs2 } => {
            cpu.set_reg(*rd, cpu.reg(*rs1) & cpu.reg(*rs2));
            Ok(pc.wrapping_add(4))
        }

        Inst::Fence => Ok(pc.wrapping_add(4)),
        Inst::Ecall => Err(Exception::Ecall),
        Inst::Ebreak => Err(Exception::Ebreak),
    }
}

// ── Immediate helpers ─────────────────────────────────────────────────────────

fn imm_i(raw: u32) -> i32 {
    (raw as i32) >> 20
}

fn imm_s(raw: u32) -> i32 {
    let hi = (raw >> 25) & 0x7F;
    let lo = (raw >> 7) & 0x1F;
    (((hi << 5) | lo) << 20) as i32 >> 20
}

fn imm_b(raw: u32) -> i32 {
    let imm = ((raw >> 31) & 1) << 12
        | ((raw >> 7) & 1) << 11
        | ((raw >> 25) & 0x3F) << 5
        | ((raw >> 8) & 0xF) << 1;
    (imm << 19) as i32 >> 19
}

fn imm_j(raw: u32) -> i32 {
    let imm = ((raw >> 31) & 1) << 20
        | ((raw >> 12) & 0xFF) << 12
        | ((raw >> 20) & 1) << 11
        | ((raw >> 21) & 0x3FF) << 1;
    (imm << 11) as i32 >> 11
}

fn imm_u(raw: u32) -> u32 {
    raw & 0xFFFF_F000
}
