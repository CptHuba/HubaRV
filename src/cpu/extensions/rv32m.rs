//! RV32M — Integer Multiply/Divide extension

use super::Instruction;
use crate::bus::Bus;
use crate::cpu::{Cpu, Exception};

// Instruction set
#[derive(Debug)]
pub enum Inst {
    Mul { rd: usize, rs1: usize, rs2: usize }, 
    Mulh { rd: usize, rs1: usize, rs2: usize },
    Mulhsu { rd: usize, rs1: usize, rs2: usize },
    Mulhu { rd: usize, rs1: usize, rs2: usize },
    Div { rd: usize, rs1: usize, rs2: usize },
    Divu { rd: usize, rs1: usize, rs2: usize },
    Rem { rd: usize, rs1: usize, rs2: usize }, 
    Remu { rd: usize, rs1: usize, rs2: usize },
}

// Decode

pub fn try_decode(raw: u32) -> Option<Instruction> {
    let opcode = raw & 0x7F;
    let funct7 = (raw >> 25) & 0x7F;

    if opcode != 0b0110011 || funct7 != 0b0000001 {
        return None;
    }

    let rd = ((raw >> 7) & 0x1F) as usize;
    let funct3 = (raw >> 12) & 0x07;
    let rs1 = ((raw >> 15) & 0x1F) as usize;
    let rs2 = ((raw >> 20) & 0x1F) as usize;

    let inst = match funct3 {
        0b000 => Inst::Mul { rd, rs1, rs2 },
        0b001 => Inst::Mulh { rd, rs1, rs2 },
        0b010 => Inst::Mulhsu { rd, rs1, rs2 },
        0b011 => Inst::Mulhu { rd, rs1, rs2 },
        0b100 => Inst::Div { rd, rs1, rs2 },
        0b101 => Inst::Divu { rd, rs1, rs2 },
        0b110 => Inst::Rem { rd, rs1, rs2 },
        0b111 => Inst::Remu { rd, rs1, rs2 },
        _ => return None,
    };

    Some(Instruction::Rv32m(inst))
}

// Execute
pub fn execute(inst: &Inst, cpu: &mut Cpu, _bus: &mut Bus, pc: u32) -> Result<u32, Exception> {
    match inst {
        Inst::Mul { rd, rs1, rs2 } => {
            cpu.set_reg(*rd, cpu.reg(*rs1) * cpu.reg(*rs2));
            Ok(pc.wrapping_add(4))
        }

        Inst::Mulh { rd, rs1, rs2 } => {
            let product = cpu.reg(*rs1) as i32 as i64 * cpu.reg(*rs2) as i32 as i64;
            cpu.set_reg(*rd, (product >> 32) as u32);
            Ok(pc.wrapping_add(4))
        }

        Inst::Mulhsu { rd, rs1, rs2 } => {
            todo!()
        }

        Inst::Mulhu { rd, rs1, rs2 } => {
            todo!()
        }

        Inst::Div { rd, rs1, rs2 } => {
            todo!()
        }

        Inst::Divu { rd, rs1, rs2 } => {
            todo!()
        }

        Inst::Rem { rd, rs1, rs2 } => {
            todo!()
        }

        Inst::Remu { rd, rs1, rs2 } => {
            todo!()
        }
    }
}
