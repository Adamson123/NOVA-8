pub trait Segmented16Bits {
    fn read_high(&self) -> u8;
    fn read_low(&self) -> u8;
    fn write_to_low(&mut self, val: u8);
    fn write_to_high(&mut self, val: u8);

    fn write(&mut self, val: u16) {
        let [high, low] = val.to_be_bytes();
        self.write_to_high(high);
        self.write_to_low(low);
    }
    fn read(&self) -> u16 {
        u16::from_be_bytes([self.read_high(), self.read_low()])
    }
}

pub struct PC {
    pub low: u8,
    pub high: u8,
}

impl PC {
    pub fn increment(&mut self) {
        let (low, carry) = self.low.overflowing_add(1);

        self.low = low;

        if carry {
            self.high = self.high.wrapping_add(1);
        }
    }

    pub fn new() -> Self {
        PC { low: 0, high: 0 }
    }
}

impl Segmented16Bits for PC {
    fn read_high(&self) -> u8 {
        self.high
    }

    fn read_low(&self) -> u8 {
        self.low
    }

    fn write_to_low(&mut self, val: u8) {
        self.low = val;
    }

    fn write_to_high(&mut self, val: u8) {
        self.high = val;
    }
}

pub struct MAR {
    pub low: u8,
    pub high: u8,
}

impl MAR {
    pub fn new() -> Self {
        MAR { low: 0, high: 0 }
    }
}

impl Segmented16Bits for MAR {
    fn read_high(&self) -> u8 {
        self.high
    }

    fn read_low(&self) -> u8 {
        self.low
    }

    fn write_to_low(&mut self, val: u8) {
        self.low = val;
    }

    fn write_to_high(&mut self, val: u8) {
        self.high = val;
    }
}

pub struct SP {
    pub low: u8,
    pub high: u8,
}

impl SP {
    pub fn new() -> Self {
        SP { low: 0, high: 0 }
    }

    // pub fn from(val: u16) -> Self {
    //     let [high, low] = val.to_be_bytes();
    //     SP { low, high }
    // }

    pub fn increment(&mut self) {
        let (low, carry) = self.low.overflowing_add(1);

        self.low = low;

        if carry {
            self.high = self.high.wrapping_add(1);
        }
    }

    pub fn decrement(&mut self) {
        let (low, borrow) = self.low.overflowing_sub(1);

        self.low = low;

        if borrow {
            self.high = self.high.wrapping_sub(1);
        }
    }
}

impl Segmented16Bits for SP {
    fn read_high(&self) -> u8 {
        self.high
    }

    fn read_low(&self) -> u8 {
        self.low
    }

    fn write_to_low(&mut self, val: u8) {
        self.low = val;
    }

    fn write_to_high(&mut self, val: u8) {
        self.high = val;
    }
}

pub struct TR {
    pub low: u8,
    pub high: u8,
}

impl TR {
    pub fn new() -> Self {
        TR { low: 0, high: 0 }
    }
}

impl Segmented16Bits for TR {
    fn read_high(&self) -> u8 {
        self.high
    }

    fn read_low(&self) -> u8 {
        self.low
    }

    fn write_to_low(&mut self, val: u8) {
        self.low = val;
    }

    fn write_to_high(&mut self, val: u8) {
        self.high = val;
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
    pub fn new() -> Self {
        OneBitRegister { memory: false }
    }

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
    pub tr: TR,
    pub mdr: EightBitRegister,
    pub ir: EightBitRegister,

    //General purpose registers
    pub a: EightBitRegister,
    pub b: EightBitRegister,
    pub c: EightBitRegister,
    pub tmp: EightBitRegister,

    //Flags
    pub carry: OneBitRegister,
    pub zero: OneBitRegister,
    pub sign: OneBitRegister,
    pub overflow: OneBitRegister,
}

impl Registers {
    pub fn new() -> Self {
        let eight_bit_register = EightBitRegister { memory: 0 };

        Registers {
            pc: PC::new(),
            mar: MAR::new(),
            sp: SP::new(),
            mdr: eight_bit_register.clone(),
            tr: TR::new(),

            ir: eight_bit_register.clone(),
            a: eight_bit_register.clone(),
            b: eight_bit_register.clone(),
            c: eight_bit_register.clone(),
            tmp: eight_bit_register.clone(),

            carry: OneBitRegister::new(),
            zero: OneBitRegister::new(),
            sign: OneBitRegister::new(),
            overflow: OneBitRegister::new(),
        }
    }
}
