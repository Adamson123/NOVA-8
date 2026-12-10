use crate::computer::Computer;

impl Computer {
    pub fn alu_add(&mut self) {
        let (res, carry) = self
            .cpu
            .registers
            .a
            .read()
            .overflowing_add(self.cpu.registers.b.read());

        self.cpu.wbus.write_u8(res);
        self.cpu.registers.carry.write(carry);
    }

    pub fn alu_sub(&mut self) {
        let (res, carry) = self
            .cpu
            .registers
            .a
            .read()
            .overflowing_sub(self.cpu.registers.b.read());

        self.cpu.wbus.write_u8(res);
        self.cpu.registers.carry.write(carry);
    }

    pub fn alu_mul(&mut self) {
        let (res, carry) = self
            .cpu
            .registers
            .a
            .read()
            .overflowing_mul(self.cpu.registers.b.read());

        self.cpu.wbus.write_u8(res);
        self.cpu.registers.carry.write(carry);
    }

    pub fn alu_div(&mut self) {
        let a = self.cpu.registers.a.read();
        let b = self.cpu.registers.b.read();

        if b == 0 {
            // Handle division by zero
            self.cpu.registers.carry.write(true); // Set carry flag to indicate error
            self.cpu.wbus.write_u8(0); // Write 0 to the bus as a placeholder
        } else {
            let res = a / b;
            self.cpu.wbus.write_u8(res);
            self.cpu.registers.carry.write(false); // Clear carry flag
        }
    }

    pub fn alu_inc(&mut self) {
        let (res, carry) = self.cpu.registers.a.read().overflowing_add(1);
        self.cpu.wbus.write_u8(res);
        self.cpu.registers.carry.write(carry);
    }

    pub fn alu_dec(&mut self) {
        let (res, carry) = self.cpu.registers.a.read().overflowing_sub(1);
        self.cpu.wbus.write_u8(res);
        self.cpu.registers.carry.write(carry);
    }

    pub fn alu_and(&mut self) {
        let res = self.cpu.registers.a.read() & self.cpu.registers.b.read();
        self.cpu.wbus.write_u8(res);
        self.cpu.registers.carry.write(false); // Clear carry flag
    }

    pub fn alu_or(&mut self) {
        let res = self.cpu.registers.a.read() | self.cpu.registers.b.read();
        self.cpu.wbus.write_u8(res);
        self.cpu.registers.carry.write(false); // Clear carry flag
    }

    pub fn alu_xor(&mut self) {
        let res = self.cpu.registers.a.read() ^ self.cpu.registers.b.read();
        self.cpu.wbus.write_u8(res);
        self.cpu.registers.carry.write(false); // Clear carry flag
    }

    pub fn alu_not(&mut self) {
        let res = !self.cpu.registers.a.read();
        self.cpu.wbus.write_u8(res);
        self.cpu.registers.carry.write(false); // Clear carry flag
    }

    pub fn alu_cmp(&mut self) {
        let a = self.cpu.registers.a.read();
        let b = self.cpu.registers.b.read();

        if a == b {
            self.cpu.registers.zero.write(true); // Set carry flag to indicate equality
        } else {
            self.cpu.registers.zero.write(false); // Clear carry flag
        }
    }
}
