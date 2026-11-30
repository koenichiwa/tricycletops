//! # Infrastructure Layer
//!
//! Hardware-agnostic platform plumbing, transport buffers, framing, and communication adapters.
//!
//! ## What belongs in this layer:
//! - **Transport queue buffering**: Lockless contiguous SPSC queues (`bbqueue`), staging buffers,
//!   and packet chunking logic (`usb_buffer`).
//! - **Transport framing & packetization**: USB CDC-ACM chunk slicing, Zero-Length Packet (ZLP) signaling,
//!   and atomic frame staging.
//!
//! ## Constraints:
//! - **Zero embedded/runtime dependencies**: Pure Rust only. No RP2040 PAC/HAL types or Embassy dependencies.
//! - **100% Host-Testable**: Must compile cleanly on developer host environments (`x86_64`, `aarch64`)
//!   without `#[cfg]` target gating.

pub mod usb_buffer;

pub use usb_buffer::{ChunkReader, CommitError, PacketAction, ScratchBuffer};
