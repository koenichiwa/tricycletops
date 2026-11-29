# Design

## Context

The `tricycletops-fw` crate runs on bare-metal ARM Cortex-M0+ (RP2040) with `#![no_std]` and `#![no_main]`. To support fast local developer workflows without hardware attached, the codebase employs a dual library/binary model: `src/lib.rs` exports modules that compile on the developer's host (`x86_64` / `aarch64`) for instant unit testing via `mise run test-host`, while `src/main.rs` builds the firmware binary for `thumbv6m-none-eabi`.

However, the flat `src/` directory mixes hardware drivers, Embassy async runtime tasks, and pure business domain logic, forcing frequent target gating (`#[cfg(all(target_arch = "arm", target_os = "none"))]`) inside individual modules and functions. For motivation, see `proposal.md` - Why.

## Goals / Non-Goals

**Goals:**
- Establish a strict three-tier module hierarchy: `domain/` (pure logic), `bsp/` (RP2040 hardware drivers and pin mappings), and `services/` (Embassy async tasks).
- Eliminate all target gating from `domain/`, allowing it to compile unconditionally on both host and ARM Cortex-M.
- Centralize all target architecture gates to top-level module declarations in `src/lib.rs` for `bsp` and `services`.
- Resolve circular conceptual coupling between protocol serialization and car control.
- Centralize hardware pin mappings into categorized constants in `bsp::pins`.
- Decompose `usb_logger.rs` into single-responsibility submodules with clear safety boundaries.
- Provide a single canonical `MockMotor` test fixture in `domain::motor`.
- Maintain 100% test coverage and ensure `mise run test-host`, `mise run check`, and `mise run clippy` pass without warnings.

**Non-Goals:**
- Modifying wire protocol formats, BLE UUIDs, or GATT characteristic behaviors.
- Altering differential drive kinematics equations or duty cycle clamping logic.
- Rewriting the Embassy async executor, CYW43 Wi-Fi/BLE driver setup, or defmt framing protocol.
- Introducing dynamic memory allocation (`alloc`).

## Decisions

### 1. Three-Tier Modular Hierarchy

**Decision:** Organize the codebase into three top-level modules under `src/`:
- `domain/`: Contains `car.rs`, `motor.rs`, and `protocol.rs`. Strictly pure Rust; depends only on `defmt` (optional or format-only) and core types.
- `bsp/`: Contains `board.rs`, `pins.rs`, `motor_driver.rs`, and `mod.rs`. Gated behind `#[cfg(all(target_arch = "arm", target_os = "none"))]`.
- `services/`: Contains `ble.rs`, `indicator.rs`, `car.rs`, and `usb_logger/`. Gated behind `#[cfg(all(target_arch = "arm", target_os = "none"))]`.

**Rationale:** This creates an intuitive architectural boundary where domain logic is strictly decoupled from physical peripherals and execution scheduling. Developers can reason about and test domain kinematics without understanding RP2040 PWM hardware or Embassy task executors.

**Alternatives Considered:**
- *Separate Cargo Workspace Crates (`tricycletops-domain`, `tricycletops-bsp`, `tricycletops-fw`)*: Rejected because it adds significant overhead to `Cargo.toml` management and complicates local build tasks without added benefit for a small embedded project.
- *Keeping flat files with conditional submodule compilation*: Rejected because it does not resolve the mixed concerns or improve navigation for developers.

### 2. Acyclic Dependency Flow via Protocol Relocation

**Decision:** Move `DriveCommand` and `DutyLimits` into `domain::protocol`. `domain::car` imports `DriveCommand` and `DutyLimits` from `domain::protocol`.

```
services::car ──> domain::car ──> domain::protocol
                      │
                      ▼
               domain::motor <── bsp::motor_driver
```

**Rationale:** Previously, `car_control.rs` owned `DriveCommand` while `protocol.rs` owned `DutyLimits`, and each referenced the other. Relocating `DriveCommand` alongside `DutyLimits` into `domain::protocol` makes protocol the foundation for all command and data-link definitions.

**Alternatives Considered:**
- *Defining DriveCommand in domain::car and DutyLimits in domain::car*: Rejected because `DutyLimits` is part of the BLE GATT discovery protocol schema, not motor actuation.
- *Introducing a separate domain::types module*: Rejected as unnecessary indirection; `protocol` is already the canonical byte and message representation layer.

### 3. Separation of Domain State Machine from Embassy Service

**Decision:** Split `car_control.rs` into:
1. `src/domain/car.rs`: Pure synchronous `CarControl<L, R>` struct, `CarState`, `CarCommand`, `split_speed()` kinematics, and synchronous state handlers (`handle_command`, `handle_watchdog_timeout`, `handle_disconnect`, `stop`).
2. `src/services/car.rs`: Embassy async `car_control_task` runner that holds the 500ms `with_timeout` loop, receives commands over `Signal<ThreadModeRawMutex, CarCommand>`, and handles defmt logging and actuator error handling.

**Rationale:** The 500ms watchdog logic is an asynchronous runtime concern, while actuator speed computation and state transitions are domain logic. Separating them allows the domain logic to be 100% tested synchronously on host without requiring an async executor or mock timers.

**Alternatives Considered:**
- *Keep the async task inside domain/car.rs gated with #[cfg]*: Rejected because it leaks Embassy runtime dependencies (`embassy-time`, `embassy-sync`) into the pure domain layer.

### 4. Decomposition of USB Logger

**Decision:** Decompose `src/usb_logger.rs` into `src/services/usb_logger/`:
- `buffer.rs`: Pure double-buffering logic (`LogBuffer`, `Controller`, `Chunk`). Tested on host with 8 unit tests.
- `defmt_sink.rs`: Unsafe `critical-section` handling, reentrancy guards, `AtomicWaker`, and `#[defmt::global_logger]` implementation.
- `mod.rs`: Embassy CDC-ACM endpoint configuration (`init_usb`), drain worker (`cdc_task`), and the top-level async runner (`logger_task`).

**Rationale:** The unsafe `defmt` sink and the async USB driver are embedded-specific, while the double-buffering algorithm is pure algorithmic logic. Separating them establishes clear safety boundaries and isolates unsafe code to `defmt_sink.rs`.

**Alternatives Considered:**
- *Leave usb_logger.rs intact in services/*: Rejected because 615 lines mixing unsafe critical section code with Embassy tasks and pure ring buffers impairs readability and code auditing.

### 5. Semantic Hardware Pin Mapping in BSP

**Decision:** Create `src/bsp/pins.rs` exporting semantic constants organized into nested modules:
- `motor`: `LEFT_SPEED_PWM_PIN` (0), `RIGHT_SPEED_PWM_PIN` (1), `LEFT_DIRECTION_PIN` (2), `RIGHT_DIRECTION_PIN` (3).
- `status`: `STATUS_LED_PIN` (15).
- `wireless`: `CYW43_PWR_PIN` (23), `CYW43_DATA_PIN` (24), `CYW43_CS_PIN` (25), `CYW43_CLK_PIN` (29).

`bsp::board::Board::init()` consumes these constants or documents their mapping explicitly.

**Rationale:** Eliminates magic GPIO pin numbers from hardware peripheral setup and provides a single hardware reference document in code for hardware revisions.

### 6. Canonical Shared Mock Motor

**Decision:** Define `MockMotor` once in `src/domain/motor.rs` gated under `#[cfg(any(test, feature = "mock"))]` and import it in `domain::car` tests.

**Rationale:** Prevents mock duplication and provides a standardized mock actuator for any current and future domain unit tests.

## Risks / Trade-offs

- **[Risk] Path churn across imports in existing modules and tests** → **Mitigation:** Maintain convenient re-exports in `src/lib.rs` during migration, and verify compilation using both `mise run check` (target) and `mise run test-host` (host).
- **[Risk] Unsafe invariants in `usb_logger` broken during split** → **Mitigation:** Keep all existing safety comments intact and maintain the identical critical section synchronization boundary in `defmt_sink.rs`. All 8 host buffer tests must pass.
- **[Risk] In-flight OpenSpec changes (`standardize-firmware-logging`, `enforce-conventional-git`)** → **Mitigation:** Coordinate file movements cleanly and avoid formatting or naming churn outside the modularization boundaries.

## Migration Plan

1. **Step 1: Domain Layer Extraction**:
   - Create `src/domain/protocol.rs` with `DriveCommand`, `DutyLimits`, and packet serialization/deserialization.
   - Create `src/domain/motor.rs` with `Motor` trait, `Direction`, and `MockMotor`.
   - Create `src/domain/car.rs` with pure synchronous `CarControl`, `CarState`, `CarCommand`, and kinematics.
   - Run host tests to ensure domain logic is completely verified.
2. **Step 2: BSP Layer Extraction**:
   - Create `src/bsp/pins.rs` with pinout constants.
   - Move `MotorControl` hardware driver to `src/bsp/motor_driver.rs`.
   - Move `Board` peripheral setup to `src/bsp/board.rs`.
   - Create `src/bsp/mod.rs` re-exporting BSP types.
3. **Step 3: Services Layer Extraction**:
   - Move `ble_peripheral.rs` to `src/services/ble.rs`.
   - Move `indicator.rs` to `src/services/indicator.rs`.
   - Create `src/services/car.rs` containing `car_control_task`.
   - Decompose `usb_logger.rs` into `src/services/usb_logger/{buffer.rs, defmt_sink.rs, mod.rs}`.
   - Create `src/services/mod.rs`.
4. **Step 4: Top-Level Wiring & Verification**:
   - Update `src/lib.rs` and `src/main.rs`.
   - Remove obsolete files (`src/car_control.rs`, `src/motor_control.rs`, `src/board.rs`, `src/protocol.rs`, `src/indicator.rs`, `src/ble_peripheral.rs`, `src/usb_logger.rs`).
   - Run `mise run test-host`, `mise run check`, and `mise run clippy`.
