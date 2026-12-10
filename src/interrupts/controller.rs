pub struct InterruptController {
    irr: u8,
    imr: u8,
    isr: u8,
}

impl InterruptController {
    pub fn new() -> Self {
        InterruptController {
            irr: 0,
            imr: 0,
            isr: 0,
        }
    }

    pub fn request_irq(&mut self, i: u8) {
        self.irr |= 1 << i;
    }

    pub fn mask_irq(&mut self, i: u8) {
        self.imr |= 1 << i;
    }

    pub fn unmask_irq(&mut self, i: u8) {
        self.imr &= !(1 << i);
    }

    pub fn select_next_irq(&mut self) -> u8 {
        let irq = self.irr & !self.imr;

        for i in 0..8 {
            let ir = (irq >> i) & 1;
            if ir == 1 {
                self.isr = i;
                self.irr &= !(1 << i);
                break;
            }
        }

        self.isr
    }
}

#[test]
fn pending_test() {
    let mut ic = InterruptController::new();

    ic.request_irq(1);

    assert_eq!(ic.irr, 2)
}

#[test]
fn masking_test() {
    let mut ic = InterruptController::new();

    ic.request_irq(1);
    ic.mask_irq(1);
    let irq = ic.irr & !ic.imr;

    assert_eq!(irq, 0)
}

#[test]
fn unmasking_test() {
    let mut ic = InterruptController::new();
    ic.request_irq(1);
    ic.mask_irq(1);
    ic.unmask_irq(1);
    let irq = ic.irr & !ic.imr;

    assert_eq!(irq, 2)
}

#[test]
fn select_next_irq_test() {
    let mut ic = InterruptController::new();

    ic.request_irq(3);
    ic.request_irq(4);

    ic.select_next_irq();
    assert_eq!(ic.isr, 3);

    ic.select_next_irq();
    assert_eq!(ic.isr, 4);

    assert_eq!(ic.irr, 0);
}
