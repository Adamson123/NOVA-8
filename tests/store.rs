mod common;

use common::{load, run};
use sap_2_extended::{
    computer::Computer, core::cu::Opcodes, memory::index::from_main_program_base_address,
};

const VALUE: u8 = 132;

fn assert_store(opcode: u8, set: fn(&mut Computer, u8)) {
    let address = from_main_program_base_address(10);
    let [high, low] = address.to_be_bytes();

    let mut computer = load(&[opcode, low, high]);
    set(&mut computer, VALUE);
    run(&mut computer, 13);

    assert_eq!(computer.memory.read(address), VALUE);
}

#[test]
fn staa_stores_through_16_bit_pointer() {
    assert_store(Opcodes::STAA as u8, |c, value| {
        c.cpu.registers.a.write(value)
    });
}

#[test]
fn stba_stores_through_16_bit_pointer() {
    assert_store(Opcodes::STBA as u8, |c, value| {
        c.cpu.registers.b.write(value)
    });
}

#[test]
fn stca_stores_through_16_bit_pointer() {
    assert_store(Opcodes::STCA as u8, |c, value| {
        c.cpu.registers.c.write(value)
    });
}

#[test]
fn stta_stores_through_16_bit_pointer() {
    let address = from_main_program_base_address(10);
    let [high, low] = address.to_be_bytes();

    let mut computer = load(&[Opcodes::LDT as u8, VALUE, Opcodes::STTA as u8, low, high]);
    run(&mut computer, 20);

    assert_eq!(computer.memory.read(address), VALUE);
}
