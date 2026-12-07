mod common;

use common::{load, run};
use sap_2_extended::core::{
    cpu::CPU,
    cu::Opcodes,
    memory_interface::index::from_ram_base_address,
};

#[test]
fn lda_loads_immediate_operand() {
    let mut cpu = load(&[Opcodes::LDA as u8, 0xEB]);
    run(&mut cpu, 7);
    assert_eq!(cpu.registers.a.read(), 0xEB);
}

#[test]
fn ldt_loads_immediate_operand() {
    let mut cpu = load(&[Opcodes::LDT as u8, 0xEB]);
    run(&mut cpu, 7);
    assert_eq!(cpu.registers.tmp.read(), 0xEB);
}

fn assert_load_from_memory(opcode: u8, register: fn(&CPU) -> u8) {
    let address = from_ram_base_address(0x20);
    let [high, low] = address.to_be_bytes();

    let mut cpu = load(&[opcode, low, high]);
    cpu.memory.write(address, 0x5A);
    run(&mut cpu, 13);

    assert_eq!(register(&cpu), 0x5A);
}

#[test]
fn ldaa_loads_through_16_bit_pointer() {
    assert_load_from_memory(Opcodes::LDAA as u8, |cpu| cpu.registers.a.read());
}

#[test]
fn ldba_loads_through_16_bit_pointer() {
    assert_load_from_memory(Opcodes::LDBA as u8, |cpu| cpu.registers.b.read());
}

#[test]
fn ldca_loads_through_16_bit_pointer() {
    assert_load_from_memory(Opcodes::LDCA as u8, |cpu| cpu.registers.c.read());
}

#[test]
fn ldta_loads_through_16_bit_pointer() {
    assert_load_from_memory(Opcodes::LDTA as u8, |cpu| cpu.registers.tmp.read());
}
