use enigo::{Enigo, Keyboard, Settings};
use rand::prelude::*;
use std::thread;
use std::time::Duration;

const PASTE_STRING: &str = "The Value of Curiosity in a Changing World

Curiosity is often described as the spark that ignites discovery, but in today’s rapidly changing world, it is more than just a pleasant trait—it is a necessity. In an age defined by technological leaps, global challenges, and shifting social dynamics, the ability to ask “why?” and “what if?” can mean the difference between adapting and falling behind.";

const KEYSTROKES_PER_SECOND: u64 = 6;

const KEYSTROKE_MILLIS_DELAY: u64 = 1000 / KEYSTROKES_PER_SECOND;

fn main() {
    let mut enigo = Enigo::new(&Settings::default()).unwrap();
    let mut rnd = rand::rng();

    println!("Printing in 5 seconds...");

    thread::sleep(Duration::from_secs(5));

    for c in PASTE_STRING.chars() {
        enigo.text(&c.to_string()).unwrap();

        let delay: u64 = (KEYSTROKE_MILLIS_DELAY as i32 + rnd.random_range(-50..50)) as u64;

        thread::sleep(Duration::from_millis(delay)); // Adjust the speed of typing
    }
}
