mod common;

use common::{load, run};
use sap_2_extended::{
    computer::Computer, core::cu::Opcodes, memory::index::from_main_program_base_address,
};

#[test]
fn lda_loads_immediate_operand() {
    let mut computer = load(&[Opcodes::LDA as u8, 0xEB]);
    run(&mut computer, 7);
    assert_eq!(computer.cpu.registers.a.read(), 0xEB);
}

#[test]
fn ldt_loads_immediate_operand() {
    let mut computer = load(&[Opcodes::LDT as u8, 0xEB]);
    run(&mut computer, 7);
    assert_eq!(computer.cpu.registers.tmp.read(), 0xEB);
}

fn assert_load_from_memory(opcode: u8, register: fn(&Computer) -> u8) {
    let address = from_main_program_base_address(0x20);
    let [high, low] = address.to_be_bytes();

    let mut computer = load(&[opcode, low, high]);
    computer.memory.write(address, 0x5A);
    run(&mut computer, 13);

    assert_eq!(register(&computer), 0x5A);
}

#[test]
fn ldaa_loads_through_16_bit_pointer() {
    assert_load_from_memory(Opcodes::LDAA as u8, |c| c.cpu.registers.a.read());
}

#[test]
fn ldba_loads_through_16_bit_pointer() {
    assert_load_from_memory(Opcodes::LDBA as u8, |c| c.cpu.registers.b.read());
}

#[test]
fn ldca_loads_through_16_bit_pointer() {
    assert_load_from_memory(Opcodes::LDCA as u8, |c| c.cpu.registers.c.read());
}

#[test]
fn ldta_loads_through_16_bit_pointer() {
    assert_load_from_memory(Opcodes::LDTA as u8, |c| c.cpu.registers.tmp.read());
}
