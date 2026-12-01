use std::collections::HashMap;

use crate::core::{
    cpu::{MicroOp, MicroOp::*},
    cu::{
        get_opcode_as_u8,
        utils::{clr_sequence, fetch_sequence},
        Opcodes,
    },
};

pub fn build_bitwise_microprogram() -> HashMap<u8, Vec<Vec<MicroOp>>> {
    let mut microprogram: HashMap<u8, Vec<Vec<MicroOp>>> = HashMap::new();

    microprogram.insert(
        get_opcode_as_u8(&Opcodes::AND),
        fetch_sequence()
            .into_iter()
            .chain(vec![vec![AluAnd, AIn]])
            .chain(clr_sequence())
            .collect(),
    );

    microprogram.insert(
        get_opcode_as_u8(&Opcodes::OR),
        fetch_sequence()
            .into_iter()
            .chain(vec![vec![AluOr, AIn]])
            .chain(clr_sequence())
            .collect(),
    );

    microprogram.insert(
        get_opcode_as_u8(&Opcodes::XOR),
        fetch_sequence()
            .into_iter()
            .chain(vec![vec![AluXor, AIn]])
            .chain(clr_sequence())
            .collect(),
    );

    microprogram.insert(
        get_opcode_as_u8(&Opcodes::NOT),
        fetch_sequence()
            .into_iter()
            .chain(vec![vec![AluNot, AIn]])
            .chain(clr_sequence())
            .collect(),
    );

    microprogram
}
