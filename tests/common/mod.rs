#![allow(dead_code)]

use sap_2_extended::{computer::Computer, memory::index::from_main_program_base_address_relative};

/// Load a program at RAM offset 0, then reset the computer.
pub fn load(program: &[u8]) -> Computer {
    let mut computer = Computer::new();
    for (i, byte) in program.iter().enumerate() {
        computer
            .memory
            .ram
            .write(from_main_program_base_address_relative(i as u16), *byte);
    }
    computer.init();
    computer
}

/// Step the computer `steps` times.
pub fn run(computer: &mut Computer, steps: usize) {
    for _ in 0..steps {
        computer.step();
    }
}
