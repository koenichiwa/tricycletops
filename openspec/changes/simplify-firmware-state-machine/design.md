# Design

## Context

The Tricycletops firmware (`tricycletops-fw`) runs on RP2040 using Embassy and `trouble-host`.
Currently, `CarControl::run` coordinates motor drive commands, timeout safety, and status indication. The task uses loosely structured booleans (`has_received_command` and `in_failsafe`) and a shared `INDICATOR_SIGNAL`.

When the robot is stationary or times out, `CarControl::run` continuously hits the 500ms watchdog branch, needlessly re-executing `stop()` and pulsing the indicator. Additionally, both `ble_peripheral` and `CarControl` write to `INDICATOR_SIGNAL`, coupling the motor controller to UI peripherals.

See `proposal.md` for the motivation.

## Goals / Non-Goals

**Goals:**
- Eliminate the 5Hz `Failsafe` blink pattern in `indicator.rs`, keeping `IndicatorState` strictly scoped to connection status (`Advertising` and `Connected`).
- Remove `indicator_signal` from `CarControl`, establishing a clean unidirectional pipeline from `ble_peripheral` to `indicator_task`.
- Implement an explicit state machine (`Stopped` vs `Moving`) in `CarControl` where the 500ms watchdog timeout is armed strictly while the vehicle has active non-zero motor actuation.
- Enable MCU sleep (WFI) while stationary by awaiting commands indefinitely without timeout polling.
- Maintain full host unit test coverage with `cargo test --target host-tuple`.

**Non-Goals:**
- Modifying BLE service or characteristic UUIDs, packet encodings, or GATT contracts.
- Changes to the Android remote controller app.
- Changing motor PWM frequency, slice allocation, or GPIO hardware assignments.

## Decisions

### 1. Explicit `CarState` enum in `CarControl`

Instead of implicit booleans (`has_received_command`, `in_failsafe`), `CarControl::run` will operate on an explicit internal state:

```rust
enum CarState {
    Stopped,
    Moving,
}
```

- **`Stopped`**:
  - Motors are unpowered (duty cycle 0).
  - Awaits `car_command_signal.wait().await` without timeout.
  - Transition on `CarCommand::Drive(cmd)`:
    - If `cmd.left == 0 && cmd.right == 0`: Remains `Stopped`.
    - If non-zero speeds: Calls `set_speeds()`. If successful, transitions to `Moving`. If error, halts motors and remains `Stopped`.
  - Transition on `CarCommand::Disconnected`: Calls `stop()`, remains `Stopped`.

- **`Moving`**:
  - Motors are actively actuated.
  - Awaits `with_timeout(WATCHDOG_TIMEOUT, car_command_signal.wait()).await`.
  - Transition on `Ok(CarCommand::Drive(cmd))`:
    - If `cmd.left == 0 && cmd.right == 0`: Calls `stop()`, transitions to `Stopped`.
    - If non-zero speeds: Calls `set_speeds()`. If successful, remains `Moving`. If error, halts motors and transitions to `Stopped`.
  - Transition on `Ok(CarCommand::Disconnected)`: Calls `stop()`, transitions to `Stopped`.
  - Transition on `Err(_)` (Watchdog timeout elapsed): Calls `stop()`, transitions to `Stopped`.

*Alternatives considered:*
- *Keeping `is_moving: bool`*: A simple boolean would work, but an enum is self-documenting and enforces compiler exhaustiveness.

### 2. Elimination of Indicator Coupling in `CarControl`

The LED indicator represents whether the vehicle is connected and discoverable. Since the indicator no longer flashes at 5Hz when the vehicle stops:
- `ble_peripheral` exclusively emits `IndicatorState::Advertising` and `IndicatorState::Connected`.
- `CarControl` drops `indicator_signal` entirely from its struct, task signature, and helper methods (`handle_command`, `handle_watchdog_timeout`, `handle_disconnect`).

*Alternatives considered:*
- *Retaining an indicator trait in CarControl*: Adds unnecessary abstraction and channel passing when the indicator has no dependency on motor motion.

### 3. Simplified `IndicatorState` and Patterns

`IndicatorState` in `src/indicator.rs` will contain only:
```rust
#[derive(Copy, Clone, Debug, PartialEq, Eq, defmt::Format)]
pub enum IndicatorState {
    Advertising,
    Connected,
}
```

The pattern for `Connected` is solid ON (`on_ms: 1000, off_ms: 0`), and `Advertising` blinks at 1Hz (`on_ms: 500, off_ms: 500`). `Failsafe` and its 100ms rapid blink pattern are deleted.

## Risks / Trade-offs

- **[Risk]** A motor actuator driver error might leave `CarControl` in an invalid state.
  → **Mitigation:** Any error returned by `set_speeds` immediately triggers `self.stop()` and transitions state directly to `Stopped`.
- **[Risk]** Breaking existing host unit tests that expect `IndicatorState` signals from `CarControl`.
  → **Mitigation:** Refactor unit tests in `car_control.rs` and `indicator.rs` to reflect the decoupled API. `CarControl` tests focus strictly on speed splitting, duty application, error handling, and state transitions.
