use crate::core::memory_interface::index::MemoryBaseAddress;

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
        let [pch, pcl] = val.to_be_bytes();

        self.pcl = pcl;
        self.pch = pch;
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

pub struct SP {
    pub spl: u8,
    pub sph: u8,
}

impl SP {
    pub fn write(&mut self, val: u16) {
        // self.memory = val;
        let [high, pcl] = val.to_be_bytes();

        self.sph = high;
        self.spl = pcl;
    }

    pub fn write_to_spl(&mut self, val: u8) {
        self.spl = val;
    }

    pub fn write_to_sph(&mut self, val: u8) {
        self.sph = val;
    }

    pub fn read(&self) -> u16 {
        u16::from_be_bytes([self.sph, self.spl])
    }

    pub fn increment(&mut self) {
        let (spl, carry) = self.spl.overflowing_add(1);

        self.spl = spl;

        if carry {
            self.sph = self.sph.wrapping_add(1);
        }
    }

    pub fn decrement(&mut self) {
        let (spl, borrow) = self.spl.overflowing_sub(1);

        self.spl = spl;

        if borrow {
            self.sph = self.sph.wrapping_sub(1);
        }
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

pub struct OneBitRegister {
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
    //Special purpose registers
    pub pc: PC,
    pub mar: MAR,
    pub sp: SP,
    pub mdr: EightBitRegister,
    pub ir: EightBitRegister,
    pub tr: EightBitRegister,

    //General purpose registers
    pub a: EightBitRegister,
    pub b: EightBitRegister,
    pub c: EightBitRegister,
    pub tmp: EightBitRegister,

    //Flags
    pub carry: OneBitRegister,
    pub zero: OneBitRegister,
    pub sign: OneBitRegister,
}

impl Registers {
    pub fn new() -> Self {
        let eight_bit_register = EightBitRegister { memory: 0 };
        let mut sp = SP { spl: 0, sph: 0 };
        sp.write(MemoryBaseAddress::VRAM as u16 - 1);
        Registers {
            pc: PC { pcl: 0, pch: 0 },
            mar: MAR { marl: 0, marh: 0 },
            sp,
            mdr: eight_bit_register.clone(),
            tr: eight_bit_register.clone(),

            ir: eight_bit_register.clone(),
            a: eight_bit_register.clone(),
            b: eight_bit_register.clone(),
            c: eight_bit_register.clone(),
            tmp: eight_bit_register.clone(),

            carry: OneBitRegister { memory: false },
            zero: OneBitRegister { memory: false },
            sign: OneBitRegister { memory: false },
        }
    }
}
