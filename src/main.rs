#![no_std]
#![no_main]

#![feature(custom_test_frameworks)]
#![test_runner(os::testing::runner)]
#![reexport_test_harness_main = "test_main"]

use core::panic::PanicInfo;
use os::println;

#[unsafe(no_mangle)]
pub extern "C" fn _start() -> ! {
    os::init();
    
    println!("Hello World{}", "!");
    
    #[cfg(test)]
    test_main();

    os::hlt_loop();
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
