#![feature(adt_const_params)]

mod m68k;

#[repr(transparent)]
pub struct Instruction(u16);

impl Instruction {
    pub fn x(&self) -> u8 {
        (self.0 & 0b111) as u8
    }
}

impl From<Instruction> for u16 {
    fn from(instr: Instruction) -> u16 {
        instr.0
    }
}

archibald::instruction_table! {
    type Opcode = u16;

    handler_opcode = Instruction;
    dispatcher = m68k_dispatch;
    context = ();

    "1110'001d'11mm'mxxx" => m68k::shift<{t}, {d}, {m}, {x}> where {
        t: m68k::ShiftType = m68k::ShiftType::Logical,
        d: m68k::Direction = { 0 => Left, 1 => Right },
        m: m68k::AddressingMode = m68k::decode_addressing_mode(m, x)
    };
}

fn main() {
    m68k_dispatch(&mut (), 0b1110001011000000u16);
}
