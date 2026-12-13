use std::{
    alloc::{alloc_zeroed, dealloc, handle_alloc_error, Layout},
    ptr::NonNull,
};

use crate::memory::{ram::RAM, rom::ROM, vram::VRAM};

#[repr(u16)]
pub enum MemoryBaseAddress {
    ROM = 0x0000,
    RAM = 0x0800,
    VRAM = 0xE000,
}

//places they will be in their memory
pub enum InMemoryBaseAddressRelative {
    IRsVectorTable = 0,
    MainProgram = (2 * 8) + 1,
}

pub enum InMemoryBaseAddress {
    IRsVectorTable =
        (MemoryBaseAddress::RAM as isize + InMemoryBaseAddressRelative::IRsVectorTable as isize),
    MainProgram =
        (MemoryBaseAddress::RAM as isize + InMemoryBaseAddressRelative::MainProgram as isize),
}

//enum MemoryInitialPositions {
//     ROM = 0,
//     RAM = 2 * 1024,
//     VRAM = 56 * 1024,
// }

pub struct MemoryInterface {
    pub memory: NonNull<u8>,
    pub rom: ROM,
    pub ram: RAM,
    pub vram: VRAM,
}

impl MemoryInterface {
    pub fn new() -> Self {
        let x: usize = 2;
        let layout = Layout::array::<u8>(x.pow(16)).expect("Error creating memory layout");
        let pointer = unsafe { alloc_zeroed(layout) };

        if pointer.is_null() {
            handle_alloc_error(layout)
        }

        MemoryInterface {
            memory: NonNull::new(pointer).expect("Error allocating memory"),
            rom: ROM::from(pointer),
            ram: RAM::from(pointer),
            vram: VRAM::from(pointer),
        }
    }

    pub fn read(&self, address: u16) -> u8 {
        if address < MemoryBaseAddress::RAM as u16 {
            return self.rom.read(address - MemoryBaseAddress::ROM as u16);
        }

        if address >= MemoryBaseAddress::RAM as u16 && address < MemoryBaseAddress::VRAM as u16 {
            return self.ram.read(address - MemoryBaseAddress::RAM as u16);
        }

        if address >= MemoryBaseAddress::VRAM as u16 {
            return self.vram.read(address - MemoryBaseAddress::VRAM as u16);
        }

        return 0;
    }

    pub fn write(&mut self, address: u16, value: u8) {
        if address >= MemoryBaseAddress::RAM as u16 || address < MemoryBaseAddress::VRAM as u16 {
            self.ram
                .write(address - MemoryBaseAddress::RAM as u16, value);
        }

        if address >= MemoryBaseAddress::VRAM as u16 {
            self.vram
                .write(address - MemoryBaseAddress::VRAM as u16, value);
        }
    }
}

impl Drop for MemoryInterface {
    fn drop(&mut self) {
        let x: usize = 2;
        let layout = Layout::array::<u8>(x.pow(16)).expect("Error creating memory layout");
        unsafe {
            dealloc(self.memory.as_ptr(), layout);
        }
    }
}

pub fn from_rom_base_address(address: u16) -> u16 {
    MemoryBaseAddress::ROM as u16 + address
}

pub fn from_ram_base_address(address: u16) -> u16 {
    MemoryBaseAddress::RAM as u16 + address
}

pub fn from_main_program_base_address(address: u16) -> u16 {
    InMemoryBaseAddress::MainProgram as u16 + address
}

pub fn from_main_program_base_address_relative(address: u16) -> u16 {
    InMemoryBaseAddressRelative::MainProgram as u16 + address
}

pub fn from_irs_vector_table_base_address(address: u16) -> u16 {
    InMemoryBaseAddress::IRsVectorTable as u16 + address
}

pub fn from_irs_vector_table_base_address_relative(address: u16) -> u16 {
    InMemoryBaseAddressRelative::IRsVectorTable as u16 + address
}

pub fn from_vram_base_address(address: u16) -> u16 {
    MemoryBaseAddress::VRAM as u16 + address
}
