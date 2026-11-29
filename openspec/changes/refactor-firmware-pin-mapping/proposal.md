# Proposal

## Why

In `tricycletops-fw/src/bsp/pins.rs`, GPIO pin assignments are currently declared as disconnected `u8` integer constants (`pub const LEFT_SPEED_PWM_PIN: u8 = 0;`), while `src/bsp/board.rs` hardcodes Embassy peripheral singletons (`p.PIN_15`, `p.PIN_0`, etc.) and guards them with 8 brittle compile-time assertions (`const _: () = assert!(status::STATUS_LED_PIN == 15);`).

This pattern is fragile and disconnected:
- Modifying a constant in `pins.rs` does not reconfigure the board; it merely halts the build at compile-time assertions in `board.rs`.
- `board.rs` remains the de facto source of pin definitions rather than delegating to `pins.rs`.
- Hardware-specific coupling (e.g. `PWM_SLICE0` physically hardwired to GP0 and GP1) is decoupled across files instead of bound together in the pinout abstraction.

Refactoring `pins.rs` to expose a strongly typed `BoardPeripherals` mapping struct with categorized subsystem resources eliminates brittle assertions, centralizes physical hardware mappings, and leverages Embassy's compile-time peripheral type guarantees.

## What Changes

- **Typed Pin and Subsystem Mapping (`bsp/pins.rs`)**:
  - Replace raw `u8` constants with strongly typed peripheral wrappers (`Peri<'static, PIN_x>`, `Peri<'static, PWM_SLICE0>`, etc.).
  - Define semantic subsystem structs:
    - `MotorPins`: Encapsulates `pwm_slice: Peri<'static, PWM_SLICE0>`, `left_speed: Peri<'static, PIN_0>`, `right_speed: Peri<'static, PIN_1>`, `left_direction: Peri<'static, PIN_2>`, and `right_direction: Peri<'static, PIN_3>`.
    - `StatusPins`: Encapsulates `led: Peri<'static, PIN_15>`.
    - `WirelessPeripherals`: Encapsulates control GPIOs (`pwr`, `cs`, `data`, `clk`) alongside dedicated PIO and DMA blocks (`pio`, `dma_ch0`, `dma_ch1`).
  - Define root mapping struct `BoardPeripherals` providing a safe constructor `from_rp2040(p: embassy_rp::Peripherals) -> Self`.
- **Driver Initialization Clean-Up (`bsp/board.rs`)**:
  - Construct `BoardPeripherals` directly from `embassy_rp::init()`.
  - Wire drivers (`MotorControl`, `Output`, `PioSpi`, `UsbDriver`) using typed fields from `BoardPeripherals`.
  - Remove all 8 brittle `const _: () = assert!(...);` compile-time checks.
- **BSP Module Re-Exports (`bsp.rs`)**:
  - Re-export `BoardPeripherals` (and subsystem pin structs as appropriate) from `bsp`.
  - Update BSP module documentation to reflect the typed peripheral mapping architecture.

## Capabilities

### New Capabilities
*(None - pure internal BSP architecture refactoring)*

### Modified Capabilities
*(None - hardware pin assignments, protocol specifications, and observable device behaviors remain unchanged)*

## Impact

- `tricycletops-fw/src/bsp/pins.rs`: Replaced integer constants with strongly typed `BoardPeripherals`, `MotorPins`, `StatusPins`, and `WirelessPeripherals`.
- `tricycletops-fw/src/bsp/board.rs`: Updated `Board::init()` to consume `BoardPeripherals::from_rp2040(p)`; deleted all `assert!` statements.
- `tricycletops-fw/src/bsp.rs`: Updated public re-exports and module documentation.
- No impact on Android app, domain logic, protocol formats, or BLE characteristics.
