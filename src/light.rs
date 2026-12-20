//! The satellite's body: what it does with the core's intents.
//!
//! This one is a status light, printed. Replace the prints with your hardware: an LED ring, a
//! screen, motors. Every method of `Body` is optional; see the others (`expression`, `beat`,
//! `heartbeat`) in the SDK.
//!
//! Calls come from the network task and must return at once: keep the state here and drive the
//! hardware from a task or thread of your own.

use std::collections::BTreeSet;

use nestor_satellite::{Behavior, Body, Use};

/// A status light.
pub struct Light;

impl Body for Light {
    fn behavior(&self, behavior: Behavior) {
        // TODO(hardware): show the assistant's attitude (idle, listening, thinking, speaking) until the next.
        println!("light: {behavior}");
    }

    fn identify(&self) {
        // TODO(hardware): blink for a few seconds, so a person tells this device apart from others.
        // It is called while the device waits to be paired, and on `intent.identify` once paired.
        println!("light: blink");
    }

    fn engaged(&self, uses: &BTreeSet<Use>) {
        // TODO(hardware): show what occupies the device: awake (`Use::Voice`, its microphone goes to
        // Nestor), a call, a person watching, a tool running. Empty: nothing.
        let uses: Vec<&str> = uses.iter().map(|u| u.as_str()).collect();
        println!("light: engaged [{}]", uses.join(", "));
    }

    fn acknowledge(&self) {
        // TODO(hardware): a quick action the person asked for succeeded: a short blink, nothing said.
        println!("light: done");
    }

    fn connected(&self, up: bool) {
        // TODO(hardware): a dim light when the link to the core is down, for instance.
        println!("light: {}", if up { "connected" } else { "disconnected" });
    }
}

/// The assistant's words, one message each (`last` on the last of a turn).
pub fn show(text: &str, _last: bool) {
    // TODO(hardware): show them on a screen.
    println!("nestor: {text}");
}
