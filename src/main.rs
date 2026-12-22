#![no_std]
#![no_main]

use cortex_m_rt::{ExceptionFrame, exception};
use defmt::*;
use defmt_rtt as _;
use embassy_executor::Spawner;
use embassy_stm32::gpio::{Level, Output, Speed};
use embassy_stm32::rtc::{Rtc, RtcConfig};
use embassy_sync::blocking_mutex::raw::CriticalSectionRawMutex;
use embassy_sync::semaphore::{GreedySemaphore, Semaphore};
use embassy_time::Timer;
use jiff::civil::date;
use panic_probe as _;

static SEM: GreedySemaphore<CriticalSectionRawMutex> = GreedySemaphore::new(0);

#[exception]
unsafe fn HardFault(ef: &ExceptionFrame) -> ! {
    error!(
        "HardFault! pc={=u32:#010x} lr={=u32:#010x} xpsr={=u32:#010x} r0={=u32:#010x}",
        ef.pc(),
        ef.lr(),
        ef.xpsr(),
        ef.r0()
    );
    cortex_m::peripheral::SCB::sys_reset();
}

/// Task 1: does its "work" with PIN_A high, then gives the semaphore.
#[embassy_executor::task]
async fn producer(mut pin_a: Output<'static>) {
    let mut n: u32 = 0;
    loop {
        pin_a.set_high();
        Timer::after_millis(200).await; // the "work"
        pin_a.set_low();

        n += 1;
        info!("[producer] is #{} -> semaphore release", n);
        SEM.release(1);

        Timer::after_millis(800).await;
    }
}

/// Task 2: waits for task 1 on the semaphore, then pulses PIN_B and logs the RTC time.
#[embassy_executor::task]
async fn consumer(mut pin_b: Output<'static>, rtc: Rtc<'static>) {
    loop {
        // Sleeps here until `producer` calls `SEM.release(1)`.
        let permit = unwrap!(SEM.acquire(1).await);
        permit.disarm();

        let t = unwrap!(rtc.read());
        info!(
            "[consumer] semaphore, RTC = {}-{:02}-{:02} {:02}:{:02}:{:02}:{:04}",
            t.year(),
            t.month(),
            t.day(),
            t.hour(),
            t.minute(),
            t.second(),
            t.millisecond()
        );

        pin_b.set_high();
        Timer::after_millis(100).await;
        pin_b.set_low();
    }
}

#[embassy_executor::main]
async fn main(spawner: Spawner) {
    let mut config = embassy_stm32::Config::default();
    {
        use embassy_stm32::rcc::*;
        // SYSCLK: HSI16 * 7 / 2 = 56 MHz
        config.rcc.hsi=true;
        config.rcc.sys = Sysclk::Pll1R;
        config.rcc.pll = Some(Pll {
            source: PllSource::Hsi,
            prediv: PllPreDiv::Div1,
            mul: PllMul::Mul7,
            divp: None,
            divq: None,
            divr: Some(PllRDiv::Div2),
        });
        // LSE (32.768 kHz crystal on PC14/PC15) is turned on and clocks the RTC.
        config.rcc.ls = LsConfig::default_lse();
    }
    let p = embassy_stm32::init(config);

    let clocks = embassy_stm32::rcc::clocks(&p.RCC);
    info!("sys = {} Hz", clocks.sys.to_hertz().unwrap().0);
    info!("lse = {} Hz", clocks.lse.to_hertz().unwrap().0);
    info!("rtc = {} Hz", clocks.rtc.to_hertz().unwrap().0);

    let mut rtc = Rtc::new(p.RTC, RtcConfig::default());
    unwrap!(rtc.set(date(2026, 12, 21).at(12, 0, 0, 0)));

    // The two pins: PIN_A is driven by `producer`, PIN_B by `consumer`.
    let pin_a = Output::new(p.PA0, Level::Low, Speed::Low);
    let pin_b = Output::new(p.PA1, Level::Low, Speed::Low);

    spawner.spawn(unwrap!(producer(pin_a)));
    spawner.spawn(unwrap!(consumer(pin_b, rtc)));
}
