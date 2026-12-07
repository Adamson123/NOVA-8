use crate::core::{
    cpu::{
        index::{State, CPU},
        MicroOp,
    },
    memory_interface::index::MemoryBaseAddress,
    registers::*,
};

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
        self.registers.pc.write_to_low(self.wbus.read_u8());
    }

    pub fn pch_in(&mut self) {
        self.registers.pc.write_to_high(self.wbus.read_u8());
    }

    pub fn pcl_out(&mut self) {
        self.wbus.write_u8(self.registers.pc.read_low());
    }

    pub fn pch_out(&mut self) {
        self.wbus.write_u8(self.registers.pc.read_high());
    }

    pub fn mar_in(&mut self) {
        self.registers.mar.write(self.wbus.read());
    }

    pub fn marl_in(&mut self) {
        self.registers.mar.write_to_low(self.wbus.read_u8());
    }

    pub fn marh_in(&mut self) {
        self.registers.mar.write_to_high(self.wbus.read_u8());
    }

    pub fn ram_in(&mut self) {
        self.memory
            .write(self.registers.mar.read(), self.registers.mdr.read());
    }

    pub fn ram_out(&mut self) {
        let val = self.memory.read(self.registers.mar.read());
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

    pub fn tr_in(&mut self) {
        self.registers.tr.write(self.wbus.read());
    }

    pub fn tr_out(&mut self) {
        self.wbus.write(self.registers.tr.read());
    }

    pub fn trl_in(&mut self) {
        self.registers.tr.write_to_low(self.wbus.read_u8());
    }

    pub fn trh_in(&mut self) {
        self.registers.tr.write_to_high(self.wbus.read_u8());
    }

    pub fn trl_out(&mut self) {
        self.wbus.write_u8(self.registers.tr.read_low());
    }

    pub fn trh_out(&mut self) {
        self.wbus.write_u8(self.registers.tr.read_high());
    }

    pub fn alu_add(&mut self) {
        let (res, carry) = self
            .registers
            .a
            .read()
            .overflowing_add(self.registers.b.read());

        self.wbus.write_u8(res);
        self.registers.carry.write(carry);
    }

    pub fn alu_sub(&mut self) {
        let (res, carry) = self
            .registers
            .a
            .read()
            .overflowing_sub(self.registers.b.read());

        self.wbus.write_u8(res);
        self.registers.carry.write(carry);
    }

    pub fn alu_mul(&mut self) {
        let (res, carry) = self
            .registers
            .a
            .read()
            .overflowing_mul(self.registers.b.read());

        self.wbus.write_u8(res);
        self.registers.carry.write(carry);
    }

    pub fn alu_div(&mut self) {
        let a = self.registers.a.read();
        let b = self.registers.b.read();

        if b == 0 {
            // Handle division by zero
            self.registers.carry.write(true); // Set carry flag to indicate error
            self.wbus.write_u8(0); // Write 0 to the bus as a placeholder
        } else {
            let res = a / b;
            self.wbus.write_u8(res);
            self.registers.carry.write(false); // Clear carry flag
        }
    }

    pub fn alu_inc(&mut self) {
        let (res, carry) = self.registers.a.read().overflowing_add(1);
        self.wbus.write_u8(res);
        self.registers.carry.write(carry);
    }

    pub fn alu_dec(&mut self) {
        let (res, carry) = self.registers.a.read().overflowing_sub(1);
        self.wbus.write_u8(res);
        self.registers.carry.write(carry);
    }

    pub fn alu_and(&mut self) {
        let res = self.registers.a.read() & self.registers.b.read();
        self.wbus.write_u8(res);
        self.registers.carry.write(false); // Clear carry flag
    }

    pub fn alu_or(&mut self) {
        let res = self.registers.a.read() | self.registers.b.read();
        self.wbus.write_u8(res);
        self.registers.carry.write(false); // Clear carry flag
    }

    pub fn alu_xor(&mut self) {
        let res = self.registers.a.read() ^ self.registers.b.read();
        self.wbus.write_u8(res);
        self.registers.carry.write(false); // Clear carry flag
    }

    pub fn alu_not(&mut self) {
        let res = !self.registers.a.read();
        self.wbus.write_u8(res);
        self.registers.carry.write(false); // Clear carry flag
    }

    pub fn alu_cmp(&mut self) {
        let a = self.registers.a.read();
        let b = self.registers.b.read();

        if a == b {
            self.registers.zero.write(true); // Set carry flag to indicate equality
        } else {
            self.registers.zero.write(false); // Clear carry flag
        }
    }

    pub fn pcl_load_if_zero(&mut self) {
        if self.registers.zero.read() {
            self.registers.pc.write_to_low(self.wbus.read_u8());
        }
    }

    pub fn pch_load_if_zero(&mut self) {
        if self.registers.zero.read() {
            self.registers.pc.write_to_high(self.wbus.read_u8());
        }
    }

    pub fn pcl_load_if_not_zero(&mut self) {
        if !self.registers.zero.read() {
            self.registers.pc.write_to_low(self.wbus.read_u8());
        }
    }

    pub fn pch_load_if_not_zero(&mut self) {
        if !self.registers.zero.read() {
            self.registers.pc.write_to_high(self.wbus.read_u8());
        }
    }

    pub fn pcl_load_if_carry(&mut self) {
        if self.registers.carry.read() {
            self.registers.pc.write_to_low(self.wbus.read_u8());
        }
    }

    pub fn pch_load_if_carry(&mut self) {
        if self.registers.carry.read() {
            self.registers.pc.write_to_high(self.wbus.read_u8());
        }
    }

    pub fn pcl_load_if_not_carry(&mut self) {
        if !self.registers.carry.read() {
            self.registers.pc.write_to_low(self.wbus.read_u8());
        }
    }

    pub fn pch_load_if_not_carry(&mut self) {
        if !self.registers.carry.read() {
            self.registers.pc.write_to_high(self.wbus.read_u8());
        }
    }

    pub fn sp_in(&mut self) {
        self.registers.sp.write(self.wbus.read());
    }

    pub fn sp_out(&mut self) {
        self.wbus.write(self.registers.sp.read());
    }

    pub fn sp_inc(&mut self) {
        self.registers.sp.increment();
    }

    pub fn sp_dec(&mut self) {
        self.registers.sp.decrement();
    }

    pub fn spl_out(&mut self) {
        self.wbus.write_u8(self.registers.sp.read_low());
    }

    pub fn sph_out(&mut self) {
        self.wbus.write_u8(self.registers.sp.read_high());
    }

    pub fn spl_in(&mut self) {
        self.registers.sp.write_to_low(self.wbus.read_u8());
    }

    pub fn sph_in(&mut self) {
        self.registers.sp.write_to_high(self.wbus.read_u8());
    }

    pub fn clr(&mut self) {
        self.sequencer.clear();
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
            MicroOp::AluDiv => self.alu_div(),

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

            MicroOp::SpIn => self.sp_in(),
            MicroOp::SpOut => self.sp_out(),
            MicroOp::SplIn => self.spl_in(),
            MicroOp::SplOut => self.spl_out(),
            MicroOp::SpInc => self.sp_inc(),
            MicroOp::SpDec => self.sp_dec(),
            MicroOp::SphIn => self.sph_in(),
            MicroOp::SphOut => self.sph_out(),

            MicroOp::Clr => self.clr(),
        }
    }

    pub fn load_program(&mut self, program: Vec<(u16, u8)>) {
        for (addr, byte) in program {
            self.memory.ram.write(addr, byte);
        }
    }

    pub fn init(&mut self) {
        self.wbus.write(0);
        self.registers = Registers::new();
        //TODO: Check on this
        self.registers.pc.write(MemoryBaseAddress::RAM as u16);
        self.sequencer.clear();
        self.state = State::Running;
    }
    // cpu.rs / operations.rs
    pub fn step(&mut self) {
        match self.state {
            State::Paused | State::Stopped => return,
            State::Running => {}
            _ => {}
        }

        match self
            .cu
            .generate_signal(&self.registers.ir.read(), &self.sequencer.read())
        {
            Some(op) => {
                //Sequencer Inc
                self.sequencer.increment(); //for next micro-operation

                //Execute micro-operations
                for signal in op {
                    self.execute(&signal);
                }
            }
            None => {
                // document::eval("console.log('No more micro-operations to execute!')");
                //  self.sequencer.clear();
                self.state = State::Stopped;
            }
        }
    }
}
