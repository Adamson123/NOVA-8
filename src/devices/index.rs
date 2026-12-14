use crate::devices::timer::Timer;

pub struct Devices {
    pub timer: Timer,
}

impl Devices {
    pub fn new() -> Self {
        Devices {
            timer: Timer::new(),
        }
    }

    pub fn start(&mut self) {
        self.timer.start();
    }

    pub fn stop(&mut self) {
        self.timer.device.stop();
    }
}
