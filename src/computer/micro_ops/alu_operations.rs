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

        self.update_flags(res, carry, overflow);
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

        self.update_flags(res, borrow, overflow);
    }

    pub fn alu_mul(&mut self) {
        let a = self.cpu.registers.a.read() as u16;
        let b = self.cpu.registers.b.read() as u16;

        let res = a * b;

        let [high, low] = res.to_be_bytes();

        self.cpu.registers.a.write(low);
        self.cpu.registers.b.write(high);

        // Flags describe A (the low byte). C reports that the product
        // needed the high byte; unsigned MUL has no signed overflow.
        self.update_flags(low, high != 0, false);
    }

    pub fn alu_imul(&mut self) {
        let a = self.cpu.registers.a.read() as i8 as i16;
        let b = self.cpu.registers.b.read() as i8 as i16;

        let res = a * b;

        let [high, low] = res.to_be_bytes();

        self.cpu.registers.a.write(low);
        self.cpu.registers.b.write(high);

        // Signed overflow means the 16-bit product no longer fits in i8.
        let overflow = res < i8::MIN as i16 || res > i8::MAX as i16;

        // Z/S describe A; signed IMUL records overflow in V, not C.
        self.update_flags(low, false, overflow);
    }

    pub fn alu_div(&mut self) {
        let a = self.cpu.registers.a.read();
        let b = self.cpu.registers.b.read();

        if b == 0 {
            // Keep A/B unchanged, but make the error explicit in V.
            self.update_flags(self.cpu.registers.a.read(), false, true);
            return;
        }

        let quotient = a / b;
        let remainder = a % b;

        self.cpu.registers.a.write(quotient);
        self.cpu.registers.b.write(remainder);

        self.update_flags(quotient, false, false);
    }

    pub fn alu_idiv(&mut self) {
        let a = self.cpu.registers.a.read() as i8;
        let b = self.cpu.registers.b.read() as i8;

        if b == 0 {
            // Keep A/B unchanged, but make the error explicit in V.
            self.update_flags(self.cpu.registers.a.read(), false, true);
            return;
        }

        let (quotient, overflow) = a.overflowing_div(b);
        let (remainder, _) = a.overflowing_rem(b);
        let quotient = quotient as u8;

        self.cpu.registers.a.write(quotient);
        self.cpu.registers.b.write(remainder as u8);

        self.update_flags(quotient, false, overflow);
    }

    pub fn alu_inc(&mut self) {
        let a = self.cpu.registers.a.read();
        let (res, carry) = a.overflowing_add(1);
        self.cpu.wbus.write_u8(res);

        // Signed overflow is 01111111 -> 10000000, not an unsigned carry.
        let overflow = a == 0x7F;

        self.update_flags(res, carry, overflow);
    }

    pub fn alu_dec(&mut self) {
        let a = self.cpu.registers.a.read();
        let (res, borrow) = a.overflowing_sub(1);
        self.cpu.wbus.write_u8(res);

        // Signed overflow is 01000000 -> 00111111, not an unsigned borrow.
        let overflow = a == 0x80;

        self.update_flags(res, borrow, overflow);
    }

    pub fn alu_and(&mut self) {
        let res = self.cpu.registers.a.read() & self.cpu.registers.b.read();
        self.cpu.wbus.write_u8(res);

        self.update_flags(res, false, false);
    }

    pub fn alu_or(&mut self) {
        let res = self.cpu.registers.a.read() | self.cpu.registers.b.read();
        self.cpu.wbus.write_u8(res);

        self.update_flags(res, false, false);
    }

    pub fn alu_xor(&mut self) {
        let res = self.cpu.registers.a.read() ^ self.cpu.registers.b.read();
        self.cpu.wbus.write_u8(res);

        self.update_flags(res, false, false);
    }

    pub fn alu_not(&mut self) {
        let res = !self.cpu.registers.a.read();
        self.cpu.wbus.write_u8(res);

        self.update_flags(res, false, false);
    }

    pub fn alu_cmp(&mut self) {
        let a = self.cpu.registers.a.read();
        let b = self.cpu.registers.b.read();

        let (res, borrow) = a.overflowing_sub(b);

        let a_sign = a & 0x80 != 0;
        let b_sign = b & 0x80 != 0;
        let result_sign = res & 0x80 != 0;

        let overflow = a_sign != b_sign && result_sign != a_sign;

        self.update_flags(res, borrow, overflow);
    }

    /// Update all four flags from the canonical 8-bit ALU result.
    ///
    /// Z and S describe `result`. C/V are operation-specific and are always
    /// written so no instruction leaves a stale flag behind.
    ///
    /// The complete contract and edge cases are in `docs/alu-flags.md`.
    pub fn update_flags(&mut self, result: u8, carry: bool, overflow: bool) {
        self.cpu.registers.zero.write(result == 0);
        self.cpu.registers.sign.write((result & 0x80) != 0);
        self.cpu.registers.carry.write(carry);
        self.cpu.registers.overflow.write(overflow);
    }
}
