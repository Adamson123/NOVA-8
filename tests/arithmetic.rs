mod common;

use common::{load, run};
use sap_2_extended::core::cu::{get_opcode_as_u8, Opcodes};

#[test]
fn add_adds_a_and_b() {
    let mut computer = load(&[get_opcode_as_u8(Opcodes::ADD)]);
    computer.cpu.registers.a.write(5);
    computer.cpu.registers.b.write(7);

    run(&mut computer, 7);

    assert_eq!(computer.cpu.registers.a.read(), 12);
    assert!(!computer.cpu.registers.carry.read());
}

#[test]
fn add_sets_carry_on_overflow() {
    let mut computer = load(&[get_opcode_as_u8(Opcodes::ADD)]);
    computer.cpu.registers.a.write(u8::MAX);
    computer.cpu.registers.b.write(1);

    run(&mut computer, 7);

    assert!(computer.cpu.registers.carry.read());
}

#[test]
fn sub_subtracts_b_from_a() {
    let mut computer = load(&[get_opcode_as_u8(Opcodes::SUB)]);
    computer.cpu.registers.a.write(12);
    computer.cpu.registers.b.write(5);

    run(&mut computer, 7);

    assert_eq!(computer.cpu.registers.a.read(), 7);
}

#[test]
fn inc_increments_a() {
    let mut computer = load(&[get_opcode_as_u8(Opcodes::INC)]);
    computer.cpu.registers.a.write(12);

    run(&mut computer, 7);

    assert_eq!(computer.cpu.registers.a.read(), 13);
}

#[test]
fn dec_decrements_a() {
    let mut computer = load(&[get_opcode_as_u8(Opcodes::DEC)]);
    computer.cpu.registers.a.write(12);

    run(&mut computer, 7);

    assert_eq!(computer.cpu.registers.a.read(), 11);
}
