pub mod rv32a;
pub mod rv32f;
mod rv32i;
pub mod rv32m;
mod zicsr;

use crate::bus::Bus;
use crate::cpu::{Cpu, Exception};

/// One decoded instruction, tagged by which extension it belongs to
#[derive(Debug)]
pub enum Instruction {
    Rv32i(rv32i::Inst),
    Zicsr(zicsr::Inst),
    Rv32m(rv32m::Inst),
    Rv32a(rv32a::Inst),
    Rv32f(rv32f::Inst),
}

/// Decode a raw 32-bit instruction word
/// Extensions are tried in priority order M/A/F share opcodes with base,
/// so they must be checked first
pub fn decode(raw: u32) -> Result<Instruction, Exception> {
    None.or_else(|| rv32m::try_decode(raw))
        .or_else(|| rv32a::try_decode(raw))
        .or_else(|| rv32f::try_decode(raw))
        .or_else(|| zicsr::try_decode(raw))
        .or_else(|| rv32i::try_decode(raw))
        .ok_or(Exception::IllegalInstruction(raw))
}

impl Instruction {
    pub fn execute(&self, cpu: &mut Cpu, bus: &mut Bus, pc: u32) -> Result<u32, Exception> {
        match self {
            Instruction::Rv32i(inst) => rv32i::execute(inst, cpu, bus, pc),
            Instruction::Zicsr(inst) => zicsr::execute(inst, cpu, bus, pc),
            Instruction::Rv32m(inst) => rv32m::execute(inst, cpu, bus, pc),
            Instruction::Rv32a(inst) => rv32a::execute(inst, cpu, bus, pc),
            Instruction::Rv32f(inst) => rv32f::execute(inst, cpu, bus, pc),
        }
    }
}
