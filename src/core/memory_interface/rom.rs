use std::{
    alloc::{alloc_zeroed, dealloc, handle_alloc_error, Layout},
    ptr::NonNull,
};

use crate::core::memory_interface::index::MemoryBaseAddress;

pub struct ROM {
    pub memory: NonNull<u8>,
}

impl ROM {
    pub fn from(pointer: *mut u8) -> Self {
        unsafe {
            ROM {
                memory: NonNull::new(pointer.offset(MemoryBaseAddress::ROM as isize))
                    .expect("ROM: Error allocating memory"),
            }
        }
    }

    pub fn read(&self, addr: u16) -> u8 {
        unsafe { self.memory.as_ptr().offset(addr as isize).read() }
    }

    // pub fn write(&mut self, addr: u16, val: u8) {
    //     unsafe {
    //         self.memory.as_ptr().offset(addr as isize).write(val);
    //     }
    // }
}
