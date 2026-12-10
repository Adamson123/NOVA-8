use sap_2_extended::{computer::Computer, core::cpu::State};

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
