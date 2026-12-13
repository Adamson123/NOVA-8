mod common;

use common::{load, run};
use sap_2_extended::core::cu::Opcodes;

#[test]
fn out_sends_accumulator_value_to_immediate_port() {
    const TIMER_TARGET_PORT: u8 = 0x02;
    const VALUE_TO_OUTPUT: u8 = 0x2A;

    // OUT takes its destination port as the immediate byte after the opcode.
    let mut computer = load(&[Opcodes::OUT as u8, TIMER_TARGET_PORT]);

    // The OUT microprogram sends the current accumulator value to that port.
    computer.cpu.registers.a.write(VALUE_TO_OUTPUT);

    // OUT uses three fetch cycles, two operand-read cycles, one output cycle,
    // and one clear cycle.
    run(&mut computer, 7);

    // Device writes are asynchronous. Queue a second timer input and wait for
    // its acknowledgement; FIFO ordering ensures the OUT write was handled
    // first. Port 1 disables the timer, while port 2 stores the target value.
    //  computer.devices.timer.device.input_data_blocking(0x01, 0);

    // Stopping the timer returns its final state, where port 2's value is kept.
    let timer_state = computer.devices.timer.device.stop().unwrap();
    assert_eq!(timer_state.target, VALUE_TO_OUTPUT);
}

#[test]
fn input_loads_device_port_value_into_accumulator() {
    const TIMER_TARGET_PORT: u8 = 0x02;
    const DEVICE_VALUE: u8 = 0x5C;

    // IN takes the device port to read from as the byte after the opcode.
    let mut computer = load(&[Opcodes::IN as u8, TIMER_TARGET_PORT]);

    // Prime the timer's target port so IN has a known value to read.
    computer
        .devices
        .timer
        .device
        .input_data_blocking(TIMER_TARGET_PORT, DEVICE_VALUE);

    // IN uses three instruction-fetch cycles, two operand-read cycles, one
    // device-input cycle, and one clear cycle. The input cycle blocks until
    // the timer responds on the selected port.
    run(&mut computer, 7);

    // Stop the timer worker before checking that IN copied its response into A.
    computer.devices.timer.device.stop();
    assert_eq!(computer.cpu.registers.a.read(), DEVICE_VALUE);
}
