use crate::core::cpu::CPU;

#[derive(Debug, Clone, Copy)]
pub enum MicroOp {
    PcOut,
    PcIn,
    PcInc,
    PclIn,
    PchIn,

    MarIn,
    MarlIn,
    MarhIn,

    MdrIn,
    MdrOut,

    IrIn,

    AIn,
    AOut,

    BIn,
    BOut,

    CIn,
    COut,

    TmpIn,
    TmpOut,

    RamIn,
    RamOut,

    Clr,
}

impl CPU {
    pub fn pc_out(&mut self) {
        self.wbus.write(self.registers.pc.read());
    }

    pub fn pc_in(&mut self) {
        self.registers.pc.write(self.wbus.read());
    }

    pub fn pc_inc(&mut self) {
        self.registers.pc.increment();
    }

    pub fn pcl_in(&mut self) {
        self.registers.pc.write_to_pcl(self.wbus.read_u8());
    }

    pub fn pch_in(&mut self) {
        self.registers.pc.write_to_pch(self.wbus.read_u8());
    }

    pub fn mar_in(&mut self) {
        self.registers.mar.write(self.wbus.read());
    }

    pub fn marl_in(&mut self) {
        self.registers.mar.write_to_marl(self.wbus.read_u8());
    }

    pub fn marh_in(&mut self) {
        self.registers.mar.write_to_marh(self.wbus.read_u8());
    }

    pub fn ram_in(&mut self) {
        self.ram
            .write(self.registers.mar.read(), self.registers.mdr.read());
    }

    pub fn ram_out(&mut self) {
        let val = self.ram.read(self.registers.mar.read());
        self.wbus.write_u8(val);
    }

    pub fn mdr_in(&mut self) {
        self.registers.mdr.write(self.wbus.read_u8());
    }

    pub fn mdr_out(&mut self) {
        self.wbus.write_u8(self.registers.mdr.read());
    }

    pub fn ir_in(&mut self) {
        self.registers.ir.write(self.wbus.read_u8());
    }

    pub fn a_in(&mut self) {
        self.registers.a.write(self.wbus.read_u8());
    }

    pub fn a_out(&mut self) {
        self.wbus.write_u8(self.registers.a.read());
    }

    pub fn b_in(&mut self) {
        self.registers.b.write(self.wbus.read_u8());
    }

    pub fn b_out(&mut self) {
        self.wbus.write_u8(self.registers.b.read());
    }

    pub fn c_in(&mut self) {
        self.registers.c.write(self.wbus.read_u8());
    }

    pub fn c_out(&mut self) {
        self.wbus.write_u8(self.registers.c.read());
    }

    pub fn tmp_in(&mut self) {
        self.registers.tmp.write(self.wbus.read_u8());
    }

    pub fn tmp_out(&mut self) {
        self.wbus.write_u8(self.registers.tmp.read());
    }

    pub fn clr(&mut self) {
        self.sequencer.clear();
    }
}
