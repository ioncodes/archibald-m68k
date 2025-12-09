use core::marker::ConstParamTy;

use crate::Instruction;

#[derive(Debug, PartialEq, Eq, ConstParamTy)]
pub enum Direction {
    Left,
    Right,
}

#[derive(Debug, PartialEq, Eq, ConstParamTy)]
pub enum AddressingMode {
    DataRegister,
    AddressRegister,
    Address,
    AddressWithPostincrement,
    AddressWithPredecrement,
    AddressWithDisplacement,
    AddressWithIndex,
    ProgramCounterWithDisplacement,
    ProgramCounterWithIndex,
    AbsoluteShort,
    AbsoluteLong,
    Immediate,
}

#[derive(Debug, PartialEq, Eq, ConstParamTy)]
pub enum ShiftType {
    Logical,
    Arithmetic,
    Rotate,
}

pub const fn decode_addressing_mode(m_bits: u8, x_bits: u8) -> AddressingMode {
    match m_bits {
        0b000 => AddressingMode::DataRegister,
        0b001 => AddressingMode::AddressRegister,
        0b010 => AddressingMode::Address,
        0b011 => AddressingMode::AddressWithPostincrement,
        0b100 => AddressingMode::AddressWithPredecrement,
        0b101 => AddressingMode::AddressWithDisplacement,
        0b110 => AddressingMode::AddressWithIndex,
        0b111 => match x_bits {
            0b010 => AddressingMode::ProgramCounterWithDisplacement,
            0b011 => AddressingMode::ProgramCounterWithIndex,
            0b000 => AddressingMode::AbsoluteShort,
            0b001 => AddressingMode::AbsoluteLong,
            0b100 => AddressingMode::Immediate,
            _ => AddressingMode::DataRegister,
        },
        _ => AddressingMode::DataRegister,
    }
}

pub fn shift<const T: ShiftType, const D: Direction, const M: AddressingMode, const X: u8>(
    _ctx: &mut (),
    _opcode: Instruction,
) {
    println!("Shift: Type={:?}, Direction={:?}, Mode={:?}, X={})", T, D, M, X);
}
