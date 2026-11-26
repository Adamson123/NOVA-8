use std::{
    alloc::{alloc, dealloc, handle_alloc_error, Layout},
    ptr::NonNull,
};

pub struct RAM {
    memory: NonNull<u8>,
}

impl RAM {
    pub fn new() -> Self {
        let x: usize = 2;
        let layout = Layout::array::<u8>(x.pow(16)).expect("Error creating memory layout");
        let pointer = unsafe { alloc(layout) };

        if pointer.is_null() {
            handle_alloc_error(layout)
        }

        RAM {
            memory: NonNull::new(pointer).expect("Error creating memory"),
        }
    }

    pub fn read(&self, addr: u16) -> u8 {
        unsafe { self.memory.as_ptr().offset(addr as isize).read() }
    }

    pub fn write(&mut self, addr: u16, val: u8) {
        if addr > u16::MAX {
            //Return an error;
            return;
        }

        unsafe {
            self.memory.as_ptr().offset(addr as isize).write(val);
        }
    }
}

impl Drop for RAM {
    fn drop(&mut self) {
        let x: usize = 2;
        let layout = Layout::array::<u8>(x.pow(16)).expect("Error creating memory layout");
        unsafe {
            dealloc(self.memory.as_ptr(), layout);
        }
    }
}
unsafe impl Send for RAM {}
unsafe impl Sync for RAM {}
