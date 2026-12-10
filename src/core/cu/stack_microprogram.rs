use std::collections::HashMap;

use crate::{
    computer::MicroOp::{self, self::*},
    core::cu::{
        get_opcode_as_u8,
        utils::{clr_sequence, fetch_sequence},
        Opcodes,
    },
};

pub fn build_stack_microprogram() -> HashMap<u8, Vec<Vec<MicroOp>>> {
    let mut microprogram: HashMap<u8, Vec<Vec<MicroOp>>> = HashMap::new();

    microprogram.insert(
        get_opcode_as_u8(Opcodes::PUSH),
        fetch_sequence()
            .into_iter()
            .chain(vec![
                vec![SpDec],          // Decrement the stack pointer
                vec![SplOut, MarlIn], // Load the low byte of the stack pointer into MAR
                vec![SphOut, MarhIn], // Load the high byte of the stack pointer into MAR
                vec![AOut, MdrIn],    // Load the value from register A into MDR
                vec![RamIn],          // Write the value from MDR into RAM at the address in MAR
            ])
            .chain(clr_sequence())
            .collect(),
    );

    microprogram.insert(
        get_opcode_as_u8(Opcodes::POP),
        fetch_sequence()
            .into_iter()
            .chain(vec![
                vec![SplOut, MarlIn], // Load the low byte of the stack pointer into MAR
                vec![SphOut, MarhIn], // Load the high byte of the stack pointer into MAR
                vec![RamOut, MdrIn],  // Read the value from RAM at the address in MAR into MDR
                vec![MdrOut, AIn],    // Load the value from MDR into register A
                vec![SpInc],          // Increment the stack pointer
            ])
            .chain(clr_sequence())
            .collect(),
    );

    microprogram
}
