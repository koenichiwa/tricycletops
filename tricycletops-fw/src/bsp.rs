//! # Board Support Package (BSP) Layer
//!
//! Hardware abstraction, peripheral initialization, and board-specific driver bindings for the RP2040 (Raspberry Pi Pico W).
//!
//! ## What belongs in this layer:
//! - **Board peripheral initialization**: Central configuration of MCU peripherals (`Board::init`), including
//!   PWM slices, GPIO lines, PIO state machines, DMA channels, interrupts (`Irqs`), and the USB driver.
//! - **Typed peripheral and pin mappings**: Strongly typed subsystem hardware definitions (`BoardPeripherals`,
//!   `MotorPins`, `StatusPins`, `WirelessPeripherals`) wrapping Embassy `Peri` types.
//! - **Concrete hardware drivers**: Hardware-specific implementations of domain traits bound to concrete RP2040
//!   peripherals (e.g. `MotorControl` driving RP2040 PWM and GPIO lines via the `Motor` trait).
//! - **Low-level bus bridges**: Peripheral transport configurations such as PIO SPI for the CYW43 Wi-Fi/Bluetooth chip.
//!
//! ## Constraints:
//! - Target-gated behind `#[cfg(all(target_arch = "arm", target_os = "none"))]`.
//! - Encapsulates direct interaction with `embassy-rp` hardware abstractions so upper layers remain decoupled from raw registers and pinouts.

pub mod board;
pub mod motor_driver;
pub mod pins;

pub use board::{Board, Cyw43Runner, Cyw43Spi, UsbDriver};
pub use motor_driver::MotorControl;
pub use pins::{BoardPeripherals, MotorPins, StatusPins, WirelessPeripherals};
