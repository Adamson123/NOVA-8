mod common;

use common::{assert_flags, load, run};
use nova_8::core::cu::{get_opcode_as_u8, Opcodes};

#[test]
fn and_performs_bitwise_and_on_a_and_b() {
    let mut computer = load(&[get_opcode_as_u8(Opcodes::AND)]);
    computer.cpu.registers.a.write(0b11001100);
    computer.cpu.registers.b.write(0b10101010);
    computer.cpu.registers.carry.write(true);
    computer.cpu.registers.overflow.write(true);

    run(&mut computer, 7);

    assert_eq!(computer.cpu.registers.a.read(), 0b10001000);
    assert_flags(&computer, false, true, false, false);
}

#[test]
fn and_sets_zero_flag() {
    let mut computer = load(&[get_opcode_as_u8(Opcodes::AND)]);
    computer.cpu.registers.a.write(0x0F);
    computer.cpu.registers.b.write(0xF0);

    run(&mut computer, 7);

    assert_eq!(computer.cpu.registers.a.read(), 0);
    assert_flags(&computer, true, false, false, false);
}

#[test]
fn or_performs_bitwise_or_on_a_and_b() {
    let mut computer = load(&[get_opcode_as_u8(Opcodes::OR)]);
    computer.cpu.registers.a.write(0b11001100);
    computer.cpu.registers.b.write(0b10101010);
    computer.cpu.registers.carry.write(true);
    computer.cpu.registers.overflow.write(true);

    run(&mut computer, 7);

    assert_eq!(computer.cpu.registers.a.read(), 0b11101110);
    assert_flags(&computer, false, true, false, false);
}

#[test]
fn xor_performs_bitwise_xor_on_a_and_b() {
    let mut computer = load(&[get_opcode_as_u8(Opcodes::XOR)]);
    computer.cpu.registers.a.write(0b11001100);
    computer.cpu.registers.b.write(0b10101010);
    computer.cpu.registers.carry.write(true);
    computer.cpu.registers.overflow.write(true);

    run(&mut computer, 7);

    assert_eq!(computer.cpu.registers.a.read(), 0b01100110);
    assert_flags(&computer, false, false, false, false);
}

#[test]
fn not_inverts_a() {
    let mut computer = load(&[get_opcode_as_u8(Opcodes::NOT)]);
    computer.cpu.registers.a.write(0x0F);
    computer.cpu.registers.carry.write(true);
    computer.cpu.registers.overflow.write(true);

    run(&mut computer, 7);

    assert_eq!(computer.cpu.registers.a.read(), 0xF0);
    assert_flags(&computer, false, true, false, false);
}
