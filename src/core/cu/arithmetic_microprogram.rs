use crate::{
    computer::MicroOp::{self, self::*},
    core::cu::{
        get_opcode_as_u8,
        utils::{clr_sequence, fetch_sequence},
        Opcodes,
    },
};
use std::collections::HashMap;

pub fn build_arithmetic_microprogram() -> HashMap<u8, Vec<Vec<MicroOp>>> {
    let mut microprogram: HashMap<u8, Vec<Vec<MicroOp>>> = HashMap::new();

    microprogram.insert(
        get_opcode_as_u8(Opcodes::ADD),
        fetch_sequence()
            .into_iter()
            .chain([vec![AluAdd, AIn]])
            .chain(clr_sequence())
            .collect(),
    );

    microprogram.insert(
        get_opcode_as_u8(Opcodes::SUB),
        fetch_sequence()
            .into_iter()
            .chain([vec![AluSub, AIn]])
            .chain(clr_sequence())
            .collect(),
    );

    microprogram.insert(
        get_opcode_as_u8(Opcodes::MUL),
        fetch_sequence()
            .into_iter()
            .chain([vec![AluMul]])
            .chain(clr_sequence())
            .collect(),
    );

    microprogram.insert(
        get_opcode_as_u8(Opcodes::IMUL),
        fetch_sequence()
            .into_iter()
            .chain([vec![AluIMul]])
            .chain(clr_sequence())
            .collect(),
    );

    microprogram.insert(
        get_opcode_as_u8(Opcodes::DIV),
        fetch_sequence()
            .into_iter()
            .chain([vec![AluDiv]])
            .chain(clr_sequence())
            .collect(),
    );

    microprogram.insert(
        get_opcode_as_u8(Opcodes::IDIV),
        fetch_sequence()
            .into_iter()
            .chain([vec![AluIDiv]])
            .chain(clr_sequence())
            .collect(),
    );

    microprogram.insert(
        get_opcode_as_u8(Opcodes::INC),
        fetch_sequence()
            .into_iter()
            .chain([vec![AluInc, AIn]])
            .chain(clr_sequence())
            .collect(),
    );

    microprogram.insert(
        get_opcode_as_u8(Opcodes::DEC),
        fetch_sequence()
            .into_iter()
            .chain([vec![AluDec, AIn]])
            .chain(clr_sequence())
            .collect(),
    );

    microprogram
}
