use sap_2_extended::{
    computer::Computer,
    core::{cpu::registers::Segmented16Bits, cpu::State, cu::Opcodes},
};

#[test]
fn init_resets_cpu_state() {
    let mut computer = Computer::new();
    computer.cpu.registers.a.write(0xAA);
    computer.cpu.sequencer.increment();
    computer.state = State::Stopped;

    computer.init();

    assert_eq!(computer.cpu.registers.a.read(), 0);
    assert_eq!(computer.cpu.sequencer.read(), 0);
    assert!(matches!(computer.state, State::Running));
}

#[test]
fn halt_stops_cpu() {
    let mut computer = Computer::new();
    computer.load_program(vec![(0, Opcodes::HLT as u8)]);
    computer.init();

    // HLT takes three fetch cycles followed by its halt micro-operation.
    for _ in 0..4 {
        computer.step();
    }

    assert!(matches!(computer.state, State::Stopped));

    // Further steps report the stopped state and leave the program counter unchanged.
    let pc_after_halt = computer.cpu.registers.pc.read();
    assert!(computer.step());
    assert_eq!(computer.cpu.registers.pc.read(), pc_after_halt);
}
