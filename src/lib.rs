use horizon_mod_sdk::{
    Mod, Registration, chat,
    input::{self, Event},
};
use std::collections::VecDeque;

const MINE: &str = "mine";
const NEXT: &str = "next";

struct Keys {
    /// Commands waiting to go out: the game takes one chat line a tick.
    queue: VecDeque<&'static str>,
}

impl Keys {
    fn say(&mut self, command: &'static str) {
        // A key held down by accident must not build up a long queue.
        if self.queue.len() < 8 {
            self.queue.push_back(command);
        }
    }
}

impl Mod for Keys {
    fn init() -> Result<(Self, Registration), String> {
        input::register_key(MINE, "Hold to mine a shape", "key.keyboard.grave")?;
        input::register_key(NEXT, "Next mining shape", "key.keyboard.v")?;
        Ok((Keys { queue: VecDeque::new() }, Registration::new().on_tick()))
    }

    fn tick(&mut self, _tick: u64) {
        for event in input::poll() {
            match event {
                Event::KeyDown(k) if k == MINE => {
                    input::claim_wheel(true);
                    self.say("/shapeminer on");
                }
                Event::KeyUp(k) if k == MINE => {
                    input::claim_wheel(false);
                    self.say("/shapeminer off");
                }
                Event::KeyDown(k) if k == NEXT => self.say("/shapeminer next"),
                Event::Wheel(steps) if steps > 0.0 => self.say("/shapeminer next"),
                Event::Wheel(steps) if steps < 0.0 => self.say("/shapeminer prev"),
                _ => {}
            }
        }
        if let Some(command) = self.queue.pop_front() {
            chat::send(command);
        }
    }
}

horizon_mod_sdk::export_mod!(Keys);
