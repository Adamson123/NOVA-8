use std::collections::HashMap;

use crate::core::{
    cpu::MicroOp::{self, self::*},
    microprogram::utils::{clr_sequence, load_addr_into_mar_sequence},
    opcodes::{get_opcode_as_u8, Opcodes},
};

pub fn build_store_to_memory_microprogram() -> HashMap<u8, Vec<Vec<MicroOp>>> {
    let mut microprogram = HashMap::new();

    // STAA: the two operand bytes are a pointer, then store A to that address
    microprogram.insert(
        get_opcode_as_u8(&Opcodes::STAA),
        load_addr_into_mar_sequence()
            .into_iter()
            .chain(vec![vec![AOut, MdrIn], vec![RamIn]])
            .chain(clr_sequence())
            .collect(),
    );

    //STBA
    microprogram.insert(
        get_opcode_as_u8(&Opcodes::STBA),
        load_addr_into_mar_sequence()
            .into_iter()
            .chain(vec![vec![BOut, MdrIn], vec![RamIn]])
            .chain(clr_sequence())
            .collect(),
    );

    //STCA
    microprogram.insert(
        get_opcode_as_u8(&Opcodes::STCA),
        load_addr_into_mar_sequence()
            .into_iter()
            .chain(vec![vec![COut, MdrIn], vec![RamIn]])
            .chain(clr_sequence())
            .collect(),
    );

    //STTA
    microprogram.insert(
        get_opcode_as_u8(&Opcodes::STTA),
        load_addr_into_mar_sequence()
            .into_iter()
            .chain(vec![vec![TmpOut, MdrIn], vec![RamIn]])
            .chain(clr_sequence())
            .collect(),
    );

    microprogram
}
