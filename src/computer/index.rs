use crate::{
    core::cpu::{State, CPU},
    memory::index::MemoryInterface,
};

pub struct Computer {
    pub cpu: CPU,
    pub memory: MemoryInterface,
    pub state: State,
    pub int_req: bool,
    pub int_ack: bool,
}

impl Computer {
    pub fn new() -> Self {
        Computer {
            cpu: CPU::new(),
            memory: MemoryInterface::new(),
            state: State::Stopped,
            int_req: false,
            int_ack: false,
        }
    }

    pub fn load_program(&mut self, program: Vec<(u16, u8)>) {
        for (addr, byte) in program {
            self.memory.ram.write(addr, byte);
        }
    }

    pub fn step(&mut self) {
        match self.state {
            State::Paused | State::Stopped => return,
            State::Running => {}
        }

        match self
            .cpu
            .cu
            .generate_signal(&self.cpu.registers.ir.read(), &self.cpu.sequencer.read())
        {
            Some(op) => {
                //Sequencer Inc
                self.cpu.sequencer.increment(); //for next micro-operation

                //Execute micro-operations
                for signal in op {
                    self.execute(&signal);
                }
            }
            None => {
                //  self.sequencer.clear();
                self.state = State::Stopped;
            }
        }
    }

    /// Initialize the computer
    pub fn init(&mut self) {
        self.cpu.init();
        self.state = State::Running;
    }
}
