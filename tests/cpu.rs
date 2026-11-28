use sap_2_lab::core::{
    cpu::{State, CPU},
    opcodes::{get_opcode_as_u8, Opcodes},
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
fn ldba_loads_through_16_bit_pointer() {
    let mut cpu = load(&[Opcodes::LDBA as u8, 0x20, 0x00]);
    cpu.ram.write(0x0020, 0x5A);
    for _ in 0..13 {
        cpu.step();
    }
    assert_eq!(cpu.registers.b.read(), 0x5A);
}

#[test]
fn ldca_loads_through_16_bit_pointer() {
    let mut cpu = load(&[Opcodes::LDCA as u8, 0x20, 0x00]);
    cpu.ram.write(0x0020, 0x5A);
    for _ in 0..13 {
        cpu.step();
    }
    assert_eq!(cpu.registers.c.read(), 0x5A);
}

#[test]
fn ldta_loads_through_16_bit_pointer() {
    let mut cpu = load(&[Opcodes::LDTA as u8, 0x20, 0x00]);
    cpu.ram.write(0x0020, 0x5A);
    for _ in 0..13 {
        cpu.step();
    }
    assert_eq!(cpu.registers.tmp.read(), 0x5A);
}

#[test]
fn staa_stores_through_16_bit_pointer() {
    let mut cpu = load(&[Opcodes::STAA as u8, 10, 0]);
    cpu.registers.a.write(132);

    for _ in 0..13 {
        cpu.step();
    }

    assert_eq!(cpu.registers.a.read(), cpu.ram.read(10))
}

#[test]
fn stba_stores_through_16_bit_pointer() {
    let mut cpu = load(&[Opcodes::STBA as u8, 10, 0]);
    cpu.registers.b.write(132);

    for _ in 0..13 {
        cpu.step();
    }
    assert_eq!(cpu.registers.b.read(), cpu.ram.read(10))
}

#[test]
fn stca_stores_through_16_bit_pointer() {
    let mut cpu = load(&[Opcodes::STCA as u8, 10, 0]);
    cpu.registers.c.write(132);
    for _ in 0..13 {
        cpu.step();
    }
    assert_eq!(cpu.registers.c.read(), cpu.ram.read(10))
}

#[test]
fn stta_stores_through_16_bit_pointer() {
    let mut cpu = load(&[Opcodes::STTA as u8, 10, 0]);
    cpu.load_program(vec![(0, Opcodes::LDT as u8), (1, 132)]);


    //Tmp is modified here before it's value is stored in RAM that is why the test is failing
    cpu.load_program(vec![(2, Opcodes::STTA as u8), (3, 10), (4, 0)]);

    cpu.registers.tmp.write(132);
    for _ in 0..45 {
        cpu.step();
    }
    //Log T value
    println!("T value: {}", cpu.registers.tmp.read());
    assert_eq!(132, cpu.ram.read(10))
}
#[test]
fn ldt_loads_immediate_operand() {
    let mut cpu = load(&[Opcodes::LDT as u8, 0xEB]);
    for _ in 0..7 {
        cpu.step();
    }
    assert_eq!(cpu.registers.tmp.read(), 0xEB);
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
