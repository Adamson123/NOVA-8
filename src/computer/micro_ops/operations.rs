use crate::{
    computer::{Computer, MicroOp},
    core::cpu::{registers::Segmented16Bits, State},
};

impl Computer {
    pub fn ram_in(&mut self) {
        self.memory
            .write(self.cpu.registers.mar.read(), self.cpu.registers.mdr.read());
    }

    pub fn ram_out(&mut self) {
        let val = self.memory.read(self.cpu.registers.mar.read());
        self.cpu.wbus.write_u8(val);
    }

    pub fn output(&mut self) {
        //Output the value in the A register to the output port specified in the MDR register
        self.input_into_devices(self.cpu.registers.mdr.read(), self.cpu.registers.a.read());
    }

    pub fn input(&mut self) {
        if let Ok(data) = self.output_from_devices(self.cpu.registers.mdr.read()) {
            self.cpu.registers.a.write(data);
        } else {
            //self.cpu.registers.exception.write(true);
        }
    }

    pub fn halt(&mut self) {
        self.state = State::Stopped;
    }

    pub fn execute(&mut self, op: &MicroOp) {
        match op {
            MicroOp::PcOut => self.pc_out(),
            MicroOp::PcIn => self.pc_in(),
            MicroOp::PcInc => self.pc_inc(),
            MicroOp::PclIn => self.pcl_in(),
            MicroOp::PchIn => self.pch_in(),
            MicroOp::PclOut => self.pcl_out(),
            MicroOp::PchOut => self.pch_out(),

            MicroOp::MarIn => self.mar_in(),
            MicroOp::MarhIn => self.marh_in(),
            MicroOp::MarlIn => self.marl_in(),

            MicroOp::MdrIn => self.mdr_in(),
            MicroOp::MdrOut => self.mdr_out(),

            MicroOp::IrIn => self.ir_in(),

            MicroOp::TrIn => self.tr_in(),
            MicroOp::TrOut => self.tr_out(),
            MicroOp::TrlIn => self.trl_in(),
            MicroOp::TrhIn => self.trh_in(),
            MicroOp::TrlOut => self.trl_out(),
            MicroOp::TrhOut => self.trh_out(),

            MicroOp::AIn => self.a_in(),
            MicroOp::AOut => self.a_out(),

            MicroOp::BIn => self.b_in(),
            MicroOp::BOut => self.b_out(),

            MicroOp::CIn => self.c_in(),
            MicroOp::COut => self.c_out(),

            MicroOp::TmpIn => self.tmp_in(),
            MicroOp::TmpOut => self.tmp_out(),

            MicroOp::RamIn => self.ram_in(),
            MicroOp::RamOut => self.ram_out(),

            MicroOp::AluAdd => self.alu_add(),
            MicroOp::AluSub => self.alu_sub(),
            MicroOp::AluMul => self.alu_mul(),
            MicroOp::AluIMul => self.alu_imul(),
            MicroOp::AluDiv => self.alu_div(),
            MicroOp::AluIDiv => self.alu_idiv(),
            MicroOp::AluInc => self.alu_inc(),
            MicroOp::AluDec => self.alu_dec(),

            MicroOp::AluAnd => self.alu_and(),
            MicroOp::AluOr => self.alu_or(),
            MicroOp::AluXor => self.alu_xor(),
            MicroOp::AluNot => self.alu_not(),

            MicroOp::AluCmp => self.alu_cmp(),

            MicroOp::PclLoadIfZero => self.pcl_load_if_zero(),
            MicroOp::PchLoadIfZero => self.pch_load_if_zero(),
            MicroOp::PclLoadIfNotZero => self.pcl_load_if_not_zero(),
            MicroOp::PchLoadIfNotZero => self.pch_load_if_not_zero(),

            MicroOp::PclLoadIfCarry => self.pcl_load_if_carry(),
            MicroOp::PchLoadIfCarry => self.pch_load_if_carry(),
            MicroOp::PclLoadIfNotCarry => self.pcl_load_if_not_carry(),
            MicroOp::PchLoadIfNotCarry => self.pch_load_if_not_carry(),

            MicroOp::PclLoadIfLess => self.pcl_load_if_less(),
            MicroOp::PchLoadIfLess => self.pch_load_if_less(),
            MicroOp::PclLoadIfGreater => self.pcl_load_if_greater(),
            MicroOp::PchLoadIfGreater => self.pch_load_if_greater(),
            MicroOp::PclLoadIfLessEqual => self.pcl_load_if_less_equal(),
            MicroOp::PchLoadIfLessEqual => self.pch_load_if_less_equal(),
            MicroOp::PclLoadIfGreaterEqual => self.pcl_load_if_greater_equal(),
            MicroOp::PchLoadIfGreaterEqual => self.pch_load_if_greater_equal(),

            MicroOp::PclLoadIfBelow => self.pcl_load_if_below(),
            MicroOp::PchLoadIfBelow => self.pch_load_if_below(),
            MicroOp::PclLoadIfAbove => self.pcl_load_if_above(),
            MicroOp::PchLoadIfAbove => self.pch_load_if_above(),
            MicroOp::PclLoadIfBelowEqual => self.pcl_load_if_below_equal(),
            MicroOp::PchLoadIfBelowEqual => self.pch_load_if_below_equal(),
            MicroOp::PclLoadIfAboveEqual => self.pcl_load_if_above_equal(),
            MicroOp::PchLoadIfAboveEqual => self.pch_load_if_above_equal(),

            MicroOp::SpIn => self.sp_in(),
            MicroOp::SpOut => self.sp_out(),
            MicroOp::SplIn => self.spl_in(),
            MicroOp::SplOut => self.spl_out(),
            MicroOp::SpInc => self.sp_inc(),
            MicroOp::SpDec => self.sp_dec(),
            MicroOp::SphIn => self.sph_in(),
            MicroOp::SphOut => self.sph_out(),

            MicroOp::OUTPUT => self.output(),
            MicroOp::INPUT => self.input(),

            MicroOp::Clr => self.clr(),
            MicroOp::HALT => self.halt(),
        }
    }
}
