mod common;

use common::{load, run};
use sap_2_extended::core::{
    cpu::CPU,
    cu::Opcodes,
    memory_interface::index::from_ram_base_address,
};

const VALUE: u8 = 132;

fn assert_store(opcode: u8, set: fn(&mut CPU, u8)) {
    let address = from_ram_base_address(10);
    let [high, low] = address.to_be_bytes();

    let mut cpu = load(&[opcode, low, high]);
    set(&mut cpu, VALUE);
    run(&mut cpu, 13);

    assert_eq!(cpu.memory.read(address), VALUE);
}

#[test]
fn staa_stores_through_16_bit_pointer() {
    assert_store(Opcodes::STAA as u8, |cpu, value| cpu.registers.a.write(value));
}

#[test]
fn stba_stores_through_16_bit_pointer() {
    assert_store(Opcodes::STBA as u8, |cpu, value| cpu.registers.b.write(value));
}

#[test]
fn stca_stores_through_16_bit_pointer() {
    assert_store(Opcodes::STCA as u8, |cpu, value| cpu.registers.c.write(value));
}

#[test]
fn stta_stores_through_16_bit_pointer() {
    let address = from_ram_base_address(10);
    let [high, low] = address.to_be_bytes();

    let mut cpu = load(&[Opcodes::LDT as u8, VALUE, Opcodes::STTA as u8, low, high]);
    run(&mut cpu, 20);

    assert_eq!(cpu.memory.read(address), VALUE);
}
