use std::collections::HashMap;

use crate::core::{
    cpu::MicroOp::{self},
    microprogram::utils::{clr_sequence, fetch_sequence},
    opcodes::{get_opcode_as_u8, Opcodes},
};

pub fn build_control_microprogram() -> HashMap<u8, Vec<Vec<MicroOp>>> {
    let mut microprogram = HashMap::new();

    // NOP
    microprogram.insert(
        get_opcode_as_u8(&Opcodes::NOP),
        fetch_sequence().into_iter().chain(clr_sequence()).collect(),
    );

    microprogram
}
