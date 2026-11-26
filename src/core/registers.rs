// pub struct MDR {
//     pub memory: u8,
// }

// impl MDR {
//     pub fn write(&mut self, val: u8) {
//         self.memory = val;
//     }

//     pub fn read(&self) -> u8 {
//         self.memory
//     }
// }

// pub struct IR {
//     pub memory: u8,
// }

// impl IR {
//     pub fn write(&mut self, val: u8) {
//         self.memory = val;
//     }

//     pub fn read(&self) -> u8 {
//         self.memory
//     }
// }

pub struct PC {
    pub pcl: u8,
    pub pch: u8,
}

impl PC {
    pub fn increment(&mut self) {
        let (pcl, carry) = self.pcl.overflowing_add(1);

        self.pcl = pcl;

        if carry {
            self.pch = self.pch.wrapping_add(1);
        }
    }

    pub fn write(&mut self, val: u16) {
        // self.memory = val;
        let [high, pcl] = val.to_be_bytes();

        self.pch = high;
        self.pcl = pcl;
    }

    pub fn write_to_pcl(&mut self, val: u8) {
        self.pcl = val;
    }

    pub fn write_to_pch(&mut self, val: u8) {
        self.pch = val;
    }

    pub fn read(&self) -> u16 {
        u16::from_be_bytes([self.pch, self.pcl])
    }
}

// pub struct MAR {
//     pub memory: u16,
// }

// impl MAR {
//     pub fn write(&mut self, val: u16) {
//         self.memory = val;
//     }

//     pub fn read(&self) -> u16 {
//         self.memory
//     }
// }

pub struct MAR {
    pub marl: u8,
    pub marh: u8,
}

impl MAR {
    pub fn write(&mut self, val: u16) {
        // self.memory = val;
        let [high, pcl] = val.to_be_bytes();

        self.marh = high;
        self.marl = pcl;
    }

    pub fn write_to_marl(&mut self, val: u8) {
        self.marl = val;
    }

    pub fn write_to_marh(&mut self, val: u8) {
        self.marh = val;
    }

    pub fn read(&self) -> u16 {
        u16::from_be_bytes([self.marh, self.marl])
    }
}

#[derive(Clone)]
pub struct EightBitRegister {
    pub memory: u8,
}

impl EightBitRegister {
    pub fn write(&mut self, val: u8) {
        self.memory = val;
    }

    pub fn read(&self) -> u8 {
        self.memory
    }
}

struct OneBitRegister {
    pub memory: bool,
}

impl OneBitRegister {
    pub fn write(&mut self, val: bool) {
        self.memory = val;
    }

    pub fn read(&self) -> bool {
        self.memory
    }
}

pub struct Registers {
    pub pc: PC,
    pub mar: MAR,
    pub mdr: EightBitRegister,
    pub ir: EightBitRegister,
    pub a: EightBitRegister,
    pub b: EightBitRegister,
    pub c: EightBitRegister,
    pub tmp: EightBitRegister,
}

impl Registers {
    pub fn new() -> Self {
        let eight_bit_register = EightBitRegister { memory: 0 };
        Registers {
            pc: PC { pcl: 0, pch: 0 },
            mar: MAR { marl: 0, marh: 0 },
            mdr: eight_bit_register.clone(),
            ir: eight_bit_register.clone(),
            a: eight_bit_register.clone(),
            b: eight_bit_register.clone(),
            c: eight_bit_register.clone(),
            tmp: eight_bit_register.clone(),
        }
    }
}
