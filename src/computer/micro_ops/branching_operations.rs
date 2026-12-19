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

    pub fn pcl_load_if_less(&mut self) {
        if self.cpu.registers.sign.read() != self.cpu.registers.overflow.read() {
            self.cpu.registers.pc.write_to_low(self.cpu.wbus.read_u8());
        }
    }

    pub fn pch_load_if_less(&mut self) {
        if self.cpu.registers.sign.read() != self.cpu.registers.overflow.read() {
            self.cpu.registers.pc.write_to_high(self.cpu.wbus.read_u8());
        }
    }

    pub fn pcl_load_if_greater_equal(&mut self) {
        if self.cpu.registers.sign.read() == self.cpu.registers.overflow.read() {
            self.cpu.registers.pc.write_to_low(self.cpu.wbus.read_u8());
        }
    }

    pub fn pch_load_if_greater_equal(&mut self) {
        if self.cpu.registers.sign.read() == self.cpu.registers.overflow.read() {
            self.cpu.registers.pc.write_to_high(self.cpu.wbus.read_u8());
        }
    }

    pub fn pcl_load_if_greater(&mut self) {
        if !self.cpu.registers.zero.read()
            && self.cpu.registers.sign.read() == self.cpu.registers.overflow.read()
        {
            self.cpu.registers.pc.write_to_low(self.cpu.wbus.read_u8());
        }
    }

    pub fn pch_load_if_greater(&mut self) {
        if !self.cpu.registers.zero.read()
            && self.cpu.registers.sign.read() == self.cpu.registers.overflow.read()
        {
            self.cpu.registers.pc.write_to_high(self.cpu.wbus.read_u8());
        }
    }

    pub fn pcl_load_if_less_equal(&mut self) {
        if self.cpu.registers.zero.read()
            || self.cpu.registers.sign.read() != self.cpu.registers.overflow.read()
        {
            self.cpu.registers.pc.write_to_low(self.cpu.wbus.read_u8());
        }
    }

    pub fn pch_load_if_less_equal(&mut self) {
        if self.cpu.registers.zero.read()
            || self.cpu.registers.sign.read() != self.cpu.registers.overflow.read()
        {
            self.cpu.registers.pc.write_to_high(self.cpu.wbus.read_u8());
        }
    }

    pub fn pcl_load_if_below(&mut self) {
        if self.cpu.registers.carry.read() {
            self.cpu.registers.pc.write_to_low(self.cpu.wbus.read_u8());
        }
    }

    pub fn pch_load_if_below(&mut self) {
        if self.cpu.registers.carry.read() {
            self.cpu.registers.pc.write_to_high(self.cpu.wbus.read_u8());
        }
    }

    pub fn pcl_load_if_above_equal(&mut self) {
        if !self.cpu.registers.carry.read() {
            self.cpu.registers.pc.write_to_low(self.cpu.wbus.read_u8());
        }
    }

    pub fn pch_load_if_above_equal(&mut self) {
        if !self.cpu.registers.carry.read() {
            self.cpu.registers.pc.write_to_high(self.cpu.wbus.read_u8());
        }
    }

    pub fn pcl_load_if_above(&mut self) {
        if !self.cpu.registers.carry.read() && !self.cpu.registers.zero.read() {
            self.cpu.registers.pc.write_to_low(self.cpu.wbus.read_u8());
        }
    }

    pub fn pch_load_if_above(&mut self) {
        if !self.cpu.registers.carry.read() && !self.cpu.registers.zero.read() {
            self.cpu.registers.pc.write_to_high(self.cpu.wbus.read_u8());
        }
    }

    pub fn pcl_load_if_below_equal(&mut self) {
        if self.cpu.registers.carry.read() || self.cpu.registers.zero.read() {
            self.cpu.registers.pc.write_to_low(self.cpu.wbus.read_u8());
        }
    }

    pub fn pch_load_if_below_equal(&mut self) {
        if self.cpu.registers.carry.read() || self.cpu.registers.zero.read() {
            self.cpu.registers.pc.write_to_high(self.cpu.wbus.read_u8());
        }
    }
}
