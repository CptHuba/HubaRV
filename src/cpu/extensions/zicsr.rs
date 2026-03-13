use super::Instruction;
use crate::bus::Bus;
use crate::cpu::{Cpu, Exception};

// Instruction set

#[derive(Debug)]
pub enum Inst {
    Csrrw { rd: usize, rs1: usize, csr: usize },
    Csrrs { rd: usize, rs1: usize, csr: usize },
    Csrrc { rd: usize, rs1: usize, csr: usize },
    Csrrwi { rd: usize, uimm: u32, csr: usize },
    Csrrsi { rd: usize, uimm: u32, csr: usize },
    Csrrci { rd: usize, uimm: u32, csr: usize },
    Mret,
}

// Decode
pub fn try_decode(raw: u32) -> Option<Instruction> {
    if raw & 0x7F != 0b1110011 {
        return None;
    }

    let rd = ((raw >> 7) & 0x1F) as usize;
    let funct3 = (raw >> 12) & 0x07;
    let rs1 = ((raw >> 15) & 0x1F) as usize;
    let csr = ((raw >> 20) & 0xFFF) as usize;
    let uimm = rs1 as u32;

    let inst = match funct3 {
        0b000 => match csr {
            0x302 => Inst::Mret,
            _ => return None, // ECALL/EBREAK handled by rv32i
        },
        0b001 => Inst::Csrrw { rd, rs1, csr },
        0b010 => Inst::Csrrs { rd, rs1, csr },
        0b011 => Inst::Csrrc { rd, rs1, csr },
        0b101 => Inst::Csrrwi { rd, uimm, csr },
        0b110 => Inst::Csrrsi { rd, uimm, csr },
        0b111 => Inst::Csrrci { rd, uimm, csr },
        _ => return None,
    };

    Some(Instruction::Zicsr(inst))
}

// Execut

pub fn execute(inst: &Inst, cpu: &mut Cpu, _bus: &mut Bus, pc: u32) -> Result<u32, Exception> {
    match inst {
        Inst::Mret => Ok(cpu.read_csr(0x341)), // restore PC from mepc

        Inst::Csrrw { rd, rs1, csr } => {
            let old = cpu.read_csr(*csr);
            cpu.write_csr(*csr, cpu.reg(*rs1));
            cpu.set_reg(*rd, old);
            Ok(pc.wrapping_add(4))
        }

        Inst::Csrrs { rd, rs1, csr } => {
            let old = cpu.read_csr(*csr);
            if *rs1 != 0 {
                cpu.write_csr(*csr, old | cpu.reg(*rs1));
            }
            cpu.set_reg(*rd, old);
            Ok(pc.wrapping_add(4))
        }

        Inst::Csrrc { rd, rs1, csr } => {
            let old = cpu.read_csr(*csr);
            if *rs1 != 0 {
                cpu.write_csr(*csr, old & !cpu.reg(*rs1));
            }
            cpu.set_reg(*rd, old);
            Ok(pc.wrapping_add(4))
        }

        Inst::Csrrwi { rd, uimm, csr } => {
            let old = cpu.read_csr(*csr);
            cpu.write_csr(*csr, *uimm);
            cpu.set_reg(*rd, old);
            Ok(pc.wrapping_add(4))
        }

        Inst::Csrrsi { rd, uimm, csr } => {
            let old = cpu.read_csr(*csr);
            if *uimm != 0 {
                cpu.write_csr(*csr, old | *uimm);
            }
            cpu.set_reg(*rd, old);
            Ok(pc.wrapping_add(4))
        }

        Inst::Csrrci { rd, uimm, csr } => {
            let old = cpu.read_csr(*csr);
            if *uimm != 0 {
                cpu.write_csr(*csr, old & !*uimm);
            }
            cpu.set_reg(*rd, old);
            Ok(pc.wrapping_add(4))
        }
    }
}
