use crate::devices::{disk::Disk, keyboard::Keyboard, timer::Timer};

pub struct Devices {
    pub timer: Timer,
    pub disk: Disk,
    pub keyboard: Keyboard,
}

impl Devices {
    pub fn new() -> Self {
        Devices {
            timer: Timer::new(),
            disk: Disk::new(),
            keyboard: Keyboard::new(),
        }
    }

    pub fn start(&mut self) {
        self.timer.start();
        self.disk.start();
        self.keyboard.start();
    }

    pub fn stop(&mut self) {
        self.timer.device.stop();
        self.disk.device.stop();
        self.keyboard.device.stop();
    }
}
