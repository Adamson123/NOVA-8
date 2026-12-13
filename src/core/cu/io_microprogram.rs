use std::collections::HashMap;

use crate::core::cu::{
    get_opcode_as_u8,
    utils::{clr_sequence, fetch_sequence, read_ram_sequence},
    Opcodes,
};

use crate::computer::MicroOp::{self, self::*};

pub fn build_io_microprogram() -> HashMap<u8, Vec<Vec<MicroOp>>> {
    let mut microprogram = HashMap::new();

    microprogram.insert(
        get_opcode_as_u8(Opcodes::OUT),
        fetch_sequence()
            .into_iter()
            .chain(read_ram_sequence())
            .chain(vec![vec![OUTPUT]])
            .chain(clr_sequence())
            .collect(),
    );

    microprogram.insert(
        get_opcode_as_u8(Opcodes::IN),
        fetch_sequence()
            .into_iter()
            .chain(read_ram_sequence())
            .chain(vec![vec![INPUT]])
            .chain(clr_sequence())
            .collect(),
    );

    microprogram
}
