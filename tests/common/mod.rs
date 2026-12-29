#![allow(dead_code)]

use nova_8::{computer::Computer, memory::index::from_main_program_base_address_relative};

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

pub fn assert_flags(computer: &Computer, zero: bool, sign: bool, carry: bool, overflow: bool) {
    assert_eq!(computer.cpu.registers.zero.read(), zero, "zero flag");
    assert_eq!(computer.cpu.registers.sign.read(), sign, "sign flag");
    assert_eq!(computer.cpu.registers.carry.read(), carry, "carry flag");
    assert_eq!(
        computer.cpu.registers.overflow.read(),
        overflow,
        "overflow flag"
    );
}
