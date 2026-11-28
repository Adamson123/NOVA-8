use std::collections::HashMap;

use crate::core::{
    cpu::MicroOp::{self, self::*},
    microprogram::utils::{clr_sequence, fetch_sequence, read_ram_sequence},
    opcodes::{get_opcode_as_u8, Opcodes},
};

pub fn build_control_flow_microprogram() -> HashMap<u8, Vec<Vec<MicroOp>>> {
    let mut microprogram = HashMap::new();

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

    microprogram
}
