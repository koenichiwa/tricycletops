//! # Domain Layer
//!
//! Core business logic, kinematics, state machines, protocol codecs, and hardware-independent traits.
//!
//! ## What belongs in this layer:
//! - **Pure business & motion logic**: Pure synchronous calculations such as differential drive kinematics,
//!   steering/speed clamping, and vehicle control state machines.
//! - **Wire protocol codecs**: Serialization and deserialization of network/BLE packets, payload validation,
//!   and communication data structures (`DriveCommand`, `DutyLimits`).
//! - **Hardware-agnostic traits & test doubles**: Abstract interfaces describing capabilities required by the
//!   domain (e.g. `Motor` trait) along with canonical mock implementations (`MockMotor`) for unit tests.
//!
//! ## Constraints:
//! - **Zero embedded/runtime dependencies**: Pure Rust only. No RP2040 PAC/HAL types, GPIO pins, or Embassy
//!   async executor/timer constructs.
//! - **100% Host-Testable**: Must compile cleanly on developer host environments (`x86_64`, `aarch64`)
//!   without `#[cfg]` target gating.

pub mod car;
pub mod indicator;
pub mod motor;
pub mod protocol;

pub use indicator::{BlinkPattern, IndicatorState};
