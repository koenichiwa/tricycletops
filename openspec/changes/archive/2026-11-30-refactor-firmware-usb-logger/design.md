# Design: Refactor Firmware USB Logger with BBQueue and Atomic Framing

## Context

See `proposal.md` - Why.

The current USB CDC-ACM transport in `tricycletops-fw` uses an in-tree double-buffer (`[LogBuffer; 2]`) in `src/services/usb_logger/buffer.rs` and raw pointer / `UnsafeCell` manipulation in `src/services/usb_logger/defmt_sink.rs`. Because `defmt::Encoder` emits partial byte chunks during encoding directly into the active buffer, an overflow event mid-frame truncates the frame in the active buffer. When that buffer is later flushed to the host, `defmt-print` desynchronizes or crashes.

Furthermore, module boundaries are conflated: `IndicatorState` is vehicle domain logic trapped inside `services/indicator.rs`, while pure transport buffering lives inside `services/`, forcing `lib.rs` to expose `services` to host tests via `#[cfg(any(..., test))]` workarounds.

## Goals / Non-Goals

**Goals:**
- Guarantee **zero stream corruption**: only complete, intact `defmt` frames are ever committed to the USB transmission queue.
- Drop whole frames atomically upon scratch buffer overflow (>512 bytes) or queue saturation.
- Replace double-buffering with a lockless BipBuffer (`bbqueue`) to eliminate memory fragmentation on small frame flushes.
- Provide observable telemetry for dropped frames via `usb_logger::dropped_frames()`.
- Eliminate public `UnsafeCell` fields and raw pointer dereferences by adopting `critical_section::Mutex<RefCell<_>>`.
- Maintain event-driven sleeping via `AtomicWaker` (0% CPU when idle) and USB Zero-Length Packet (ZLP) framing on 64-byte boundaries.
- Realign architectural layers: move `IndicatorState` to `domain::indicator`, introduce `src/infra/` for pure transport buffering (`usb_buffer.rs`), and strictly gate `services` to ARM targets.
- Retain dual lib/host unit testability (`mise run test-host`) for domain state and infrastructure queue framing.

**Non-Goals:**
- Implementing host-to-device serial command reception or shell interaction.
- Changing `defmt-print` invocations or host log formatting tasks in `mise.toml`.

## Decisions

### 1. Adopt `bbqueue` (`0.5.1`) for SPSC Queue Management
- **Decision:** Use `bbqueue` (`0.5.1`) as the underlying bounded ring/bip-buffer queue between the synchronous `defmt::Logger` producer and the asynchronous `cdc_task` consumer.
- **Rationale:** `bbqueue` is a mature, lock-free `#![no_std]` SPSC queue based on BipBuffers. Unlike traditional byte rings, it grants contiguous slices of memory, enabling zero-copy writes from the scratch buffer and zero-copy packet slices directly to `sender.write_packet()`.
- **Queue Sizing:** `const QUEUE_SIZE: usize = 4096;` (4 KB). Consumes ~1.5% of RP2040 SRAM and holds 150–250 typical encoded log frames during disconnection.
- **Alternatives Considered:**
  - *In-tree custom circular ring buffer*: Achieves similar byte packing, but requires writing, testing, and maintaining lock-free wrapping and slicing logic in-tree.
  - *Keep double-buffering*: Wastes up to 50% of buffer capacity on small frame flushes (e.g. 20-byte messages locking a 1024-byte buffer while awaiting USB transmission).

### 2. Scratch-Buffer Staging & Atomic Frame Commit
- **Decision:** Allocate a dedicated 512-byte scratch buffer (`scratch: [u8; 512]`) within the static logger state. `defmt::Encoder` writes exclusively into this scratch buffer during `acquire()`, `write()`, and `release()`. Only at `release()` is the frame committed to `bbqueue` in a single operation.
- **Rationale:** `defmt::Encoder` emits bytes across multiple callback invocations without exposing the total frame length upfront. Staging in a scratch buffer allows calculating the exact length and verifying queue space before committing anything.
- **Overflow / Drop Policy:**
  - If the encoded frame exceeds 512 bytes, `scratch_overflow` is flagged and the frame is dropped.
  - If `producer.grant_exact(len)` fails due to queue saturation, the frame is dropped.
  - In both drop cases, `DROPPED_FRAMES.fetch_add(1, Ordering::Relaxed)` is incremented. The queue remains pristine; not a single partial byte is committed.
- **Alternatives Considered:**
  - *Direct streaming into queue with rollback*: Rolling back a partial BipBuffer grant requires tracking partial commits and increases critical-section complexity.

### 3. Concurrency Safety: `Mutex<RefCell<Option<LoggerInner>>>`
- **Decision:** Replace `UsbLogger`'s public `UnsafeCell` fields (`taken`, `restore`, `encoder`, `controller`) with safe `critical_section::Mutex<RefCell<Option<LoggerInner>>>` and an encapsulated `RestoreState` token.
- **Rationale:** Within `defmt::Logger` methods (`acquire`, `write`, `release`), interrupts are masked. Accessing `RefCell` inside `critical_section::with(|cs| ...)` is 100% safe Rust without pointer arithmetic.
- **Lazy Split Initialization:** On the first call to `acquire()`, if the logger state is `None`, `QUEUE.try_split()` is called. The producer is stored in `LOGGER_STATE` and the consumer is stored in `CONSUMER_STATE`. This allows logging during early system boot before `init_usb` is called.

### 4. Zero-Copy CDC-ACM Task with ZLP and `AtomicWaker`
- **Decision:** The `cdc_task` claims the `Consumer` handle, registers with `AtomicWaker`, and sleeps using `poll_fn` when the queue is empty.
- **Transmission Flow:**
  1. `consumer.read()` grants a contiguous slice of available bytes.
  2. Slices up to `packet_size` (64 bytes) are sent via `sender.write_packet(&grant.buf()[..len]).await`.
  3. `grant.release(len)` immediately frees the memory back to the BipBuffer.
  4. If `len == packet_size` and no further bytes are ready, send a Zero-Length Packet (`sender.write_packet(&[]).await`) to prevent host-side buffer latency.
  5. On USB disconnect (`EndpointError::Disabled`), `grant.release(grant.buf().len())` drops pending backlog and waits for reconnection.

### 5. Architectural Layer Realignment (`domain` vs `infra` vs `services`)
- **Decision:**
  1. **Move `IndicatorState` to `src/domain/indicator.rs`**: Vehicle signaling state (`IndicatorState`) and cadence mapping (`BlinkPattern`) represent pure vehicle behavior and belong in the `domain` layer. `src/services/indicator.rs` remains strictly an asynchronous GPIO adapter driving the LED pin.
  2. **Introduce `src/infra/` for pure transport plumbing**: Create `src/infra/usb_buffer.rs` for hardware-agnostic framing, staging, and packet chunk extraction algorithms.
  3. **Strict Target Gating for `services`**: `src/lib.rs` will expose `domain` and `infra` unconditionally (available for fast host tests via `mise run test-host`), while `services` and `bsp` are strictly target-gated to `#[cfg(all(target_arch = "arm", target_os = "none"))]`. This eliminates `#[cfg(any(..., test))]` workarounds from `services`.
- **Rationale:** Aligns codebase with clean domain-driven architecture. Domain owns vehicle rules; infra owns hardware-agnostic plumbing; services owns async Embassy orchestration; bsp owns board pinout and hardware bindings.

## Risks / Trade-offs

- **[Trade-off] Additional Static Memory:** A 512-byte scratch buffer and 4096-byte `bbqueue` consume 4608 bytes of static `.bss` RAM.
  - *Mitigation:* The RP2040 has 264 KB of SRAM; this represents only ~1.7% of total memory and prevents stack overflow by staying off the Cortex-M0+ stack.
- **[Trade-off] Max Single Frame Limit:** Log frames larger than 512 bytes will be dropped.
  - *Mitigation:* `defmt` messages are heavily compressed; format strings are interned integers and typical log calls generate 4–30 bytes. Even detailed panic traces stay well under 250 bytes.
- **[Risk] Producer/Consumer Starvation on Host Disconnect:** While disconnected from a USB host, the queue will fill up and incoming frames will be dropped.
  - *Mitigation:* This is the desired non-blocking behavior. Motor control loops and BLE keepalives continue running without delay. Dropped frames are tracked in `DROPPED_FRAMES`.
