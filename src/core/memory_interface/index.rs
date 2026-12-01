use crate::core::memory_interface::ram::RAM;

#[repr(u16)]
enum MemoryBaseAddress {
    ROM = 0x0000,
    RAM = 0x0800,
    VRAM = 0xE000,
}

//enum MemoryInitialPositions {
//     ROM = 0,
//     RAM = 2 * 1024,
//     VRAM = 56 * 1024,
// }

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

        // if address >= 0 || address <= MemoryBaseAddress::RAM as u16 {}

        self.ram.write(address, value)
    }
}
