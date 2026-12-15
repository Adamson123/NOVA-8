mod common;

use common::{load, run};
use sap_2_extended::{
    core::{cpu::registers::Segmented16Bits, cu::Opcodes},
    devices::timer::TimerPorts,
    memory::index::{from_main_program_base_address, InMemoryBaseAddress},
};
use std::time::{Duration, Instant};

#[test]
fn register_interrupts_to_vector_table() {
    let handler_address = from_main_program_base_address(0x40);
    let [handler_high, handler_low] = handler_address.to_be_bytes();
    let vector_address = InMemoryBaseAddress::IRsVectorTable as u16;
    let [vector_high, vector_low] = vector_address.to_be_bytes();
    let [high_byte_address_high, high_byte_address_low] = (vector_address + 1).to_be_bytes();

    let mut computer = load(&[
        Opcodes::LDT as u8,
        handler_low,
        Opcodes::STTA as u8,
        vector_low,
        vector_high,
        Opcodes::LDT as u8,
        handler_high,
        Opcodes::STTA as u8,
        high_byte_address_low,
        high_byte_address_high,
    ]);
    run(&mut computer, 40);

    assert_eq!(computer.memory.read(vector_address), handler_low);
    assert_eq!(computer.memory.read(vector_address + 1), handler_high);
}

#[test]
fn timer_interrupt_runs_registered_handler() {
    const HANDLER_OFFSET: u16 = 0x40;
    const HANDLER_MARKER: u8 = 0xA5;
    const MAIN_LOOP_OFFSET: u16 = 18;

    let handler_address = from_main_program_base_address(HANDLER_OFFSET);
    let [handler_high, handler_low] = handler_address.to_be_bytes();
    let main_loop_address = from_main_program_base_address(MAIN_LOOP_OFFSET);
    let [main_loop_high, main_loop_low] = main_loop_address.to_be_bytes();
    let vector_address = InMemoryBaseAddress::IRsVectorTable as u16;
    let [vector_high, vector_low] = vector_address.to_be_bytes();
    let [handler_high_address_high, handler_high_address_low] = (vector_address + 1).to_be_bytes();

    // Load the program that registers the interrupt handler in the vector table
    let mut program = vec![
        Opcodes::LDT as u8,
        handler_low, //data
        Opcodes::STTA as u8,
        vector_low,  //addr
        vector_high, //addr
        Opcodes::LDT as u8,
        handler_high, //data
        Opcodes::STTA as u8,
        handler_high_address_low,  //addr
        handler_high_address_high, //addr
        // Set the timer's target to one tick, then enable it using OUT.
        Opcodes::LDA as u8,
        1,
        Opcodes::OUT as u8,
        TimerPorts::SetTarget as u8,
        Opcodes::LDA as u8,
        1,
        Opcodes::OUT as u8,
        TimerPorts::EnableDisable as u8,
        // Keep the main program away from the handler while waiting for the IRQ.
        Opcodes::JMP as u8,
        main_loop_low,
        main_loop_high,
    ];
    // Pad the main program up to the handler's address.
    program.resize(HANDLER_OFFSET as usize, Opcodes::NOP as u8);
    // The handler sets a marker, then RET should restore the interrupted PC and stack pointer.
    program.extend([Opcodes::LDA as u8, HANDLER_MARKER, Opcodes::RET as u8]);

    let mut computer = load(&program);

    // Run the program to register the interrupt handler and set the timer.
    //   run(&mut computer, 40);

    // Execute both LDA/OUT pairs: set the timer target on port 2, then enable it on port 1.
    //  run(&mut computer, 28);

    let initial_stack_pointer = computer.cpu.registers.sp.read();
    // Define a deadline for the test to avoid infinite loops in case of failure
    let deadline = Instant::now() + Duration::from_secs(2);
    // Continue until the handler runs and RET restores the stack pointer.
    //We are usiing this because we can't really predict how long the computer needs to run before the interrupt is handled, so we will run it until the handler is executed or until a timeout occurs.
    while (computer.cpu.registers.a.read() != HANDLER_MARKER
        || computer.cpu.registers.sp.read() != initial_stack_pointer)
        && Instant::now() < deadline
    {
        computer.step();
        std::thread::sleep(Duration::from_millis(1));
    }

    //Stop the timer thread
    computer.devices.timer.device.stop();

    assert_eq!(computer.cpu.registers.a.read(), HANDLER_MARKER);
    assert_eq!(computer.cpu.registers.sp.read(), initial_stack_pointer);
    assert_eq!(computer.cpu.registers.pc.read(), main_loop_address);
}
