# Proposal

## Why

Currently, the `tricycletops-fw` crate organizes all source files in a flat `src/` directory. Hardware drivers, Embassy asynchronous tasks, core business domain logic (kinematics and state machines), and USB logging internals are co-located in the same files. Furthermore:
- Target-conditional compilation flags (`#[cfg(all(target_arch = "arm", target_os = "none"))]`) are scattered across individual functions, structs, and imports in almost every file to support host unit testing.
- A circular conceptual dependency exists between `car_control` and `protocol` (`car_control` uses `protocol::DutyLimits`, while `protocol` re-exports `car_control::DriveCommand`).
- Hardcoded GPIO pin literals are scattered throughout `board.rs` without a central documented mapping.
- The 615-line `usb_logger.rs` conflates pure memory buffer structures with unsafe `critical-section` global logger hooks and Embassy CDC-ACM endpoint tasks.

Restructuring the firmware into a clean, three-tier modular architecture (`domain`, `bsp`, and `services`) establishes clear boundaries, isolates pure host-testable domain code from hardware-specific code, eliminates `#cfg` clutter, and provides an intuitive, maintainable codebase for developers.

## What Changes

- **Three-Tier Architecture**:
  - **`domain/`**: Pure, platform-agnostic Rust containing core business logic with zero embedded or Embassy runtime dependencies. Runs cleanly on Cortex-M targets and host unit tests without `#[cfg]` noise.
    - `car`: Pure synchronous `CarControl` domain logic, `CarState`, `CarCommand`, and `split_speed` differential drive kinematics.
    - `motor`: `Motor` trait, `Direction` enum, and canonical `MockMotor` test fixture.
    - `protocol`: `DriveCommand`, `DutyLimits`, and packet byte serialization/deserialization.
  - **`bsp/` (Board Support Package)**: Concrete RP2040 hardware abstraction.
    - `board`: RP2040 initialization, peripheral management, and `Board` struct.
    - `pins`: Centralized, semantic pinout mapping organized into logical modules (`motor`, `status`, `wireless`), providing authoritative named constants for all hardware GPIOs (e.g. PWM slices, direction pins, status LED, and CYW43 control lines).
    - `motor_driver`: Hardware implementation of `Motor` using RP2040 PWM and GPIO.
  - **`services/`**: Embassy async execution tasks.
    - `car`: Asynchronous `car_control_task`, managing the 500ms watchdog with `embassy_time::with_timeout`, signal reception, logging, and actuator error recovery.
    - `ble`: Trouble GATT server, advertising, and connection event loop.
    - `indicator`: Status LED blink patterns and Embassy timer task.
    - `usb_logger/`: Modularized defmt USB transport decomposed into three focused submodules:
      - `buffer.rs`: Pure, platform-agnostic double buffering (`LogBuffer`, `Controller`, `Chunk`) with zero embedded dependencies and 100% host unit test coverage.
      - `defmt_sink.rs`: `#[defmt::global_logger]` implementation, critical section synchronization (`critical_section::acquire/release`), reentrancy protection, and `AtomicWaker` signaling.
      - `mod.rs`: Embassy CDC-ACM endpoint initialization (`init_usb`), drain worker (`cdc_task`), and the async task runner (`logger_task`).
- **Break Circular Dependency**: Move `DriveCommand` and `DutyLimits` to `domain::protocol`. `domain::car` imports `DriveCommand` from `protocol`, establishing a clean unidirectional dependency.
- **Canonical Mock Fixture**: Expose `MockMotor` in `domain::motor` under `#[cfg(any(test, feature = "mock"))]` so unit tests across domain modules share a single canonical mock rather than re-implementing local mocks.
- **Top-Level Target Gating**: Move target architecture gating (`#[cfg(all(target_arch = "arm", target_os = "none"))]`) to top-level module declarations in `lib.rs` for `bsp` and `services`. `domain` remains 100% pure Rust without per-function or per-struct `#[cfg]` tags.
- **Semantic Pinout Mapping**: Replace inline raw pin literals in `board.rs` with named constants in `bsp::pins`.

## Capabilities

### New Capabilities
*(None - pure structural refactor)*

### Modified Capabilities
*(None - behavior, wire protocols, and safety kinematics remain unchanged)*

## Impact

- `tricycletops-fw/src/lib.rs` and `tricycletops-fw/src/main.rs`: Top-level module declarations, exports, and imports updated to reference the new structure.
- `tricycletops-fw/src/`: Files relocated and decomposed:
  - `src/car_control.rs` -> `src/domain/car.rs` (pure kinematics & state machine) and `src/services/car.rs` (Embassy async watchdog task)
  - `src/motor_control.rs` -> `src/domain/motor.rs` (trait & mock) and `src/bsp/motor_driver.rs` (hardware driver)
  - `src/protocol.rs` -> `src/domain/protocol.rs`
  - `src/board.rs` -> `src/bsp/board.rs` and `src/bsp/pins.rs`
  - `src/ble_peripheral.rs` -> `src/services/ble.rs`
  - `src/indicator.rs` -> `src/services/indicator.rs`
  - `src/usb_logger.rs` -> `src/services/usb_logger/` (`mod.rs`, `buffer.rs`, `defmt_sink.rs`)
- Existing tests: All host unit tests (`mise run //tricycletops-fw:test-host`) and target compilation checks (`mise run //tricycletops-fw:check`) continue to pass without behavioral modification.
