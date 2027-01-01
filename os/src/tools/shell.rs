use crate::{
    drivers::framebuffers,
    println, //
};

use x86_64::instructions::interrupts;

pub fn execute(command: &str) {
    // TODO implement passing arguments
    match command {
        "help" => {
            println!("Available commands:");
            println!("help - Shows this dialogue");
            println!("clear - Clears the screen");
        }
        "clear" => {
            interrupts::without_interrupts(|| {
                if let Some(writer) = framebuffers::WRITER.lock().as_mut() {
                    writer.clear();
                }
            })
        }
        _ => {
            println!("Unknown command '{}'", command);
        },
    };
}