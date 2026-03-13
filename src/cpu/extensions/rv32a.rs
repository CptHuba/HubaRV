//! RV32A — Atomic Memory Operations extension
use super::Instruction;
use crate::bus::Bus;
use crate::cpu::{Cpu, Exception};

// Instruction set

#[derive(Debug)]
pub enum Inst {
    LrW { rd: usize, rs1: usize },
    ScW { rd: usize, rs1: usize, rs2: usize },
    AmoswapW { rd: usize, rs1: usize, rs2: usize },
    AmoaddW { rd: usize, rs1: usize, rs2: usize },
    AmoxorW { rd: usize, rs1: usize, rs2: usize },
    AmoandW { rd: usize, rs1: usize, rs2: usize },
    AmoorW { rd: usize, rs1: usize, rs2: usize },
    AmominW { rd: usize, rs1: usize, rs2: usize },
    AmomaxW { rd: usize, rs1: usize, rs2: usize }, 
    AmominuW { rd: usize, rs1: usize, rs2: usize },
    AmomaxuW { rd: usize, rs1: usize, rs2: usize },
}

// Decode

pub fn try_decode(raw: u32) -> Option<Instruction> {
    if raw & 0x7F != 0b0101111 {
        return None;
    }
    if (raw >> 12) & 0x7 != 0b010 {
        return None;
    } // only word W variants for RV32A

    let rd = ((raw >> 7) & 0x1F) as usize;
    let rs1 = ((raw >> 15) & 0x1F) as usize;
    let rs2 = ((raw >> 20) & 0x1F) as usize;
    let funct5 = (raw >> 27) & 0x1F;

    let inst = match funct5 {
        0b00010 => Inst::LrW { rd, rs1 },
        0b00011 => Inst::ScW { rd, rs1, rs2 },
        0b00001 => Inst::AmoswapW { rd, rs1, rs2 },
        0b00000 => Inst::AmoaddW { rd, rs1, rs2 },
        0b00100 => Inst::AmoxorW { rd, rs1, rs2 },
        0b01100 => Inst::AmoandW { rd, rs1, rs2 },
        0b01000 => Inst::AmoorW { rd, rs1, rs2 },
        0b10000 => Inst::AmominW { rd, rs1, rs2 },
        0b10100 => Inst::AmomaxW { rd, rs1, rs2 },
        0b11000 => Inst::AmominuW { rd, rs1, rs2 },
        0b11100 => Inst::AmomaxuW { rd, rs1, rs2 },
        _ => return None,
    };

    Some(Instruction::Rv32a(inst))
}

//Execute
pub fn execute(inst: &Inst, cpu: &mut Cpu, bus: &mut Bus, pc: u32) -> Result<u32, Exception> {
    match inst {
        Inst::LrW { rd, rs1 } => {
            todo!()
        }

        Inst::ScW { rd, rs1, rs2 } => {
            todo!()
        }

        Inst::AmoswapW { rd, rs1, rs2 } => {
            todo!()
        }

        Inst::AmoaddW { rd, rs1, rs2 } => {
            todo!()
        }

        Inst::AmoxorW { rd, rs1, rs2 } => {
            todo!()
        }

        Inst::AmoandW { rd, rs1, rs2 } => {
            todo!()
        }

        Inst::AmoorW { rd, rs1, rs2 } => {
            todo!()
        }

        Inst::AmominW { rd, rs1, rs2 } => {
            todo!()
        }

        Inst::AmomaxW { rd, rs1, rs2 } => {
            todo!()
        }

        Inst::AmominuW { rd, rs1, rs2 } => {
            todo!()
        }

        Inst::AmomaxuW { rd, rs1, rs2 } => {
            todo!()
        }
    }
}
