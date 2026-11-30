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
//! - **Logger sinks & transport drains**: Connecting runtime log frameworks (`defmt`) to physical links over USB CDC-ACM.
//!
//! ## Constraints:
//! - Strictly target-gated behind `#[cfg(all(target_arch = "arm", target_os = "none"))]`.
//! - Coordinates domain logic and BSP hardware drivers via asynchronous event loops.

pub mod ble;
pub mod car;
pub mod indicator;
pub mod usb_logger;

pub use ble::BleController;
pub use car::car_control_task;
pub use indicator::{IndicatorState, indicator_task};
pub use usb_logger::{cdc_task, dropped_frames, init_usb, logger_task, run};
