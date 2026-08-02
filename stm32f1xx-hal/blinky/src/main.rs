#![deny(unsafe_code)]
#![no_main]
#![no_std]

// Print panic message to probe console
use defmt_rtt as _;
use panic_probe as _;

use defmt::info;

use cortex_m_rt::entry;
use stm32f1xx_hal::{pac, prelude::*};

#[entry]
fn main() -> ! {
    let p = pac::Peripherals::take().unwrap();

    let mut rcc = p.RCC.constrain();

    let mut gpioc = p.GPIOC.split(&mut rcc);
    let mut led = gpioc.pc13.into_push_pull_output(&mut gpioc.crh);

    info!("Hello, Blinky!");
    loop {
        led.set_low();

        cortex_m::asm::delay(8_000_000);

        led.set_high();
        cortex_m::asm::delay(8_000_000);
    }
}
