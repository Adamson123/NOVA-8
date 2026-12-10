use sap_2_extended::{core::cpu::registers::Segmented16Bits, memory::index::MemoryBaseAddress};

mod common;

use common::{load, run};
use sap_2_extended::core::cu::{get_opcode_as_u8, Opcodes};

#[test]
fn call_calls_a_function() {
    let mut computer = load(&[get_opcode_as_u8(Opcodes::CALL), 0x34, 0x12]);

    run(&mut computer, 19);

    assert_eq!(computer.cpu.registers.pc.read(), 0x1234);
}

#[test]
fn call_pushes_return_address_to_stack() {
    let mut computer = load(&[get_opcode_as_u8(Opcodes::CALL), 0x34, 0x12]);
    let return_address = computer.cpu.registers.pc.read() + 3;

    run(&mut computer, 19);

    let sp = computer.cpu.registers.sp.read();
    let [high, low] = return_address.to_be_bytes();
    assert_eq!(computer.memory.read(sp), low);
    assert_eq!(computer.memory.read(sp + 1), high);
}

#[test]
fn ret_returns_from_a_function() {
    let mut computer = load(&[get_opcode_as_u8(Opcodes::RET)]);
    computer
        .cpu
        .registers
        .sp
        .write(MemoryBaseAddress::VRAM as u16 - 2);
    computer
        .memory
        .write(computer.cpu.registers.sp.read(), 0x34);
    computer
        .memory
        .write(computer.cpu.registers.sp.read() + 1, 0x12);

    run(&mut computer, 8);

    assert_eq!(computer.cpu.registers.pc.read(), 0x1234);
}
