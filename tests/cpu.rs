use sap_2_lab::core::{
    cpu::{State, CPU},
    opcodes::Opcodes,
};

fn load(program: &[u8]) -> CPU {
    let mut cpu = CPU::new();
    for (i, byte) in program.iter().enumerate() {
        cpu.ram.write(i as u16, *byte);
    }
    cpu.state = State::Running;
    cpu
}

#[test]
fn lda_loads_immediate_operand() {
    let mut cpu = load(&[Opcodes::LDA as u8, 0xEB]);
    for _ in 0..7 {
        cpu.step();
    }
    assert_eq!(cpu.registers.a.read(), 0xEB);
    assert_eq!(cpu.registers.pc.read(), 2);
}

#[test]
fn jmp_loads_16_bit_target() {
    let mut cpu = load(&[Opcodes::JMP as u8, 0x34, 0x12]);
    for _ in 0..11 {
        cpu.step();
    }
    assert_eq!(cpu.registers.pc.read(), 0x1234);
}

#[test]
fn ldaa_loads_through_16_bit_pointer() {
    let mut cpu = load(&[Opcodes::LDAA as u8, 0x20, 0x00]);
    cpu.ram.write(0x0020, 0x5A);
    for _ in 0..13 {
        cpu.step();
    }
    assert_eq!(cpu.registers.a.read(), 0x5A);
}

#[test]
fn init_resets_cpu_state() {
    let mut cpu = CPU::new();
    cpu.registers.a.write(0xAA);
    cpu.sequencer.increment();
    cpu.state = State::Running;

    cpu.init();

    assert_eq!(cpu.registers.a.read(), 0);
    assert_eq!(cpu.sequencer.read(), 0);
    assert!(matches!(cpu.state, State::Paused));
}
