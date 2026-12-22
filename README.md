# u031_rs

A small test project for the STM32U031K8, written with [Embassy](https://github.com/embassy-rs/embassy).

## What it does

- Sets the system clock to 56 MHz using HSI16 + PLL.
- Turns on the LSE (32.768 kHz crystal on PC14/PC15) and clocks the RTC from it.
- Runs two tasks that communicate through a semaphore:
  - `producer`: holds PA0 high for 200 ms, then releases the semaphore. Repeats once a second.
  - `consumer`: waits for the semaphore, logs the RTC time and pulses PA1 for 100 ms.
- Has its own `HardFault` handler, which logs the fault and resets the chip.

## Requirements

- Rust (version pinned in `rust-toolchain.toml`) with the `thumbv6m-none-eabi` target
- [probe-rs](https://probe.rs)
- An STM32U031K8 board connected through an ST-Link
- The Embassy repository next to this folder, at `../embassy` (`Cargo.toml` points there)

## Running

```powershell
cargo run
```

This builds the project, flashes the board and streams the defmt logs to the terminal.
Press `Ctrl+C` to exit.

## Debugging

Open this folder in VS Code and press **F5**. The `probe-rs-debugger` extension is required;
the configuration is in `.vscode/launch.json`.

## Notes

- In the dev profile our own code is not optimized, so every line can take a breakpoint,
  while the dependencies are optimized for size. Built fully unoptimized, the program does
  not fit in the 64 KB flash.
- In a debug session probe-rs catches the HardFault. To try the project's own handler, add
  `"catchHardfault": false` to the `coreConfigs` entry in `launch.json`.
