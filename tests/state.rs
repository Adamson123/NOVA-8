use sap_2_extended::core::cpu::{State, CPU};

#[test]
fn init_resets_cpu_state() {
    let mut cpu = CPU::new();
    cpu.registers.a.write(0xAA);
    cpu.sequencer.increment();
    cpu.state = State::Stopped;

    cpu.init();

    assert_eq!(cpu.registers.a.read(), 0);
    assert_eq!(cpu.sequencer.read(), 0);
    assert!(matches!(cpu.state, State::Running));
}
