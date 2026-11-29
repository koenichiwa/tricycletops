# Tasks

## 1. Indicator State Simplification

- [x] 1.1 Define API: Update `IndicatorState` enum in `src/indicator.rs` to retain only `Advertising` and `Connected`, removing the `Failsafe` variant and its 5Hz blink pattern
- [x] 1.2 Create tests: Update unit tests in `src/indicator.rs` to assert patterns for `Advertising` (1Hz blink) and `Connected` (solid ON), and verify with `mise run //tricycletops-fw:test-host`
- [x] 1.3 Implement code: Ensure `indicator_task` in `src/indicator.rs` runs smoothly with the 2-state definition

## 2. CarControl API and Unit Test Decoupling

- [x] 2.1 Define API: Update `CarControl` helper methods (`handle_command`, `handle_watchdog_timeout`, `handle_disconnect`) in `src/car_control.rs` to remove `indicator_signal` and `in_failsafe` parameters
- [x] 2.2 Create tests: Refactor host unit tests in `src/car_control.rs` to test speed commands, watchdog halts, motor error handling, and disconnects without mock indicator signals, verifying with `mise run //tricycletops-fw:test-host`

## 3. CarControl State Machine & System Integration

- [x] 3.1 Implement code: Introduce `CarState` (`Stopped`, `Moving`) in `CarControl::run` in `src/car_control.rs` so that 500ms watchdog timeouts are only armed while moving and stationary states sleep without polling
- [x] 3.2 Implement code: Update `car_control_task` signature in `src/car_control.rs` and update `src/main.rs` to remove `INDICATOR_SIGNAL` from `car_control_task`

## 4. Verification & Validation

- [x] 4.1 Verify firmware target compilation with `mise run //tricycletops-fw:check` and host unit tests with `mise run //tricycletops-fw:test-host`
- [x] 4.2 Run full project validation suite with `mise run check`
