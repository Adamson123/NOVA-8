mod common;

use common::{load, run};
use sap_2_extended::core::cu::{get_opcode_as_u8, Opcodes};

#[test]
fn add_adds_a_and_b() {
    let mut cpu = load(&[get_opcode_as_u8(Opcodes::ADD)]);
    cpu.registers.a.write(5);
    cpu.registers.b.write(7);

    run(&mut cpu, 7);

    assert_eq!(cpu.registers.a.read(), 12);
    assert!(!cpu.registers.carry.read());
}

#[test]
fn add_sets_carry_on_overflow() {
    let mut cpu = load(&[get_opcode_as_u8(Opcodes::ADD)]);
    cpu.registers.a.write(u8::MAX);
    cpu.registers.b.write(1);

    run(&mut cpu, 7);

    assert!(cpu.registers.carry.read());
}

#[test]
fn sub_subtracts_b_from_a() {
    let mut cpu = load(&[get_opcode_as_u8(Opcodes::SUB)]);
    cpu.registers.a.write(12);
    cpu.registers.b.write(5);

    run(&mut cpu, 7);

    assert_eq!(cpu.registers.a.read(), 7);
}

#[test]
fn inc_increments_a() {
    let mut cpu = load(&[get_opcode_as_u8(Opcodes::INC)]);
    cpu.registers.a.write(12);

    run(&mut cpu, 7);

    assert_eq!(cpu.registers.a.read(), 13);
}

#[test]
fn dec_decrements_a() {
    let mut cpu = load(&[get_opcode_as_u8(Opcodes::DEC)]);
    cpu.registers.a.write(12);

    run(&mut cpu, 7);

    assert_eq!(cpu.registers.a.read(), 11);
}
