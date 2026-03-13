//! RV32F — Single-Precision Floating-Point extension

use super::Instruction;
use crate::bus::Bus;
use crate::cpu::{Cpu, Exception};

// Instruction set
#[derive(Debug)]
pub enum Inst {
    // Load / store
    Flw {
        rd: usize,
        rs1: usize,
        imm: i32,
    },
    Fsw {
        rs1: usize,
        rs2: usize,
        imm: i32,
    },

    // Fused multiply add
    FmaddS {
        rd: usize,
        rs1: usize,
        rs2: usize,
        rs3: usize,
        rm: u32,
    },
    FmsubS {
        rd: usize,
        rs1: usize,
        rs2: usize,
        rs3: usize,
        rm: u32,
    },
    FnmsubS {
        rd: usize,
        rs1: usize,
        rs2: usize,
        rs3: usize,
        rm: u32,
    },
    FnmaddS {
        rd: usize,
        rs1: usize,
        rs2: usize,
        rs3: usize,
        rm: u32,
    },

    // Arithmetic
    FaddS {
        rd: usize,
        rs1: usize,
        rs2: usize,
        rm: u32,
    },
    FsubS {
        rd: usize,
        rs1: usize,
        rs2: usize,
        rm: u32,
    },
    FmulS {
        rd: usize,
        rs1: usize,
        rs2: usize,
        rm: u32,
    },
    FdivS {
        rd: usize,
        rs1: usize,
        rs2: usize,
        rm: u32,
    },
    FsqrtS {
        rd: usize,
        rs1: usize,
        rm: u32,
    },

    // Sign injection
    FsgnjS {
        rd: usize,
        rs1: usize,
        rs2: usize,
    },
    FsgnjnS {
        rd: usize,
        rs1: usize,
        rs2: usize,
    },
    FsgnjxS {
        rd: usize,
        rs1: usize,
        rs2: usize,
    },

    // Min / max
    FminS {
        rd: usize,
        rs1: usize,
        rs2: usize,
    },
    FmaxS {
        rd: usize,
        rs1: usize,
        rs2: usize,
    },

    // Conversions between float and int
    FcvtWS {
        rd: usize,
        rs1: usize,
        rm: u32,
    },
    FcvtWuS {
        rd: usize,
        rs1: usize,
        rm: u32,
    },
    FcvtSW {
        rd: usize,
        rs1: usize,
        rm: u32,
    },
    FcvtSwuS {
        rd: usize,
        rs1: usize,
        rm: u32,
    },

    // Move between int and float register files
    FmvXW {
        rd: usize,
        rs1: usize,
    },
    FmvWX {
        rd: usize,
        rs1: usize,
    },

    // Comparisons
    FeqS {
        rd: usize,
        rs1: usize,
        rs2: usize,
    },
    FltS {
        rd: usize,
        rs1: usize,
        rs2: usize,
    },
    FleS {
        rd: usize,
        rs1: usize,
        rs2: usize,
    },

    // Classify
    FclassS {
        rd: usize,
        rs1: usize,
    },
}

// Decode
pub fn try_decode(raw: u32) -> Option<Instruction> {
    let opcode = raw & 0x7F;
    let rd = ((raw >> 7) & 0x1F) as usize;
    let funct3 = (raw >> 12) & 0x07;
    let rs1 = ((raw >> 15) & 0x1F) as usize;
    let rs2 = ((raw >> 20) & 0x1F) as usize;
    let funct7 = (raw >> 25) & 0x7F;
    let rs3 = ((raw >> 27) & 0x1F) as usize;
    let rm = funct3; // rounding mode usually in funct3

    let inst = match opcode {
        0x07 if funct3 == 0b010 => Inst::Flw {
            rd,
            rs1,
            imm: (raw as i32) >> 20,
        },
        0x27 if funct3 == 0b010 => {
            let imm = (((raw >> 25) & 0x7F) << 5 | (raw >> 7) & 0x1F) as i32;
            let imm = (imm << 20) >> 20;
            Inst::Fsw { rs1, rs2, imm }
        }

        0x43 => Inst::FmaddS {
            rd,
            rs1,
            rs2,
            rs3,
            rm,
        },
        0x47 => Inst::FmsubS {
            rd,
            rs1,
            rs2,
            rs3,
            rm,
        },
        0x4B => Inst::FnmsubS {
            rd,
            rs1,
            rs2,
            rs3,
            rm,
        },
        0x4F => Inst::FnmaddS {
            rd,
            rs1,
            rs2,
            rs3,
            rm,
        },

        0x53 => match funct7 {
            0b0000000 => Inst::FaddS { rd, rs1, rs2, rm },
            0b0000100 => Inst::FsubS { rd, rs1, rs2, rm },
            0b0001000 => Inst::FmulS { rd, rs1, rs2, rm },
            0b0001100 => Inst::FdivS { rd, rs1, rs2, rm },
            0b0101100 => Inst::FsqrtS { rd, rs1, rm },
            0b0010000 => match funct3 {
                0b000 => Inst::FsgnjS { rd, rs1, rs2 },
                0b001 => Inst::FsgnjnS { rd, rs1, rs2 },
                0b010 => Inst::FsgnjxS { rd, rs1, rs2 },
                _ => return None,
            },
            0b0010100 => match funct3 {
                0b000 => Inst::FminS { rd, rs1, rs2 },
                0b001 => Inst::FmaxS { rd, rs1, rs2 },
                _ => return None,
            },
            0b1100000 => match rs2 {
                0b00000 => Inst::FcvtWS { rd, rs1, rm },
                0b00001 => Inst::FcvtWuS { rd, rs1, rm },
                _ => return None,
            },
            0b1101000 => match rs2 {
                0b00000 => Inst::FcvtSW { rd, rs1, rm },
                0b00001 => Inst::FcvtSwuS { rd, rs1, rm },
                _ => return None,
            },
            0b1110000 => match funct3 {
                0b000 => Inst::FmvXW { rd, rs1 },
                0b001 => Inst::FclassS { rd, rs1 },
                _ => return None,
            },
            0b1111000 => Inst::FmvWX { rd, rs1 },
            0b1010000 => match funct3 {
                0b010 => Inst::FeqS { rd, rs1, rs2 },
                0b001 => Inst::FltS { rd, rs1, rs2 },
                0b000 => Inst::FleS { rd, rs1, rs2 },
                _ => return None,
            },
            _ => return None,
        },

        _ => return None,
    };

    Some(Instruction::Rv32f(inst))
}

// Execute
// Need to add the 32 floating point registers in cpu (fregs)
// fn fget(cpu: &Cpu, i: usize) -> f32 { f32::from_bits(cpu.fregs[i]) }
// fn fset(cpu: &mut Cpu, i: usize, v: f32) { cpu.fregs[i] = v.to_bits() }

pub fn execute(inst: &Inst, _cpu: &mut Cpu, _bus: &mut Bus, _pc: u32) -> Result<u32, Exception> {
    match inst {
        Inst::Flw { .. } => todo!("RV32F: FLW"),
        Inst::Fsw { .. } => todo!("RV32F: FSW"),
        Inst::FmaddS { .. } => todo!("RV32F: FMADD.S"),
        Inst::FmsubS { .. } => todo!("RV32F: FMSUB.S"),
        Inst::FnmsubS { .. } => todo!("RV32F: FNMSUB.S"),
        Inst::FnmaddS { .. } => todo!("RV32F: FNMADD.S"),
        Inst::FaddS { .. } => todo!("RV32F: FADD.S"),
        Inst::FsubS { .. } => todo!("RV32F: FSUB.S"),
        Inst::FmulS { .. } => todo!("RV32F: FMUL.S"),
        Inst::FdivS { .. } => todo!("RV32F: FDIV.S"),
        Inst::FsqrtS { .. } => todo!("RV32F: FSQRT.S"),
        Inst::FsgnjS { .. } => todo!("RV32F: FSGNJ.S"),
        Inst::FsgnjnS { .. } => todo!("RV32F: FSGNJN.S"),
        Inst::FsgnjxS { .. } => todo!("RV32F: FSGNJX.S"),
        Inst::FminS { .. } => todo!("RV32F: FMIN.S"),
        Inst::FmaxS { .. } => todo!("RV32F: FMAX.S"),
        Inst::FcvtWS { .. } => todo!("RV32F: FCVT.W.S"),
        Inst::FcvtWuS { .. } => todo!("RV32F: FCVT.WU.S"),
        Inst::FcvtSW { .. } => todo!("RV32F: FCVT.S.W"),
        Inst::FcvtSwuS { .. } => todo!("RV32F: FCVT.S.WU"),
        Inst::FmvXW { .. } => todo!("RV32F: FMV.X.W"),
        Inst::FmvWX { .. } => todo!("RV32F: FMV.W.X"),
        Inst::FeqS { .. } => todo!("RV32F: FEQ.S"),
        Inst::FltS { .. } => todo!("RV32F: FLT.S"),
        Inst::FleS { .. } => todo!("RV32F: FLE.S"),
        Inst::FclassS { .. } => todo!("RV32F: FCLASS.S"),
    }
}
