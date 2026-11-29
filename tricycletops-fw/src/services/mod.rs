//! # Services Layer
//!
//! Asynchronous runtime orchestration, background tasks, communication workers, and system supervision.
//!
//! ## What belongs in this layer:
//! - **Embassy asynchronous tasks**: Long-running background tasks spawned onto the executor (e.g. `car_control_task`,
//!   `indicator_task`, `cyw43_task`, `logger_task`).
//! - **Communication services**: Protocol transports and peripheral servers (e.g. BLE GATT advertising and event handling,
//!   USB CDC-ACM logging streams).
//! - **Safety watchdogs & timers**: Asynchronous execution loops managing timeouts (e.g. 500ms drive command keepalive watchdog),
//!   state signaling across tasks via `Signal`, and periodic blinking/telemetry.
//! - **Logger sinks & transport buffers**: Queueing and transport drains connecting runtime log frameworks (`defmt`) to physical links.
//!
//! ## Constraints:
//! - Coordinates domain logic and BSP hardware drivers via asynchronous event loops.
//! - Gated behind the embedded ARM target, except for isolated, pure buffering/state models (e.g. `usb_logger::buffer`)
//!   that are exposed for host unit testing.

#[cfg(all(target_arch = "arm", target_os = "none"))]
pub mod ble;
#[cfg(all(target_arch = "arm", target_os = "none"))]
pub mod car;
pub mod indicator;
pub mod usb_logger;

#[cfg(all(target_arch = "arm", target_os = "none"))]
pub use ble::BleController;
#[cfg(all(target_arch = "arm", target_os = "none"))]
pub use car::car_control_task;
pub use indicator::IndicatorState;
#[cfg(all(target_arch = "arm", target_os = "none"))]
pub use indicator::indicator_task;
