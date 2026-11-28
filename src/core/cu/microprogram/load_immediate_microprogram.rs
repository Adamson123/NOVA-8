use std::collections::HashMap;

use crate::core::{
    cpu::microop::MicroOp::{self, self::*},
    microprogram::utils::{clr_sequence, fetch_sequence, read_ram_sequence},
    opcodes::{get_opcode_as_u8, Opcodes},
};

pub fn build_load_immediate_microprogram() -> HashMap<u8, Vec<Vec<MicroOp>>> {
    let mut microprogram = HashMap::new();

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

    microprogram
}
