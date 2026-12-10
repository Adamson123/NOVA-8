use std::collections::HashMap;

use crate::core::{
    cu::utils::{clr_sequence, load_data_from_mem_into_mar_sequence},
    cu::{get_opcode_as_u8, Opcodes},
};

use crate::computer::MicroOp::{self, self::*};

pub fn build_load_from_memory_microprogram() -> HashMap<u8, Vec<Vec<MicroOp>>> {
    let mut microprogram = HashMap::new();

    // LDAA: the two operand bytes are a pointer, then load A from that address
    microprogram.insert(
        get_opcode_as_u8(Opcodes::LDAA),
        get_data_using_address_from_memory()
            .into_iter()
            .chain(vec![vec![MdrOut, AIn]])
            .chain(clr_sequence())
            .collect(),
    );

    //LDBA
    microprogram.insert(
        get_opcode_as_u8(Opcodes::LDBA),
        get_data_using_address_from_memory()
            .into_iter()
            .chain(vec![vec![MdrOut, BIn]])
            .chain(clr_sequence())
            .collect(),
    );

    //LDCA
    microprogram.insert(
        get_opcode_as_u8(Opcodes::LDCA),
        get_data_using_address_from_memory()
            .into_iter()
            .chain(vec![vec![MdrOut, CIn]])
            .chain(clr_sequence())
            .collect(),
    );

    //LDTA
    microprogram.insert(
        get_opcode_as_u8(Opcodes::LDTA),
        get_data_using_address_from_memory()
            .into_iter()
            .chain(vec![vec![MdrOut, TmpIn]])
            .chain(clr_sequence())
            .collect(),
    );

    microprogram
}

pub fn get_data_using_address_from_memory() -> Vec<Vec<MicroOp>> {
    load_data_from_mem_into_mar_sequence()
        .into_iter()
        .chain(vec![vec![RamOut, MdrIn]])
        .collect()
}
