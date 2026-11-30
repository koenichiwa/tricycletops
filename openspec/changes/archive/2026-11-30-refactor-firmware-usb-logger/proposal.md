# Proposal

## Why

The current in-tree defmt USB logger in `tricycletops-fw` writes encoded bytes directly into a double-buffered queue. When the active buffer fills during transmission, excess bytes are dropped mid-frame, causing truncated and corrupted frames to be transmitted to the host and crashing or desynchronizing `defmt-print`. Furthermore, double-buffering wastes up to 50% of buffer memory on small frame flushes, dropped frames cannot be monitored due to a lack of telemetry, and the concurrency architecture relies on public `UnsafeCell` instances and raw pointer dereferences.

In addition, pure data structures and behavioral models are misaligned across architectural boundaries: `IndicatorState` (pure vehicle signaling domain logic) is trapped inside `src/services/indicator.rs`, while `buffer.rs` (pure transport buffering) sits awkwardly inside `services/`, forcing awkward `#[cfg(any(..., test))]` module gating hacks in `src/lib.rs`.

Refactoring the logging transport to use `bbqueue` with scratch-buffer atomic commits, introducing a dedicated `infra` layer for transport buffering, moving `IndicatorState` to `domain`, and adopting safe `critical_section::Mutex<RefCell<_>>` encapsulation will guarantee log stream integrity, maximize memory efficiency, eliminate unsafe pointer aliasing, and enforce clean architectural layer boundaries.

## What Changes

- **Add `bbqueue` Dependency**: Introduce the `bbqueue` crate (version `0.5.1`) for lockless, contiguous SPSC BipBuffer queue management across interrupts and async tasks.
- **Introduce `src/infra/` Transport Layer**: Create `src/infra/` (housing `src/infra/usb_buffer.rs`) for pure, hardware-agnostic transport framing and packet slicing, fully testable on host without Embassy dependencies.
- **Relocate Vehicle Signaling to Domain**: Move `IndicatorState` and `BlinkPattern` from `src/services/indicator.rs` to `src/domain/indicator.rs`, keeping `services::indicator` strictly as an asynchronous GPIO adapter task.
- **Clean Up `src/lib.rs` Target Gating**: Unconditionally expose `domain` and `infra` for host unit tests (`mise run test-host`) while strictly gating `services` to the ARM target (`#[cfg(all(target_arch = "arm", target_os = "none"))]`), removing `test` gating workarounds.
- **Scratch-Buffer Staging & Atomic Frame Commits**: Statically allocate a 512-byte scratch buffer to encode frames. Commit frames to `bbqueue` atomically only when completely encoded and space is available; drop whole frames atomically if the scratch buffer or queue overflows.
- **Dropped Frame Telemetry**: Expose an atomic counter (`dropped_frames()`) tracking the number of dropped frames due to queue saturation or frame overflow.
- **Encapsulate Concurrency Safely**: Replace public `UnsafeCell` fields and raw pointer dereferences in `defmt_sink.rs` with safe `critical_section::Mutex<RefCell<Option<LoggerInner>>>` and `RestoreState` tracking.
- **Refactor `cdc_task` & `init_usb`**: Update the CDC-ACM transmission task to drain grants directly from `bbqueue::Consumer` while preserving `AtomicWaker` sleeping, connection waiting, and Zero-Length Packet (ZLP) framing.

## Capabilities

### New Capabilities
- `usb-diagnostic-logging`: Defines requirement contracts for atomic defmt frame delivery, non-blocking lockless queue buffering via `bbqueue`, dropped frame telemetry, and CDC-ACM USB packet streaming with Zero-Length Packet (ZLP) boundary signaling.

### Modified Capabilities
*(None)*

## Impact

- **Firmware Dependencies**: Adds `bbqueue = "0.7.0"` to `tricycletops-fw/Cargo.toml`.
- **Firmware Architecture**: Adds `src/infra/` module. Relocates `IndicatorState` to `src/domain/indicator.rs`. `src/services` is strictly target-gated to ARM.
- **Firmware Implementation**: Refactors `src/services/usb_logger.rs`, replaces `src/services/usb_logger/buffer.rs` with `src/infra/usb_buffer.rs`, refactors `src/services/usb_logger/defmt_sink.rs`, and updates `src/services/indicator.rs`.
- **Breaking Internal Changes**: Moves `IndicatorState` from `tricycletops_fw::services::indicator` to `tricycletops_fw::domain::indicator`. Replaces `LogBuffer` / `Controller` in `src/services/usb_logger/buffer.rs` with `infra::usb_buffer`.
- **Host Tests**: Adds unit tests in `src/domain/indicator.rs` and `src/infra/usb_buffer.rs` run via `mise run test-host`.
