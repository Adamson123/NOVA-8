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
            }

            if let Ok(out_port) = device_comms.output_port_recv.try_recv() {
                device_comms.acknowledge();
                //Read Key Code
                if out_port == KeyboardPorts::KeyCode as u8 {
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

#[cfg(test)]
mod tests {
    use super::{Keyboard, KeyboardPorts};

    #[test]
    fn key_code_port_returns_the_current_key_code() {
        let mut keyboard = Keyboard::new();
        keyboard.start();

        // Leave the keyboard disabled so this test does not depend on terminal input.
        // Reading the key-code port should return the initial key code.
        let key_code = keyboard
            .device
            .output_data_blocking(KeyboardPorts::KeyCode as u8);

        // Stop the worker and inspect its final state after the response arrives.
        let state = keyboard
            .device
            .stop()
            .expect("keyboard worker should return state");
        assert_eq!(key_code, Some(0));
        assert_eq!(state.key_code, 0);
    }
}
