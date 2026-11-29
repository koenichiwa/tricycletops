# Proposal

## Why

Currently, the vehicle status indicator LED incorporates a 5Hz rapid blinking `Failsafe` state that triggers whenever the 500ms command watchdog expires. In practice, because the mobile app halts transmission upon joystick release, this causes the LED to strobe aggressively during routine stops. Furthermore, `CarControl` continues executing a 500ms timeout loop while stationary, repeatedly re-halting already stopped motors and signaling the indicator. Finally, both `ble_peripheral` and `CarControl` concurrently push updates to `INDICATOR_SIGNAL`, introducing unnecessary cross-task coupling.

Simplifying the indicator to two states (1Hz blinking when advertising/disconnected, Solid ON when connected) and refactoring `CarControl` into an explicit moving vs stopped state machine eliminates the dual-writer race, avoids aggressive strobing during normal pauses, and allows the microcontroller core to sleep while the vehicle is stationary.

## What Changes

- **Simplify Indicator States**: Remove the `Failsafe` variant from `IndicatorState` and its 5Hz blink pattern. The status LED is driven exclusively by BLE connection state: 1Hz blinking (500ms ON / 500ms OFF) when advertising/disconnected, and Solid ON when connected.
- **Unidirectional Indicator Signaling**: Remove `indicator_signal` from `CarControl`. The LED indicator is exclusively signaled by `ble_peripheral` upon connection and disconnection events.
- **State-Driven Command Watchdog**: Refactor `CarControl::run` into an explicit state machine (Stopped vs Driving). When stopped or idle, the task waits indefinitely for incoming commands without arming the 500ms watchdog timer, enabling microcontroller sleep (WFI). The 500ms watchdog is armed strictly while non-zero motor speeds are active.
- **Clean Halt Transitions**: When the watchdog expires or a zero-speed command is received, motors are halted and the vehicle cleanly enters the stopped state without re-triggering watchdog loops or strobing the indicator.

## Capabilities

### New Capabilities
*(None)*

### Modified Capabilities
- `remote-car-control`: Update `Peripheral Operational State Indication` to remove the 5Hz failsafe blinking scenario and define the two operational states (Advertising 1Hz blink, Connected solid ON). Update watchdog scenarios to reflect transitioning to stationary halt rather than a distinct failsafe alert state.

## Impact

- `tricycletops-fw/src/indicator.rs`: `IndicatorState` enum and `BlinkPattern` reduced to `Advertising` and `Connected`.
- `tricycletops-fw/src/car_control.rs`: `CarControl::run`, `handle_command`, and `handle_watchdog_timeout` decoupled from `indicator_signal`. State tracking refactored.
- `tricycletops-fw/src/main.rs`: `car_control_task` no longer takes `&INDICATOR_SIGNAL`.
- `tricycletops-fw/src/lib.rs` / host tests: Unit tests in `car_control.rs` and `indicator.rs` updated to verify the simplified behavior.
- `openspec/specs/remote-car-control/spec.md`: Delta spec updating requirement and scenarios for state indication and watchdog halt.
