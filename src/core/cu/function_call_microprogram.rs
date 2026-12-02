use std::collections::HashMap;

use crate::core::{
    cpu::MicroOp::{self, *},
    cu::{
        get_opcode_as_u8,
        utils::{clr_sequence, fetch_sequence, read_ram_sequence},
        Opcodes,
    },
};

pub fn build_function_call_microprogram() -> HashMap<u8, Vec<Vec<MicroOp>>> {
    let mut microprogram: HashMap<u8, Vec<Vec<MicroOp>>> = HashMap::new();

    /*
    0 op 1
    1 ope 2
    2 ope 3
    3 ret addr
     */

    //Problem bec
    microprogram.insert(
        get_opcode_as_u8(Opcodes::CALL),
        fetch_sequence()
            .into_iter()
            .chain(read_ram_sequence())
            .chain(vec![vec![MdrOut, TrlIn]])
            .chain(read_ram_sequence())
            .chain(vec![vec![MdrOut, TrhIn]])
            //   .chain(read_ram_sequence()) //holding low byte of return addr
            .chain(vec![
                vec![SpDec],          // Decrement the stack pointer
                vec![SplOut, MarlIn], // Load the low byte of the stack pointer into MAR
                vec![SphOut, MarhIn], // Load the high byte of the stack pointer into MAR
                vec![PchOut, MdrIn],  // Load the high byte of the program counter into MDR
                vec![RamIn], // Write the high byte of the program counter to RAM at the address in MAR
                vec![SpDec], // Decrement the stack pointer
                vec![SplOut, MarlIn], // Load the low byte of the stack pointer into MAR
                vec![SphOut, MarhIn], // Load the high byte of the stack pointer into MAR
                vec![PclOut, MdrIn], // Load the low byte of the program counter into MDR
                vec![RamIn], // Write the low byte of the program counter to RAM at the address in MAR
                vec![TrlOut, PclIn], // Load the low byte of the return address from TR into the program counter
                vec![TrhOut, PchIn], // Load the high byte of the return address from TR into the program counter
            ])
            .chain(clr_sequence())
            .collect(),
    );

    microprogram.insert(
        get_opcode_as_u8(Opcodes::RET),
        fetch_sequence()
            .into_iter()
            .chain(vec![
                // vec![SpInc],          // Increment the stack pointer
                vec![SplOut, MarlIn], // Load the low byte of the stack pointer into MAR
                vec![SphOut, MarhIn], // Load the high byte of the stack pointer into MAR
                vec![RamOut, TrlIn],  // Read the high byte of the return address from RAM into TR
                vec![SpInc],          // Increment the stack pointer
                vec![SplOut, MarlIn], // Load the low byte of the stack pointer into MAR
                vec![SphOut, MarhIn], // Load the high byte of the stack pointer into MAR
                vec![RamOut, TrhIn],  // Read the low byte of the return address from RAM into TR
                vec![SpInc],          // Increment the stack pointer
                vec![TrlOut, PclIn], // Load the low byte of the return address from TR into the program counter
                vec![TrhOut, PchIn], // Load the high byte of the return address from TR into the program counter
            ])
            .chain(clr_sequence())
            .collect(),
    );

    microprogram
}
