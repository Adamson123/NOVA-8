use crate::{computer::Computer, core::cpu::registers::Segmented16Bits};

impl Computer {
    pub fn pcl_load_if_zero(&mut self) {
        if self.cpu.registers.zero.read() {
            self.cpu.registers.pc.write_to_low(self.cpu.wbus.read_u8());
        }
    }

    pub fn pch_load_if_zero(&mut self) {
        if self.cpu.registers.zero.read() {
            self.cpu.registers.pc.write_to_high(self.cpu.wbus.read_u8());
        }
    }

    pub fn pcl_load_if_not_zero(&mut self) {
        if !self.cpu.registers.zero.read() {
            self.cpu.registers.pc.write_to_low(self.cpu.wbus.read_u8());
        }
    }

    pub fn pch_load_if_not_zero(&mut self) {
        if !self.cpu.registers.zero.read() {
            self.cpu.registers.pc.write_to_high(self.cpu.wbus.read_u8());
        }
    }

    pub fn pcl_load_if_carry(&mut self) {
        if self.cpu.registers.carry.read() {
            self.cpu.registers.pc.write_to_low(self.cpu.wbus.read_u8());
        }
    }

    pub fn pch_load_if_carry(&mut self) {
        if self.cpu.registers.carry.read() {
            self.cpu.registers.pc.write_to_high(self.cpu.wbus.read_u8());
        }
    }

    pub fn pcl_load_if_not_carry(&mut self) {
        if !self.cpu.registers.carry.read() {
            self.cpu.registers.pc.write_to_low(self.cpu.wbus.read_u8());
        }
    }

    pub fn pch_load_if_not_carry(&mut self) {
        if !self.cpu.registers.carry.read() {
            self.cpu.registers.pc.write_to_high(self.cpu.wbus.read_u8());
        }
    }
}
