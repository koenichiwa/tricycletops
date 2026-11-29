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
