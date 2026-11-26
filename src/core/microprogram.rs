use std::collections::HashMap;

use crate::core::{
    microop::MicroOp::{self, *},
    opcodes::*,
};

/// Builds the opcode -> microsteps table.
pub fn build() -> HashMap<u8, Vec<Vec<MicroOp>>> {
    let mut microprogram = HashMap::new();

    // NOP
    microprogram.insert(
        get_opcode_as_u8(&Opcodes::NOP),
        fetch_sequence().into_iter().chain(clr_sequence()).collect(),
    );

    // LDA: fetch, read the operand, load A
    microprogram.insert(
        get_opcode_as_u8(&Opcodes::LDA),
        fetch_sequence()
            .into_iter()
            .chain(read_ram_sequence())
            .chain(vec![vec![MdrOut, AIn]])
            .chain(clr_sequence())
            .collect(),
    );

    // LDB
    microprogram.insert(
        get_opcode_as_u8(&Opcodes::LDB),
        fetch_sequence()
            .into_iter()
            .chain(read_ram_sequence())
            .chain(vec![vec![MdrOut, BIn]])
            .chain(clr_sequence())
            .collect(),
    );

    // LDC
    microprogram.insert(
        get_opcode_as_u8(&Opcodes::LDC),
        fetch_sequence()
            .into_iter()
            .chain(read_ram_sequence())
            .chain(vec![vec![MdrOut, CIn]])
            .chain(clr_sequence())
            .collect(),
    );

    // LDT
    microprogram.insert(
        get_opcode_as_u8(&Opcodes::LDT),
        fetch_sequence()
            .into_iter()
            .chain(read_ram_sequence())
            .chain(vec![vec![MdrOut, TmpIn]])
            .chain(clr_sequence())
            .collect(),
    );

    // JMP: the two operand bytes are the 16-bit target
    microprogram.insert(
        get_opcode_as_u8(&Opcodes::JMP),
        fetch_sequence()
            .into_iter()
            .chain(read_ram_sequence())
            .chain(vec![vec![MdrOut, TmpIn]])
            .chain(read_ram_sequence())
            .chain(vec![vec![TmpOut, PclIn], vec![MdrOut, PchIn]])
            .chain(clr_sequence())
            .collect(),
    );

    // LDAA: the two operand bytes are a pointer, then load A from that address
    microprogram.insert(
        get_opcode_as_u8(&Opcodes::LDAA),
        fetch_sequence()
            .into_iter()
            .chain(read_ram_sequence())
            .chain(vec![vec![MdrOut, TmpIn]])
            .chain(read_ram_sequence())
            .chain(vec![vec![TmpOut, MarlIn], vec![MdrOut, MarhIn]])
            .chain(vec![vec![RamOut, MdrIn]])
            .chain(vec![vec![MdrOut, AIn]])
            .chain(clr_sequence())
            .collect(),
    );

    microprogram
}

pub fn fetch_sequence() -> Vec<Vec<MicroOp>> {
    vec![
        vec![PcOut, MarIn],
        vec![RamOut, MdrIn],
        vec![MdrOut, IrIn, PcInc],
    ]
}

pub fn read_ram_sequence() -> Vec<Vec<MicroOp>> {
    vec![vec![PcOut, MarIn], vec![RamOut, MdrIn, PcInc]]
}

pub fn read_ram_sequence_no_inc() -> Vec<Vec<MicroOp>> {
    vec![vec![PcOut, MarIn], vec![RamOut, MdrIn]]
}

pub fn clr_sequence() -> Vec<Vec<MicroOp>> {
    vec![vec![Clr]]
}
