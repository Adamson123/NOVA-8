use crate::{computer::Computer, core::cpu::registers::Segmented16Bits};

impl Computer {
    pub fn pc_out(&mut self) {
        self.cpu.wbus.write(self.cpu.registers.pc.read());
    }

    pub fn pc_in(&mut self) {
        self.cpu.registers.pc.write(self.cpu.wbus.read());
    }

    pub fn pc_inc(&mut self) {
        self.cpu.registers.pc.increment();
    }

    pub fn pcl_in(&mut self) {
        self.cpu.registers.pc.write_to_low(self.cpu.wbus.read_u8());
    }

    pub fn pch_in(&mut self) {
        self.cpu.registers.pc.write_to_high(self.cpu.wbus.read_u8());
    }

    pub fn pcl_out(&mut self) {
        self.cpu.wbus.write_u8(self.cpu.registers.pc.read_low());
    }

    pub fn pch_out(&mut self) {
        self.cpu.wbus.write_u8(self.cpu.registers.pc.read_high());
    }

    pub fn mar_in(&mut self) {
        self.cpu.registers.mar.write(self.cpu.wbus.read());
    }

    pub fn marl_in(&mut self) {
        self.cpu.registers.mar.write_to_low(self.cpu.wbus.read_u8());
    }

    pub fn marh_in(&mut self) {
        self.cpu
            .registers
            .mar
            .write_to_high(self.cpu.wbus.read_u8());
    }

    pub fn mdr_in(&mut self) {
        self.cpu.registers.mdr.write(self.cpu.wbus.read_u8());
    }

    pub fn mdr_out(&mut self) {
        self.cpu.wbus.write_u8(self.cpu.registers.mdr.read());
    }

    pub fn ir_in(&mut self) {
        self.cpu.registers.ir.write(self.cpu.wbus.read_u8());
    }

    pub fn a_in(&mut self) {
        self.cpu.registers.a.write(self.cpu.wbus.read_u8());
    }

    pub fn a_out(&mut self) {
        self.cpu.wbus.write_u8(self.cpu.registers.a.read());
    }

    pub fn b_in(&mut self) {
        self.cpu.registers.b.write(self.cpu.wbus.read_u8());
    }

    pub fn b_out(&mut self) {
        self.cpu.wbus.write_u8(self.cpu.registers.b.read());
    }

    pub fn c_in(&mut self) {
        self.cpu.registers.c.write(self.cpu.wbus.read_u8());
    }

    pub fn c_out(&mut self) {
        self.cpu.wbus.write_u8(self.cpu.registers.c.read());
    }

    pub fn tmp_in(&mut self) {
        self.cpu.registers.tmp.write(self.cpu.wbus.read_u8());
    }

    pub fn tmp_out(&mut self) {
        self.cpu.wbus.write_u8(self.cpu.registers.tmp.read());
    }

    pub fn tr_in(&mut self) {
        self.cpu.registers.tr.write(self.cpu.wbus.read());
    }

    pub fn tr_out(&mut self) {
        self.cpu.wbus.write(self.cpu.registers.tr.read());
    }

    pub fn trl_in(&mut self) {
        self.cpu.registers.tr.write_to_low(self.cpu.wbus.read_u8());
    }

    pub fn trh_in(&mut self) {
        self.cpu.registers.tr.write_to_high(self.cpu.wbus.read_u8());
    }

    pub fn trl_out(&mut self) {
        self.cpu.wbus.write_u8(self.cpu.registers.tr.read_low());
    }

    pub fn trh_out(&mut self) {
        self.cpu.wbus.write_u8(self.cpu.registers.tr.read_high());
    }
}
