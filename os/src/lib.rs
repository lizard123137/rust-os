#![no_std]
#![feature(abi_x86_interrupt)]
#![cfg_attr(test, no_main)]
#![feature(custom_test_frameworks)]
#![test_runner(crate::testing::runner)]
#![reexport_test_harness_main = "test_main"]

use crate::memory::{allocator, BootInfoFrameAllocator};

use bootloader_api::BootInfo;
use x86_64::VirtAddr;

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
    arch::init();
    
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

    // TODO refactor this out once done with framebuffer writer development
    if let Some(framebuffer) = boot_info.framebuffer.as_mut() {
        drivers::framebuffers::init(framebuffer);
    }

    drivers::init();
    fs::init();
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


