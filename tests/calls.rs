use sap_2_extended::core::registers::Segmented16Bits;

mod common;

use common::{load, run};
use sap_2_extended::core::{
    cu::{get_opcode_as_u8, Opcodes},
    memory_interface::index::MemoryBaseAddress,
};

#[test]
fn call_calls_a_function() {
    let mut cpu = load(&[get_opcode_as_u8(Opcodes::CALL), 0x34, 0x12]);

    run(&mut cpu, 19);

    assert_eq!(cpu.registers.pc.read(), 0x1234);
}

#[test]
fn call_pushes_return_address_to_stack() {
    let mut cpu = load(&[get_opcode_as_u8(Opcodes::CALL), 0x34, 0x12]);
    let return_address = cpu.registers.pc.read() + 3;

    run(&mut cpu, 19);

    let sp = cpu.registers.sp.read();
    let [high, low] = return_address.to_be_bytes();
    assert_eq!(cpu.memory.read(sp), low);
    assert_eq!(cpu.memory.read(sp + 1), high);
}

#[test]
fn ret_returns_from_a_function() {
    let mut cpu = load(&[get_opcode_as_u8(Opcodes::RET)]);
    cpu.registers.sp.write(MemoryBaseAddress::VRAM as u16 - 2);
    cpu.memory.write(cpu.registers.sp.read(), 0x34);
    cpu.memory.write(cpu.registers.sp.read() + 1, 0x12);

    run(&mut cpu, 8);

    assert_eq!(cpu.registers.pc.read(), 0x1234);
}
