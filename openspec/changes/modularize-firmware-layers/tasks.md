# Tasks

## 1. Domain Layer Extraction

- [x] 1.1 Create `src/domain/protocol.rs` and `src/domain/mod.rs` with `DriveCommand`, `DutyLimits`, and byte serialization/deserialization; verify existing protocol host unit tests pass.
- [x] 1.2 Create `src/domain/motor.rs` with `Motor` trait, `Direction` enum, and the canonical `MockMotor` test fixture gated under `#[cfg(any(test, feature = "mock"))]`; verify test compilation.
- [x] 1.3 Create `src/domain/car.rs` containing pure synchronous `CarControl<L, R>`, `CarState`, `CarCommand`, `split_speed()` kinematics, and synchronous state handlers, importing `MockMotor` from `domain::motor`; verify with `mise run //tricycletops-fw:test-host`.

## 2. BSP Layer Extraction

- [x] 2.1 Create `src/bsp/pins.rs` declaring categorized pin mapping constants (`motor`, `status`, `wireless`).
- [x] 2.2 Create `src/bsp/motor_driver.rs` implementing `domain::motor::Motor` for RP2040 PWM and GPIO (`MotorControl`).
- [ ] 2.3 Create `src/bsp/board.rs` and `src/bsp/mod.rs` encapsulating RP2040 peripheral initialization (`Board`, IRQs, CYW43 SPI, and USB driver) wired with `bsp::pins` constants; verify compilation with `mise run //tricycletops-fw:check`.

## 3. Services Layer Extraction

- [ ] 3.1 Create `src/services/usb_logger/` decomposed into `buffer.rs` (pure double-buffering logic + 8 unit tests), `defmt_sink.rs` (unsafe defmt logger, critical sections, waker), and `mod.rs` (Embassy CDC-ACM tasks); verify buffer tests pass on host via `mise run //tricycletops-fw:test-host`.
- [ ] 3.2 Move status LED blink service from `src/indicator.rs` to `src/services/indicator.rs`.
- [ ] 3.3 Move BLE peripheral task from `src/ble_peripheral.rs` to `src/services/ble.rs`, updating imports to `domain::protocol`.
- [ ] 3.4 Create `src/services/car.rs` containing `car_control_task` with the 500ms `with_timeout` watchdog loop and defmt logging; create `src/services/mod.rs` re-exporting the services.

## 4. Root Wiring, Cleanup & Validation

- [ ] 4.1 Update `src/lib.rs` and `src/main.rs` to expose `domain`, `bsp`, and `services` with top-level target architecture gating, and remove obsolete root files (`src/car_control.rs`, `src/motor_control.rs`, `src/board.rs`, `src/protocol.rs`, `src/indicator.rs`, `src/ble_peripheral.rs`, `src/usb_logger.rs`).
- [ ] 4.2 Verify the full test and lint suite across host and target by running `mise run //tricycletops-fw:test-host`, `mise run //tricycletops-fw:check`, and `mise run //tricycletops-fw:clippy` with zero warnings and all tests passing.
