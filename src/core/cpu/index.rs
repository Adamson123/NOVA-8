use crate::core::{bus::WBus, cpu::registers::Registers, cu::CU};
use crate::{
    core::cpu::registers::*,
    memory::index::{InMemoryBaseAddress, MemoryBaseAddress},
};

pub enum State {
    Running,
    Paused,
    Stopped,
}

pub struct Sequencer {
    pub state: usize,
}

impl Sequencer {
    pub fn increment(&mut self) {
        self.state += 1;
    }

    pub fn clear(&mut self) {
        // self.state.set(0);
        self.state = 0;
    }

    pub fn read(&self) -> usize {
        //   self.state.read().clone()
        self.state
    }
}

pub struct CPU {
    pub wbus: WBus,
    pub registers: Registers,
    //    pub memory: MemoryInterface,
    pub cu: CU,
    // pub state: State,
    pub sequencer: Sequencer,
}

impl CPU {
    pub fn new() -> Self {
        CPU {
            wbus: WBus { data: 0 },
            registers: Registers::new(),
            //    memory: MemoryInterface::new(),
            cu: CU::new(),
            sequencer: Sequencer { state: 0 },
            //  state: State::Stopped,
        }
    }

    /// Initialize the CPU
    pub fn init(&mut self) {
        self.wbus.write(0);
        self.registers = Registers::new();
        //TODO: Check on this
        self.registers
            .pc
            .write(InMemoryBaseAddress::MainProgram as u16);
        self.registers.sp.write(MemoryBaseAddress::VRAM as u16 - 1);
        self.sequencer.clear();

        //self.state = State::Running;
    }
}
