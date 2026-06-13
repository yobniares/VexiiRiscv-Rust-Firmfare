// src/main.rs
#![no_main]
#![no_std]

mod config {
    include!("soc.rs");
}

use config::*;
use riscv::asm::delay;
use rust_firmware::Peripherals;

// make sure the panic handler is linked in
extern crate panic_halt;

pub fn sleep_ms(ms: u32) {
    delay(SYSTEM_FREQUENCY_HZ / 1000 * ms);
}

// Blinky
#[riscv_rt::entry]
fn main() -> ! {
    let peripherals: Peripherals = Peripherals::take().unwrap();

    loop {
        peripherals
            .demo_peripheral
            .led()
            .write(|w| unsafe { w.ledbits().bits(1) });

        sleep_ms(100);

        peripherals
            .demo_peripheral
            .led()
            .write(|w| unsafe { w.ledbits().bits(0) });

        sleep_ms(100);
    }
}
