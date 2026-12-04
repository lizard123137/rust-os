#![no_std]
#![no_main]
#![feature(custom_test_frameworks)]
#![test_runner(os::testing::runner)]
#![reexport_test_harness_main = "test_main"]

use core::panic::PanicInfo;

#[unsafe(no_mangle)] // don't mangle the name of this function
pub extern "C" fn _start() -> ! {
    test_main();

    loop {}
}

fn test_runner(tests: &[&dyn Fn()]) {
    unimplemented!();
}

#[panic_handler]
fn panic(info: &PanicInfo) -> ! {
    os::testing::panic_handler(info)
}

#[test_case]
fn test_println() {
    os::println!("test_println output");
}