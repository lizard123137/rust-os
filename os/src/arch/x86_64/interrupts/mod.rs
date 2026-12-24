pub mod acpi;
pub mod apic;
mod exceptions;
pub mod pic;

use crate::arch::gdt;
use lazy_static::lazy_static;
use spin;
use x86_64::{
    structures::idt::{InterruptDescriptorTable, InterruptStackFrame},
    VirtAddr, //
};

pub type IrqHandler = fn();

static IRQ_HANDLERS: spin::Mutex<[Option<IrqHandler>; 16]> = spin::Mutex::new([None; 16]);

pub fn register_irq(irq: u8, handler: IrqHandler) {
    assert!(irq < 16, "IRQ index out of bounds");
    IRQ_HANDLERS.lock()[irq as usize] = Some(handler);
}

fn dispatch_irq(irq: u8) {
    let handler = IRQ_HANDLERS.lock()[irq as usize];
    if let Some(func) = handler {
        func();
    }
    pic::end_of_interrupt(irq);
}

macro_rules! irq_handler {
    ($name:ident, $irq:expr) => {
        extern "x86-interrupt" fn $name(_stack_frame: InterruptStackFrame) {
            dispatch_irq($irq);
        }
    }
}

irq_handler!(irq0, 0);
irq_handler!(irq1, 1);
// ...
irq_handler!(irq14, 14);
irq_handler!(irq15, 15);

lazy_static! {
    static ref IDT: InterruptDescriptorTable = {
        let mut idt = InterruptDescriptorTable::new();
        idt.breakpoint.set_handler_fn(exceptions::breakpoint);
        idt.page_fault.set_handler_fn(exceptions::page_fault);
        unsafe {
            idt.double_fault
                .set_handler_fn(exceptions::double_fault)
                .set_stack_index(gdt::DOUBLE_FAULT_IST_INDEX);
        }
        idt[pic::PIC_1_OFFSET + 0].set_handler_fn(irq0);
        idt[pic::PIC_1_OFFSET + 1].set_handler_fn(irq1);
        // ...
        idt[pic::PIC_1_OFFSET + 14].set_handler_fn(irq14);
        idt[pic::PIC_1_OFFSET + 15].set_handler_fn(irq15);
        idt
    };
}

pub fn init_early() {
    IDT.load();

    // TODO remove once APIC is implemented
    pic::init();
}

pub fn init_late(phys_mem_offset: VirtAddr, rsdp_addr: u64) {
    apic::init(phys_mem_offset, rsdp_addr);
}