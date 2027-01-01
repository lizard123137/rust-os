#![no_std]
#![no_main]

#![feature(custom_test_frameworks)]
#![test_runner(os::testing::runner)]
#![reexport_test_harness_main = "test_main"]

extern crate alloc;

use os::{
    println,
    proc //
};

use core::panic::PanicInfo;
use bootloader_api::{
    BootInfo,
    config::{
        BootloaderConfig,
        Mapping //
    },
    entry_point, //
};

pub static BOOTLOADER_CONFIG: BootloaderConfig = {
    let mut config = BootloaderConfig::new_default();
    config.mappings.physical_memory = Some(Mapping::Dynamic);
    config
};

entry_point!(kernel_main, config = &BOOTLOADER_CONFIG);

fn kernel_main(boot_info: &'static mut BootInfo) -> ! {
    os::init(boot_info);

    println!("Hello World{}", "!");
    
    #[cfg(test)]
    test_main();

    proc::init();
}

#[cfg(not(test))]
#[panic_handler]
fn panic(info: &PanicInfo) -> ! {
    println!("{}", info);
    os::hlt_loop();
}

#[cfg(test)]
#[panic_handler]
fn panic(info: &PanicInfo) -> ! {
    os::testing::panic_handler(info)
}
