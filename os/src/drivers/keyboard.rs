use crate::arch::interrupts;
use x86_64::instructions::port::Port;

const IRQ_KEYBOARD: u8 = 1;
const PORT_PS2: u16 = 0x60;

pub fn init() {
    interrupts::register_irq(IRQ_KEYBOARD, on_interrupt);
}

fn on_interrupt() {
    let mut port = Port::new(PORT_PS2);
    let scancode: u8 = unsafe { port.read() };
    crate::proc::keyboard::add_scancode(scancode);
}