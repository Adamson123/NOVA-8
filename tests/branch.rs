use nova_8::core::cpu::registers::Segmented16Bits;

mod common;

use common::{assert_flags, load, run};
use nova_8::core::cu::{get_opcode_as_u8, Opcodes};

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
    assert_flags(&computer, true, false, false, false);
}

#[test]
fn cmp_sets_borrow_and_sign_when_a_is_less_than_b() {
    let mut computer = load(&[get_opcode_as_u8(Opcodes::CMP)]);
    computer.cpu.registers.a.write(10);
    computer.cpu.registers.b.write(20);

    run(&mut computer, 7);

    assert_flags(&computer, false, true, true, false);
}

#[test]
fn cmp_sets_overflow_on_signed_wrap() {
    let mut computer = load(&[get_opcode_as_u8(Opcodes::CMP)]);
    computer.cpu.registers.a.write(0x7F);
    computer.cpu.registers.b.write(0xFF);

    run(&mut computer, 7);

    assert_flags(&computer, false, true, true, true);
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

#[test]
fn jlt_jumps_to_target_if_a_less_than_b() {
    let mut computer = load(&[
        get_opcode_as_u8(Opcodes::CMP),
        get_opcode_as_u8(Opcodes::JLT),
        0x34,
        0x12,
    ]);
    computer.cpu.registers.a.write(10);
    computer.cpu.registers.b.write(20);

    //16-18
    run(&mut computer, 16);

    assert_eq!(computer.cpu.registers.pc.read(), 0x1234);
}

#[test]
fn jge_jumps_to_target_if_a_greater_than_or_equal_to_b() {
    let mut computer = load(&[
        get_opcode_as_u8(Opcodes::CMP),
        get_opcode_as_u8(Opcodes::JGE),
        0x34,
        0x12,
    ]);
    computer.cpu.registers.a.write(20);
    computer.cpu.registers.b.write(10);

    //16-18
    run(&mut computer, 16);

    assert_eq!(computer.cpu.registers.pc.read(), 0x1234);
}

#[test]
fn jgt_jumps_to_target_if_a_greater_than_b() {
    let mut computer = load(&[
        get_opcode_as_u8(Opcodes::CMP),
        get_opcode_as_u8(Opcodes::JGT),
        0x34,
        0x12,
    ]);
    computer.cpu.registers.a.write(20);
    computer.cpu.registers.b.write(10);

    //16-18
    run(&mut computer, 16);

    assert_eq!(computer.cpu.registers.pc.read(), 0x1234);
}

#[test]
fn jle_jumps_to_target_if_a_less_than_or_equal_to_b() {
    let mut computer = load(&[
        get_opcode_as_u8(Opcodes::CMP),
        get_opcode_as_u8(Opcodes::JLE),
        0x34,
        0x12,
    ]);
    computer.cpu.registers.a.write(10);
    computer.cpu.registers.b.write(20);

    //16-18
    run(&mut computer, 16);

    assert_eq!(computer.cpu.registers.pc.read(), 0x1234);
}

#[test]
fn jb_jumps_to_target_if_a_less_than_b_unsigned() {
    let mut computer = load(&[
        get_opcode_as_u8(Opcodes::CMP),
        get_opcode_as_u8(Opcodes::JB),
        0x34,
        0x12,
    ]);
    computer.cpu.registers.a.write(10);
    computer.cpu.registers.b.write(20);

    //16-18
    run(&mut computer, 16);

    assert_eq!(computer.cpu.registers.pc.read(), 0x1234);
}

#[test]
fn jae_jumps_to_target_if_a_greater_than_or_equal_to_b_unsigned() {
    let mut computer = load(&[
        get_opcode_as_u8(Opcodes::CMP),
        get_opcode_as_u8(Opcodes::JAE),
        0x34,
        0x12,
    ]);
    computer.cpu.registers.a.write(20);
    computer.cpu.registers.b.write(10);

    //16-18
    run(&mut computer, 16);

    assert_eq!(computer.cpu.registers.pc.read(), 0x1234);
}

#[test]
fn ja_jumps_to_target_if_a_greater_than_b_unsigned() {
    let mut computer = load(&[
        get_opcode_as_u8(Opcodes::CMP),
        get_opcode_as_u8(Opcodes::JA),
        0x34,
        0x12,
    ]);
    computer.cpu.registers.a.write(20);
    computer.cpu.registers.b.write(10);

    //16-18
    run(&mut computer, 16);

    assert_eq!(computer.cpu.registers.pc.read(), 0x1234);
}

#[test]
fn jbe_jumps_to_target_if_a_less_than_or_equal_to_b_unsigned() {
    let mut computer = load(&[
        get_opcode_as_u8(Opcodes::CMP),
        get_opcode_as_u8(Opcodes::JBE),
        0x34,
        0x12,
    ]);
    computer.cpu.registers.a.write(10);
    computer.cpu.registers.b.write(20);

    //16-18
    run(&mut computer, 16);

    assert_eq!(computer.cpu.registers.pc.read(), 0x1234);
}
