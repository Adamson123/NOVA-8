pub struct WBus {
    pub data: u16,
}

impl WBus {
    pub fn write(&mut self, val: u16) {
        self.data = val;
    }

    pub fn read(&self) -> u16 {
        self.data
    }

    pub fn write_u8(&mut self, val: u8) {
        self.data = val as u16;
    }

    pub fn read_u8(&self) -> u8 {
        self.read() as u8
    }
}
