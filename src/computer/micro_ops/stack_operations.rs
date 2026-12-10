use crate::{computer::Computer, core::cpu::registers::Segmented16Bits};

impl Computer {
    pub fn sp_in(&mut self) {
        self.cpu.registers.sp.write(self.cpu.wbus.read());
    }

    pub fn sp_out(&mut self) {
        self.cpu.wbus.write(self.cpu.registers.sp.read());
    }

    pub fn sp_inc(&mut self) {
        self.cpu.registers.sp.increment();
    }

    pub fn sp_dec(&mut self) {
        self.cpu.registers.sp.decrement();
    }

    pub fn spl_out(&mut self) {
        self.cpu.wbus.write_u8(self.cpu.registers.sp.read_low());
    }

    pub fn sph_out(&mut self) {
        self.cpu.wbus.write_u8(self.cpu.registers.sp.read_high());
    }

    pub fn spl_in(&mut self) {
        self.cpu.registers.sp.write_to_low(self.cpu.wbus.read_u8());
    }

    pub fn sph_in(&mut self) {
        self.cpu.registers.sp.write_to_high(self.cpu.wbus.read_u8());
    }
}
