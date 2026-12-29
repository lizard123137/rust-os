#![no_std]
#![feature(abi_x86_interrupt)]
#![cfg_attr(test, no_main)]
#![feature(custom_test_frameworks)]
#![test_runner(crate::testing::runner)]
#![reexport_test_harness_main = "test_main"]

use crate::{
    arch::interrupts::apic::lapic,
    memory::{
        allocator,
        BootInfoFrameAllocator, //
    },
};

use bootloader_api::BootInfo;
use x86_64::{
    PhysAddr,
    structures::paging::{
        Mapper,
        Page,
        PageTableFlags,
        PhysFrame,
        Size4KiB, //
    },
    VirtAddr, //
};

extern crate alloc;

pub mod arch;
pub mod drivers;
pub mod fs;
// pub mod hal;
pub mod memory;
pub mod testing;
// pub mod tools;
pub mod proc;

pub use arch::hlt_loop;

#[cfg(test)]
use bootloader::{BootInfo, entry_point};

pub fn init(boot_info: &'static mut BootInfo) {
    arch::init_early();
    
    let phys_mem_offset = VirtAddr::new(
        boot_info
            .physical_memory_offset
            .into_option()
            .expect("physical memory not mapped"),
    );
    let mut mapper = unsafe { memory::init(phys_mem_offset) };
    let mut frame_allocator = unsafe {
        BootInfoFrameAllocator::init(&boot_info.memory_regions)
    };
    allocator::init_heap(&mut mapper, &mut frame_allocator)
        .expect("heap initialization failed");

    // Map memory page for APIC
    // TODO maybe extract this logic to the APIC module
    let lapic_base = unsafe { lapic::lapic_get_base() as u64 };
    let apic_frame = PhysFrame::<Size4KiB>::containing_address(
        PhysAddr::new(lapic_base)
    );

    let apic_page = Page::containing_address(
        VirtAddr::new(lapic::LAPIC_VIRT_ADDR)
    );

    let apic_flags = PageTableFlags::PRESENT |
                     PageTableFlags::WRITABLE |
                     PageTableFlags::NO_CACHE |
                     PageTableFlags::WRITE_THROUGH;

    unsafe {
        mapper.map_to(
            apic_page,
            apic_frame,
            apic_flags,
            &mut frame_allocator,
        )
        .expect("Failed to map APIC page")
        .flush();
    }
    
    let rsdp_addr = boot_info.rsdp_addr
        .into_option()
        .expect("Bootloader was not able to locate RSDP");

    // TODO refactor this out once done with framebuffer writer development
    if let Some(framebuffer) = boot_info.framebuffer.as_mut() {
        drivers::framebuffers::init(framebuffer);
    }
    
    arch::init_late(phys_mem_offset, rsdp_addr);

    drivers::init();
    fs::init();

    // Interrupts stay disabled until APIC is enabled
    x86_64::instructions::interrupts::enable();
}

#[cfg(test)]
fn test_kernel_main(_boot_info: &'static BootInfo) -> ! {
    init();
    test_main();
    hlt_loop();
}

#[cfg(test)]
#[panic_handler]
fn panic(info: &core::panic::PanicInfo) -> ! {
    testing::panic_handler(info);
}