mod common;

use common::{load, run};
use sap_2_extended::core::cu::{get_opcode_as_u8, Opcodes};

#[test]
fn and_performs_bitwise_and_on_a_and_b() {
    let mut cpu = load(&[get_opcode_as_u8(Opcodes::AND)]);
    cpu.registers.a.write(0b11001100);
    cpu.registers.b.write(0b10101010);

    run(&mut cpu, 7);

    assert_eq!(cpu.registers.a.read(), 0b10001000);
}
