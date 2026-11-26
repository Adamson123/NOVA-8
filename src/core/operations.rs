//use dioxus::document;

use crate::core::{
    cpu::{State, CPU},
    microop::MicroOp::{self},
    opcodes::{get_opcode_as_u8, Opcodes::*},
};

impl CPU {
    pub fn fetch(&mut self) {
        //PC -> MAR
        self.pc_out();
        self.mar_in();

        //RAM -> MDR
        self.ram_out();
        self.mdr_in();

        //MDR -> IR
        self.mdr_out();
        self.ir_in();

        //PC++
        self.pc_inc();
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

    // pub fn run(&mut self) {
    //     self.fetch();
    //     loop {
    //         // match self.state {
    //         //     State::Paused => continue,
    //         //     State::Stopped => break,
    //         //     State::Running => {}
    //         // };

    //         //generate signal
    //         // let signals = self
    //         //     .cu
    //         //     .generate_signal(&self.ir.read(), &self.sequencer.read());

    //         // //Sequencer
    //         // self.sequencer.increment();

    //         // for signal in signals {
    //         //     self.execute(&signal);
    //         // }
    //     }
    //  }
}
