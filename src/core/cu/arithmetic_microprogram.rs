use crate::core::{
    cpu::MicroOp::{self, self::*},
    cu::{
        get_opcode_as_u8,
        utils::{clr_sequence, fetch_sequence},
        Opcodes,
    },
};
use std::collections::HashMap;

pub fn build_arithmetic_microprogram() -> HashMap<u8, Vec<Vec<MicroOp>>> {
    let mut microprogram: HashMap<u8, Vec<Vec<MicroOp>>> = HashMap::new();

    microprogram.insert(
        get_opcode_as_u8(&Opcodes::ADD),
        fetch_sequence()
            .into_iter()
            .chain(vec![vec![AluAdd, AIn]])
            .chain(clr_sequence())
            .collect(),
    );

    microprogram.insert(
        get_opcode_as_u8(&Opcodes::SUB),
        fetch_sequence()
            .into_iter()
            .chain(vec![vec![AluSub, AIn]])
            .chain(clr_sequence())
            .collect(),
    );

    microprogram.insert(
        get_opcode_as_u8(&Opcodes::MUL),
        fetch_sequence()
            .into_iter()
            .chain(vec![vec![AluMul, AIn]])
            .chain(clr_sequence())
            .collect(),
    );

    microprogram.insert(
        get_opcode_as_u8(&Opcodes::DIV),
        fetch_sequence()
            .into_iter()
            .chain(vec![vec![AluDiv, AIn]])
            .chain(clr_sequence())
            .collect(),
    );

    microprogram.insert(
        get_opcode_as_u8(&Opcodes::INC),
        fetch_sequence()
            .into_iter()
            .chain(vec![vec![AluInc, AIn]])
            .chain(clr_sequence())
            .collect(),
    );

    microprogram.insert(
        get_opcode_as_u8(&Opcodes::DEC),
        fetch_sequence()
            .into_iter()
            .chain(vec![vec![AluDec, AIn]])
            .chain(clr_sequence())
            .collect(),
    );

    microprogram
}
