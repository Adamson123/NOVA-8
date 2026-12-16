use std::{sync::mpsc, thread::JoinHandle, time::Duration};

pub struct ComputerComms {
    pub irq_recv: mpsc::Receiver<()>,
    pub output_port_send: mpsc::Sender<u8>,
    pub data_recv: mpsc::Receiver<u8>,
    pub input_port_send: mpsc::Sender<u8>,
    pub data_send: mpsc::Sender<u8>,
    pub acknowledge_recv: mpsc::Receiver<()>,
    pub stop_device_send: mpsc::Sender<()>,
}

pub struct DeviceComms {
    pub irq_send: mpsc::Sender<()>,
    pub output_port_recv: mpsc::Receiver<u8>,
    pub data_send: mpsc::Sender<u8>,
    pub input_port_recv: mpsc::Receiver<u8>,
    pub data_recv: mpsc::Receiver<u8>,
    pub acknowledge_send: mpsc::Sender<()>,
    pub stop_device_recv: mpsc::Receiver<()>,
}

impl DeviceComms {
    pub fn acknowledge(&self) {
        let _ = self.acknowledge_send.send(());
    }
}

pub struct Device<T: Send + 'static> {
    pub computer_comms: ComputerComms,
    state: Option<T>,
    device_comms: Option<DeviceComms>,
    started: bool,
    duration_ms: u64,
    thread: Option<JoinHandle<T>>,
}
impl<T: Send + 'static> Device<T> {
    pub fn new(state: T, duration_ms: u64) -> Self {
        let (irq_send, irq_recv) = mpsc::channel::<()>();
        let (stop_device_send, stop_device_recv) = mpsc::channel::<()>();
        let (output_port_send, output_port_recv) = mpsc::channel::<u8>();
        let (input_port_send, input_port_recv) = mpsc::channel::<u8>();
        let (data_send, data_recv) = mpsc::channel::<u8>();
        let (dev_data_send, com_data_recv) = mpsc::channel::<u8>();
        let (acknowledge_send, acknowledge_recv) = mpsc::channel::<()>();

        Device {
            state: Some(state),
            duration_ms,
            device_comms: Some(DeviceComms {
                irq_send,
                stop_device_recv,
                output_port_recv,
                input_port_recv,
                data_recv,
                data_send: dev_data_send,
                acknowledge_send,
            }),
            computer_comms: ComputerComms {
                irq_recv,
                stop_device_send,
                output_port_send,
                input_port_send,
                data_send,
                data_recv: com_data_recv,
                acknowledge_recv,
            },
            thread: None,
            started: false,
        }
    }

    pub fn start<F>(&mut self, callback: F)
    where
        F: Fn(&mut T, &DeviceComms) + Send + 'static,
    {
        if self.started {
            return;
        }

        if self.state.is_none() || self.device_comms.is_none() {
            panic!("Timer state or device communications not initialized");
        }

        let mut state = self.state.take().unwrap();
        let device_comms = self.device_comms.take().unwrap();

        let duration = Duration::from_millis(self.duration_ms);

        self.thread = Some(std::thread::spawn(move || {
            loop {
                match device_comms.stop_device_recv.recv_timeout(duration) {
                    Ok(()) | Err(mpsc::RecvTimeoutError::Disconnected) => break,
                    Err(mpsc::RecvTimeoutError::Timeout) => {}
                }
                callback(&mut state, &device_comms);
            }

            state
        }));

        self.started = true;
    }

    pub fn stop(&mut self) -> Option<T> {
        if self.thread.is_some() {
            let _ = self.computer_comms.stop_device_send.send(());
            return Some(self.thread.take().unwrap().join().unwrap());
        }
        None
    }

    pub fn input_data(&self, port: u8, data: u8) {
        let _ = self.computer_comms.input_port_send.send(port);
        let _ = self.computer_comms.data_send.send(data);
        let _ = self.computer_comms.acknowledge_recv.try_recv();
    }

    //Will block unless the device acknowledges the input
    pub fn input_data_blocking(&self, port: u8, data: u8) {
        let _ = self.computer_comms.input_port_send.send(port);
        let _ = self.computer_comms.data_send.send(data);
        let _ = self.computer_comms.acknowledge_recv.recv();
    }

    //Will block unless the device acknowledges the input or until the timeout is reached
    pub fn input_data_blocking_with_timeout(
        &self,
        port: u8,
        data: u8,
        timeout: Duration,
    ) -> Result<(), &'static str> {
        let _ = self.computer_comms.input_port_send.send(port);
        let _ = self.computer_comms.data_send.send(data);

        match self.computer_comms.acknowledge_recv.recv_timeout(timeout) {
            Ok(_) => Ok(()),
            Err(mpsc::RecvTimeoutError::Timeout) => {
                Err("Timeout waiting for device acknowledgment")
            }
            Err(mpsc::RecvTimeoutError::Disconnected) => Err("Device disconnected"),
        }
    }

    // pub fn call_port(&self, port: u8) {
    //     let _ = self.computer_comms.output_port_send.send(port);
    //     let _ = self.computer_comms.acknowledge_recv.try_recv();
    // }

    // pub fn call_port_blocking(&self, port: u8) {
    //     let _ = self.computer_comms.output_port_send.send(port);
    //     let _ = self.computer_comms.acknowledge_recv.recv();
    // }

    pub fn output_data(&self, port: u8) -> Option<u8> {
        let _ = self.computer_comms.output_port_send.send(port);
        let _ = self.computer_comms.acknowledge_recv.try_recv();

        self.computer_comms.data_recv.try_recv().ok()
    }

    pub fn output_data_blocking(&self, port: u8) -> Option<u8> {
        let _ = self.computer_comms.output_port_send.send(port);
        //Get the data from the device
        let _ = self.computer_comms.acknowledge_recv.recv();
        //Wait for the device to send the data back
        let data = self.computer_comms.data_recv.recv().ok();
        data
    }
}

impl<T: Send + 'static> Drop for Device<T> {
    fn drop(&mut self) {
        self.stop();
    }
}
