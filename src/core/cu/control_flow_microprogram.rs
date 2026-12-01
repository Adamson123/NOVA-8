use std::collections::HashMap;

use crate::core::{
    cpu::MicroOp::{self, *},
    cu::{
        get_opcode_as_u8,
        utils::{clr_sequence, load_data_from_mem_into_tr_sequence, read_ram_sequence},
        Opcodes,
    },
};

pub fn build_control_flow_microprogram() -> HashMap<u8, Vec<Vec<MicroOp>>> {
    let mut microprogram = HashMap::new();

    // JMP: the two operand bytes are the 16-bit target
    microprogram.insert(
        get_opcode_as_u8(&Opcodes::JMP),
        load_data_from_mem_into_tr_sequence()
            .into_iter()
            .chain(read_ram_sequence())
            .chain(vec![vec![TrOut, PclIn], vec![MdrOut, PchIn]])
            .chain(clr_sequence())
            .collect(),
    );

    microprogram
}
