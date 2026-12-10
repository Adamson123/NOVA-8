use sap_2_extended::{core::cpu::registers::Segmented16Bits, memory::index::MemoryBaseAddress};

mod common;

use common::{load, run};
use sap_2_extended::core::cu::{get_opcode_as_u8, Opcodes};

#[test]
fn push_adds_a_to_stack() {
    let mut computer = load(&[get_opcode_as_u8(Opcodes::PUSH)]);
    computer.cpu.registers.a.write(0xAC);

    run(&mut computer, 13);

    let sp = computer.cpu.registers.sp.read();
    assert_eq!(computer.memory.read(sp), 0xAC);
}

#[test]
fn pop_removes_a_from_stack() {
    let mut computer = load(&[get_opcode_as_u8(Opcodes::POP)]);
    computer
        .cpu
        .registers
        .sp
        .write(MemoryBaseAddress::VRAM as u16 - 2);
    computer
        .memory
        .write(computer.cpu.registers.sp.read(), 0xAC);

    run(&mut computer, 13);

    assert_eq!(computer.cpu.registers.a.read(), 0xAC);
}
