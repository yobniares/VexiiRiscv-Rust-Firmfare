// src/main.rs
#![no_main]
#![no_std]

mod config {
    include!("soc.rs");
}

use config::*;
use riscv::asm::delay;
// make sure the panic handler is linked in
extern crate panic_halt;

const GPIO_OUT: *mut u32 =
    SYSTEM_PERIPHERAL_DEMO_NODE_ADDR as *mut u32;

pub fn sleep_ms(ms: u32) {
    delay(SYSTEM_FREQUENCY_HZ / 1000 * ms);
}

// Use `main` as the entry point of this application, which may not return.
#[riscv_rt::entry]
fn main() -> ! {
    // initialization
    unsafe {
        loop {
            GPIO_OUT.write_volatile(1);

            sleep_ms(100);

            GPIO_OUT.write_volatile(0);

            sleep_ms(100);
        }
    }
}