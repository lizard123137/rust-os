pub mod acpi;
pub mod apic;
mod exceptions;

use crate::arch::gdt;
use lazy_static::lazy_static;
use spin;
use x86_64::{
    structures::idt::{InterruptDescriptorTable, InterruptStackFrame},
    VirtAddr, //
};

pub type InterruptHandler = fn();

static INTERRUPT_HANDLERS: spin::Mutex<[Option<InterruptHandler>; 256]> = spin::Mutex::new([None; 256]);

pub fn register_interrupt(vector: u8, handler: InterruptHandler) {
    INTERRUPT_HANDLERS.lock()[vector as usize] = Some(handler);
}

fn dispatch_interrupt(vector: u8) {
    let handler = INTERRUPT_HANDLERS.lock()[vector as usize];
    if let Some(func) = handler {
        func();
    }
    apic::end_of_interrupt();
}

macro_rules! apic_handler {
    ($name:ident, $irq:expr) => {
        extern "x86-interrupt" fn $name(
            _stack_frame: InterruptStackFrame
        ) {
            dispatch_interrupt($irq);
        }
    }
}

apic_handler!(vector32, 32);
apic_handler!(vector33, 33);
apic_handler!(vector34, 34);
// ...
apic_handler!(vector46, 46);
apic_handler!(vector47, 47);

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

        idt[32].set_handler_fn(vector32);
        idt[33].set_handler_fn(vector33);
        idt[34].set_handler_fn(vector34);
        // ...
        idt[46].set_handler_fn(vector46);
        idt[47].set_handler_fn(vector47);

        idt
    };
}

pub fn init_early() {
    IDT.load();
}

pub fn init_late(phys_mem_offset: VirtAddr, rsdp_addr: u64) {
    acpi::init(phys_mem_offset, rsdp_addr);
    apic::init();
}