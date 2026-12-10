use sap_2_extended::core::cpu::registers::Segmented16Bits;

mod common;

use common::{load, run};
use sap_2_extended::core::cu::{get_opcode_as_u8, Opcodes};

#[test]
fn jmp_loads_16_bit_target() {
    let mut computer = load(&[Opcodes::JMP as u8, 0x34, 0x12]);
    run(&mut computer, 11);
    assert_eq!(computer.cpu.registers.pc.read(), 0x1234);
}

#[test]
fn cmp_sets_zero_flag_if_a_equals_b() {
    let mut computer = load(&[get_opcode_as_u8(Opcodes::CMP)]);
    computer.cpu.registers.a.write(42);
    computer.cpu.registers.b.write(42);

    run(&mut computer, 7);

    assert!(computer.cpu.registers.zero.read());
}

#[test]
fn jz_jumps_to_target_if_zero_flag_is_set() {
    let mut computer = load(&[get_opcode_as_u8(Opcodes::JZ), 0x34, 0x12]);
    computer.cpu.registers.zero.write(true);

    run(&mut computer, 11);

    assert_eq!(computer.cpu.registers.pc.read(), 0x1234);
}

#[test]
fn jnz_jumps_to_target_if_zero_flag_is_not_set() {
    let mut computer = load(&[get_opcode_as_u8(Opcodes::JNZ), 0x34, 0x12]);
    computer.cpu.registers.zero.write(false);

    run(&mut computer, 11);

    assert_eq!(computer.cpu.registers.pc.read(), 0x1234);
}

#[test]
fn jc_jumps_to_target_if_carry_flag_is_set() {
    let mut computer = load(&[get_opcode_as_u8(Opcodes::JC), 0x34, 0x12]);
    computer.cpu.registers.carry.write(true);

    run(&mut computer, 11);

    assert_eq!(computer.cpu.registers.pc.read(), 0x1234);
}

#[test]
fn jnc_jumps_to_target_if_carry_flag_is_not_set() {
    let mut computer = load(&[get_opcode_as_u8(Opcodes::JNC), 0x34, 0x12]);
    computer.cpu.registers.carry.write(false);

    run(&mut computer, 11);

    assert_eq!(computer.cpu.registers.pc.read(), 0x1234);
}
