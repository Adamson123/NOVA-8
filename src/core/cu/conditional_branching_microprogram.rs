use std::collections::HashMap;

use crate::computer::MicroOp::{self, self::*};
use crate::core::cu::Opcodes::*;
use crate::core::cu::{
    get_opcode_as_u8,
    utils::{clr_sequence, load_data_from_mem_into_tr_sequence, read_ram_sequence},
    Opcodes,
};

pub fn build_conditional_branching_microprogram() -> HashMap<u8, Vec<Vec<MicroOp>>> {
    let mut microprogram: HashMap<u8, Vec<Vec<MicroOp>>> = HashMap::new();

    microprogram.insert(
        get_opcode_as_u8(Opcodes::JZ),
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
        get_opcode_as_u8(Opcodes::JNZ),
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
        get_opcode_as_u8(Opcodes::JC),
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
        get_opcode_as_u8(Opcodes::JNC),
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

    microprogram.insert(
        get_opcode_as_u8(JLT),
        load_data_from_mem_into_tr_sequence()
            .into_iter()
            .chain(read_ram_sequence())
            .chain(vec![
                vec![TrOut, PclLoadIfLess],
                vec![MdrOut, PchLoadIfLess],
            ])
            .chain(clr_sequence())
            .collect(),
    );

    microprogram.insert(
        get_opcode_as_u8(JGE),
        load_data_from_mem_into_tr_sequence()
            .into_iter()
            .chain(read_ram_sequence())
            .chain(vec![
                vec![TrOut, PclLoadIfGreaterEqual],
                vec![MdrOut, PchLoadIfGreaterEqual],
            ])
            .chain(clr_sequence())
            .collect(),
    );

    microprogram.insert(
        get_opcode_as_u8(JGT),
        load_data_from_mem_into_tr_sequence()
            .into_iter()
            .chain(read_ram_sequence())
            .chain(vec![
                vec![TrOut, PclLoadIfGreater],
                vec![MdrOut, PchLoadIfGreater],
            ])
            .chain(clr_sequence())
            .collect(),
    );

    microprogram.insert(
        get_opcode_as_u8(JLE),
        load_data_from_mem_into_tr_sequence()
            .into_iter()
            .chain(read_ram_sequence())
            .chain(vec![
                vec![TrOut, PclLoadIfLessEqual],
                vec![MdrOut, PchLoadIfLessEqual],
            ])
            .chain(clr_sequence())
            .collect(),
    );

    microprogram.insert(
        get_opcode_as_u8(JB),
        load_data_from_mem_into_tr_sequence()
            .into_iter()
            .chain(read_ram_sequence())
            .chain(vec![
                vec![TrOut, PclLoadIfBelow],
                vec![MdrOut, PchLoadIfBelow],
            ])
            .chain(clr_sequence())
            .collect(),
    );

    microprogram.insert(
        get_opcode_as_u8(JAE),
        load_data_from_mem_into_tr_sequence()
            .into_iter()
            .chain(read_ram_sequence())
            .chain(vec![
                vec![TrOut, PclLoadIfAboveEqual],
                vec![MdrOut, PchLoadIfAboveEqual],
            ])
            .chain(clr_sequence())
            .collect(),
    );

    microprogram.insert(
        get_opcode_as_u8(JA),
        load_data_from_mem_into_tr_sequence()
            .into_iter()
            .chain(read_ram_sequence())
            .chain(vec![
                vec![TrOut, PclLoadIfAbove],
                vec![MdrOut, PchLoadIfAbove],
            ])
            .chain(clr_sequence())
            .collect(),
    );

    microprogram.insert(
        get_opcode_as_u8(JBE),
        load_data_from_mem_into_tr_sequence()
            .into_iter()
            .chain(read_ram_sequence())
            .chain(vec![
                vec![TrOut, PclLoadIfBelowEqual],
                vec![MdrOut, PchLoadIfBelowEqual],
            ])
            .chain(clr_sequence())
            .collect(),
    );

    microprogram
}
