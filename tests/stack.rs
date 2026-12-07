use sap_2_extended::core::registers::Segmented16Bits;

mod common;

use common::{load, run};
use sap_2_extended::core::{
    cu::{get_opcode_as_u8, Opcodes},
    memory_interface::index::MemoryBaseAddress,
};

#[test]
fn push_adds_a_to_stack() {
    let mut cpu = load(&[get_opcode_as_u8(Opcodes::PUSH)]);
    cpu.registers.a.write(0xAC);

    run(&mut cpu, 13);

    let sp = cpu.registers.sp.read();
    assert_eq!(cpu.memory.read(sp), 0xAC);
}

#[test]
fn pop_removes_a_from_stack() {
    let mut cpu = load(&[get_opcode_as_u8(Opcodes::POP)]);
    cpu.registers.sp.write(MemoryBaseAddress::VRAM as u16 - 2);
    cpu.memory.write(cpu.registers.sp.read(), 0xAC);

    run(&mut cpu, 13);

    assert_eq!(cpu.registers.a.read(), 0xAC);
}
