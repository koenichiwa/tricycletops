# Firmware Instructions (`tricycletops-fw`)

Bare-metal (`no_std`) Rust firmware on RP2040 (Raspberry Pi Pico W) using Embassy and `trouble-host`.

## Architecture & Constraints

- **Embedded Constraints (`no_std`)**: Strictly `#![no_std]` and `#![no_main]`. Dynamic memory allocation (`alloc`) is disabled; allocate statically (e.g. `StaticCell`).
- **Dual Lib/Binary & Host Tests**: `src/lib.rs` exports decoupled modules (`protocol`, `car_control`, `motor_control`, `indicator`) target-gated for Cortex-M, enabling fast host unit tests:
  ```bash
  mise run test-host # or mise run //tricycletops-fw:test-host
  ```
- **Board Support Package (BSP)**: `src/board.rs` encapsulates RP2040 GPIO pins, PWM slices, DMA channels, and CYW43 wireless initialization.
- **Asynchronous Execution (Embassy)**: Prefer async timers (`embassy_time::Timer`) over busy-waiting loops.
- **Fail-Safe & Watchdogs**: Autonomous 500ms watchdog (`embassy_time::with_timeout`) halts motors on lost drive commands or GATT disconnection. Catch actuator driver errors in `CarControl::run` without terminating the task.
- **Diagnostic Logging**: Use `defmt::{info,debug,warn,error}!`. Wrap non-`Format` types with `defmt::Debug2Format(&val)`. Logs are streamed via USB CDC-ACM and decoded using:
  ```bash
  defmt-print -e target/thumbv6m-none-eabi/release/tricycletops-fw serial --path /dev/ttyACM0 --dtr
  ```

## Common Commands

- **Check & Build**: `mise run check` / `mise run build`
- **Clippy & Format**: `mise run clippy` / `mise run fmt` / `mise run fmt-check`
- **Host Unit Tests**: `mise run test-host`
- **Flash via USB**: `mise run flash` (or root `mise run fw-flash`)
