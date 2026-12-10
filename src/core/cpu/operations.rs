use crate::{
    core::cpu::{index::CPU, registers::*},
    memory::index::MemoryBaseAddress,
};

impl CPU {
    /// Initialize the CPU
    pub fn init(&mut self) {
        self.wbus.write(0);
        self.registers = Registers::new();
        //TODO: Check on this
        self.registers.pc.write(MemoryBaseAddress::RAM as u16);
        self.sequencer.clear();
        //self.state = State::Running;
    }
    // cpu.rs / operations.rs
}
