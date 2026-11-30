# Tasks

## 1. Dependencies Setup

- [x] 1.1 Add `bbqueue` (`0.7.0`) dependency to `tricycletops-fw/Cargo.toml` and verify compilation with `cargo check --target host-tuple` and `cargo check --target thumbv6m-none-eabi`.

## 2. Domain Indicator State Migration (TDD)

- [x] 2.1 Write unit tests for `IndicatorState` and `BlinkPattern` in `src/domain/indicator.rs` and verify test failure on missing module (`mise run test-host`).
- [x] 2.2 Implement `IndicatorState` and `BlinkPattern` in `src/domain/indicator.rs`, export via `src/domain.rs`, and update `src/services/indicator.rs` to consume from `domain::indicator`.
- [x] 2.3 Verify domain indicator tests pass on host via `mise run test-host`.

## 3. Infrastructure USB Buffer Framing (TDD)

- [ ] 3.1 Create `src/infra/` module and write host unit test suite in `src/infra/usb_buffer.rs` asserting atomic frame commits, clean drops on scratch buffer overflow (>512 B), clean drops on queue saturation, and CDC packet chunking with ZLP signaling, confirming test failures on unimplemented features (`mise run test-host`).
- [ ] 3.2 Implement scratch buffer staging, atomic `bbqueue` commit, and chunk reader abstractions in `src/infra/usb_buffer.rs`, export via `src/infra.rs`, and verify with `mise run test-host`.
- [ ] 3.3 Update `src/lib.rs` to expose `domain` and `infra` unconditionally for host testing, and strictly gate `services` to `#[cfg(all(target_arch = "arm", target_os = "none"))]`.

## 4. Concurrency Safety & Defmt Global Logger

- [ ] 4.1 Refactor `src/services/usb_logger/defmt_sink.rs` to eliminate public `UnsafeCell` instances and raw pointer dereferences, encapsulating state within `critical_section::Mutex<RefCell<Option<LoggerInner>>>` with lazy initialization.
- [ ] 4.2 Add `DROPPED_FRAMES` atomic counter in `src/services/usb_logger/defmt_sink.rs` and expose `usb_logger::dropped_frames() -> u32` telemetry function.
- [ ] 4.3 Remove obsolete `src/services/usb_logger/buffer.rs` and verify compilation of defmt global logger on ARM target via `mise run //tricycletops-fw:check`.

## 5. CDC-ACM Drain Task & USB Integration

- [ ] 5.1 Refactor `cdc_task` in `src/services/usb_logger.rs` to drain chunks directly from `bbqueue::Consumer` using `AtomicWaker` for sleeping, transmitting 64-byte packets with ZLP boundary signaling and clean disconnect recovery.
- [ ] 5.2 Update `init_usb` and `run` in `src/services/usb_logger.rs` to wire the `Consumer` into `cdc_task` and verify with `mise run //tricycletops-fw:check`.

## 6. Verification & Linting

- [ ] 6.1 Run all host tests (`mise run test-host`), target clippy (`mise run //tricycletops-fw:clippy`), and formatting checks (`mise run //tricycletops-fw:fmt-check`).
- [ ] 6.2 Run full workspace validation (`mise run check`) to verify zero regressions across firmware and app.
