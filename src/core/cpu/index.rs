use crate::core::{
    bus::WBus, cu::CU, memory_interface::index::MemoryInterface, registers::Registers,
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

    pub memory: MemoryInterface,
    pub cu: CU,

    pub state: State,
    pub sequencer: Sequencer,
}

impl CPU {
    pub fn new() -> Self {
        CPU {
            wbus: WBus { data: 0 },
            registers: Registers::new(),
            memory: MemoryInterface::new(),
            cu: CU::new(),
            sequencer: Sequencer { state: 0 },
            state: State::Stopped,
        }
    }
}
