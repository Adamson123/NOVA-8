pub struct InterruptController {
    pub irr: u8,
    pub imr: u8,
    pub isr: Option<u8>,
}

impl InterruptController {
    pub fn new() -> Self {
        InterruptController {
            irr: 0,
            imr: 0,
            isr: None,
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

    pub fn select_next_irq(&mut self) {
        let irq = self.irr & !self.imr;

        if self.isr.is_some() {
            return;
        }

        for i in 0..8 {
            let ir = (irq >> i) & 1;
            if ir == 1 {
                self.isr = Some(i);
                self.irr &= !(1 << i);
                break;
            }
        }
    }

    pub fn clear_isr(&mut self) {
        self.isr = None;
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
    assert_eq!(ic.isr, Some(3));

    ic.clear_isr();
    ic.select_next_irq();
    assert_eq!(ic.isr, Some(4));

    assert_eq!(ic.irr, 0);
}
