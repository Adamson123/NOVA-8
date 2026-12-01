use std::collections::HashMap;

use crate::core::{
    cpu::{MicroOp, MicroOp::*},
    cu::{
        get_opcode_as_u8,
        utils::{clr_sequence, fetch_sequence},
        Opcodes,
    },
};

pub fn build_comparison_microprogram() -> HashMap<u8, Vec<Vec<MicroOp>>> {
    let mut microprogram: HashMap<u8, Vec<Vec<MicroOp>>> = HashMap::new();

    microprogram.insert(
        get_opcode_as_u8(&Opcodes::CMP),
        fetch_sequence()
            .into_iter()
            .chain(vec![vec![AluCmp]])
            .chain(clr_sequence())
            .collect(),
    );

    microprogram
}
