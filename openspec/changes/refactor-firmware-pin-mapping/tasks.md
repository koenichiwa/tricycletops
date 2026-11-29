# Tasks

## 1. Typed Pin and Peripheral Mapping

- [x] 1.1 Refactor `src/bsp/pins.rs` to declare `MotorPins`, `StatusPins`, `WirelessPeripherals`, and `BoardPeripherals` structs wrapping Embassy `Peri<'static, ...>` types with constructor `BoardPeripherals::from_rp2040(p: embassy_rp::Peripherals) -> Self`.
- [x] 1.2 Update `src/bsp.rs` exports to re-export `BoardPeripherals` and update BSP module documentation to reflect the typed peripheral mapping architecture.

## 2. Board Driver Initialization & Assertion Removal

- [x] 2.1 Refactor `Board::init()` in `src/bsp/board.rs` to consume `BoardPeripherals::from_rp2040(p)` and wire drivers directly from typed `BoardPeripherals` fields.
- [ ] 2.2 Delete all 8 brittle `const _: () = assert!(...);` compile-time assertions in `src/bsp/board.rs`.

## 3. Verification

- [ ] 3.1 Verify target compilation with `cargo clippy --target thumbv6m-none-eabi` in `tricycletops-fw`.
- [ ] 3.2 Execute repository validation suite via `mise run check` to verify host tests, linters, and target builds.
