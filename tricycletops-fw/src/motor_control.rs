pub use crate::domain::motor::{Direction, Motor};
#[cfg(any(test, feature = "mock"))]
pub use crate::domain::motor::MockMotor;

#[cfg(all(target_arch = "arm", target_os = "none"))]
pub use crate::bsp::motor_driver::MotorControl;
