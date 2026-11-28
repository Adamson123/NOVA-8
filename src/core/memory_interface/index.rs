use crate::core::memory_interface::ram::RAM;

pub struct MemoryInterface {
    ram: RAM,
}

impl MemoryInterface {
    pub fn new() -> Self {
        Self { ram: RAM::new() }
    }

    pub fn read(&self, address: u16) -> u8 {
        //TODO: Check the memory to read from based on address range. For now, we only have RAM, so we read from it.
        self.ram.read(address)
    }

    pub fn write(&mut self, address: u16, value: u8) {
        //TODO: Check the memory to write to based on address range. For now, we only have RAM, so we write to it.

        self.ram.write(address, value)
    }
}
