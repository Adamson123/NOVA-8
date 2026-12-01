use std::ptr::NonNull;

use crate::core::memory_interface::index::MemoryBaseAddress;

pub struct RAM {
    pub memory: NonNull<u8>,
}

impl RAM {
    pub fn from(pointer: *mut u8) -> Self {
        unsafe {
            RAM {
                memory: NonNull::new(pointer.offset(MemoryBaseAddress::RAM as isize))
                    .expect("RAM: Error allocating memory"),
            }
        }
    }

    pub fn read(&self, addr: u16) -> u8 {
        unsafe { self.memory.as_ptr().offset(addr as isize).read() }
    }

    pub fn write(&mut self, addr: u16, val: u8) {
        unsafe {
            self.memory.as_ptr().offset(addr as isize).write(val);
        }
    }
}
