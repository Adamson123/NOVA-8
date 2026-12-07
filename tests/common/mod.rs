#![allow(dead_code)]

use sap_2_extended::core::cpu::CPU;

/// Load a program at RAM offset 0, then reset the CPU.
pub fn load(program: &[u8]) -> CPU {
    let mut cpu = CPU::new();
    for (i, byte) in program.iter().enumerate() {
        cpu.memory.ram.write(i as u16, *byte);
    }
    cpu.init();
    cpu
}

/// Step the CPU `steps` times.
pub fn run(cpu: &mut CPU, steps: usize) {
    for _ in 0..steps {
        cpu.step();
    }
}
