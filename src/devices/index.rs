use crate::devices::{disk::Disk, timer::Timer};

pub struct Devices {
    pub timer: Timer,
    pub disk: Disk,
}

impl Devices {
    pub fn new() -> Self {
        Devices {
            timer: Timer::new(),
            disk: Disk::new(),
        }
    }

    pub fn start(&mut self) {
        self.timer.start();
        self.disk.start();
    }

    pub fn stop(&mut self) {
        self.timer.device.stop();
        self.disk.device.stop();
    }
}
