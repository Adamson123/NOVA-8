use crate::core::{
    cpu::{State, CPU},
    microop::MicroOp::{self},
    opcodes::{get_opcode_as_u8, Opcodes::*},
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

    pub fn execute(&mut self, op: &MicroOp) {
        match op {
            MicroOp::PcOut => self.pc_out(),
            MicroOp::PcIn => self.pc_in(),
            MicroOp::PcInc => self.pc_inc(),
            MicroOp::PclIn => self.pcl_in(),
            MicroOp::PchIn => self.pch_in(),

            MicroOp::MarIn => self.mar_in(),
            MicroOp::MarhIn => self.marh_in(),
            MicroOp::MarlIn => self.marl_in(),

            MicroOp::MdrIn => self.mdr_in(),
            MicroOp::MdrOut => self.mdr_out(),

            MicroOp::IrIn => self.ir_in(),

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

            MicroOp::Clr => self.clr(),
        }
    }

    pub fn init(&mut self) {
        let start_address = 0;
        self.ram.write(start_address + 0, get_opcode_as_u8(&LDA));
        self.ram.write(start_address + 1, 235);
        self.ram.write(start_address + 2, get_opcode_as_u8(&LDB));
        self.ram.write(start_address + 3, 124);
        self.ram.write(start_address + 4, get_opcode_as_u8(&LDC));
        self.ram.write(start_address + 5, 13);
        self.ram.write(start_address + 6, get_opcode_as_u8(&LDA));
        self.ram.write(start_address + 7, 25);
        self.ram.write(start_address + 8, get_opcode_as_u8(&JMP));
        self.ram.write(start_address + 9, 21); //PCL
        self.ram.write(start_address + 10, 0); //PCH

        //Data
        self.ram.write(start_address + 20, 111);

        self.ram.write(start_address + 21, get_opcode_as_u8(&LDAA));
        self.ram.write(start_address + 22, 0b01010001); //PCL
        self.ram.write(start_address + 23, 0b100); //PCH
        self.ram.write(start_address + 24, get_opcode_as_u8(&JMP));
        self.ram.write(start_address + 25, 0); //PCL
        self.ram.write(start_address + 26, 0); //PCH

        self.ram.write(start_address + 1105, 172); //PCL

        //  self.registers.ir.write(self.ram.read(0));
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
