use std::time::Duration;

use crossterm::event::{self, Event};

use crate::devices::Device;

pub struct KeyboardState {
    pub key_code: u8,
    pub enabled: bool,
}

pub enum KeyboardPorts {
    EnableDisable = 21,
    KeyCode = 22,
}

pub struct Keyboard {
    pub device: Device<KeyboardState>,
}

impl Keyboard {
    pub fn new() -> Self {
        Keyboard {
            device: Device::new(
                KeyboardState {
                    key_code: 0,
                    enabled: false,
                },
                100,
            ),
        }
    }

    pub fn start(&mut self) {
        let characters = "abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789";
        self.device.start(|state, device_comms| {
            if let Ok(in_port) = device_comms.input_port_recv.try_recv() {
                device_comms.acknowledge();
                //Enable/Disable Timer
                if in_port == KeyboardPorts::EnableDisable as u8 {
                    let data = device_comms.data_recv.recv().unwrap();
                    state.enabled = data > 0;
                    return;
                }

                //Read key code
                if in_port == KeyboardPorts::KeyCode as u8 {
                    device_comms.data_send.send(state.key_code).unwrap();
                    return;
                }
            }

            if !state.enabled {
                return;
            }

            if event::poll(Duration::from_millis(100)).unwrap() {
                if let Event::Key(key) = event::read().unwrap() {
                    if !state.enabled {
                        return;
                    };
                    //  println!("{} was pressed", key.code);
                    let index = characters.find(key.code.to_string().chars().next().unwrap());
                    if let Some(i) = index {
                        state.key_code = i as u8;
                        device_comms.irq_send.send(()).unwrap();
                    }
                }
            }
        });
    }
}
