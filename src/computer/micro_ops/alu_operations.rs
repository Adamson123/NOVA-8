use crate::computer::Computer;

impl Computer {
    pub fn alu_add(&mut self) {
        let a = self.cpu.registers.a.read();
        let b = self.cpu.registers.b.read();
        let (res, carry) = a.overflowing_add(b);

        let a_sign = a & 0x80 != 0;
        let b_sign = b & 0x80 != 0;
        let result_sign = res & 0x80 != 0;

        let overflow = a_sign == b_sign && result_sign != a_sign;

        self.cpu.wbus.write_u8(res);

        self.cpu.registers.zero.write(res == 0);
        self.cpu.registers.carry.write(carry);
        self.cpu.registers.sign.write((res & 0x80) != 0); // Set sign flag based on the result
        self.cpu.registers.overflow.write(overflow);
    }

    pub fn alu_sub(&mut self) {
        let a = self.cpu.registers.a.read();
        let b = self.cpu.registers.b.read();

        let (res, borrow) = a.overflowing_sub(b);

        let a_sign = a & 0x80 != 0;
        let b_sign = b & 0x80 != 0;
        let result_sign = res & 0x80 != 0;

        let overflow = a_sign != b_sign && result_sign != a_sign;

        self.cpu.wbus.write_u8(res);

        self.cpu.registers.carry.write(borrow);
        self.cpu.registers.sign.write((res & 0x80) != 0); // Set sign flag based on the result
        self.cpu.registers.zero.write(res == 0);
        self.cpu.registers.overflow.write(overflow);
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

        let (res, borrow) = a.overflowing_sub(b);

        let a_sign = a & 0x80 != 0;
        let b_sign = b & 0x80 != 0;
        let result_sign = res & 0x80 != 0;

        let overflow = a_sign != b_sign && result_sign != a_sign;

        self.cpu.registers.zero.write(res == 0);
        self.cpu.registers.carry.write(borrow);
        self.cpu.registers.sign.write((res & 0x80) != 0); // Set sign flag based on the result
        self.cpu.registers.overflow.write(overflow);
    }
}
