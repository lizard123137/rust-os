use crate::arch::interrupts;

const IRQ_ATA_PRIMARY: u8 = 14;
const IRQ_ATA_SECONDARY: u8 = 15;

pub fn init() {
    interrupts::register_irq(IRQ_ATA_PRIMARY, on_primary_interrupt);
    interrupts::register_irq(IRQ_ATA_SECONDARY, on_secondary_interrupt);
}

fn on_primary_interrupt() {
    // TODO switch to handling status through interrupts
}
fn on_secondary_interrupt() { }