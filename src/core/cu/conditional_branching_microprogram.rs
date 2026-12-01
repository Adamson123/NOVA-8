use std::collections::HashMap;

use crate::core::{
    cpu::MicroOp::{self, *},
    cu::{
        get_opcode_as_u8,
        utils::{
            clr_sequence, fetch_sequence, load_data_from_mem_into_tr_sequence, read_ram_sequence,
        },
        Opcodes,
    },
};

pub fn build_conditional_branching_microprogram() -> HashMap<u8, Vec<Vec<MicroOp>>> {
    let mut microprogram: HashMap<u8, Vec<Vec<MicroOp>>> = HashMap::new();

    microprogram.insert(
        get_opcode_as_u8(&Opcodes::JZ),
        load_data_from_mem_into_tr_sequence()
            .into_iter()
            .chain(read_ram_sequence())
            .chain(vec![
                vec![TrOut, PclLoadIfZero],
                vec![MdrOut, PchLoadIfZero],
            ])
            .chain(clr_sequence())
            .collect(),
    );

    microprogram.insert(
        get_opcode_as_u8(&Opcodes::JNZ),
        load_data_from_mem_into_tr_sequence()
            .into_iter()
            .chain(read_ram_sequence())
            .chain(vec![
                vec![TrOut, PclLoadIfNotZero],
                vec![MdrOut, PchLoadIfNotZero],
            ])
            .chain(clr_sequence())
            .collect(),
    );

    microprogram.insert(
        get_opcode_as_u8(&Opcodes::JC),
        load_data_from_mem_into_tr_sequence()
            .into_iter()
            .chain(read_ram_sequence())
            .chain(vec![
                vec![TrOut, PclLoadIfCarry],
                vec![MdrOut, PchLoadIfCarry],
            ])
            .chain(clr_sequence())
            .collect(),
    );

    microprogram.insert(
        get_opcode_as_u8(&Opcodes::JNC),
        load_data_from_mem_into_tr_sequence()
            .into_iter()
            .chain(read_ram_sequence())
            .chain(vec![
                vec![TrOut, PclLoadIfNotCarry],
                vec![MdrOut, PchLoadIfNotCarry],
            ])
            .chain(clr_sequence())
            .collect(),
    );

    microprogram
}
