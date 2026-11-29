use crate::domain::motor::{Direction, Motor};
use crate::domain::protocol::{DriveCommand, DutyLimits};

pub const LEFT_MOTOR_MIN_DUTY: u16 = 200;
pub const RIGHT_MOTOR_MIN_DUTY: u16 = 200;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CarControlError<L, R> {
    LeftMotor(L),
    RightMotor(R),
}

pub struct CarControl<L, R> {
    left_motor: L,
    right_motor: R,
}

impl<L: Motor, R: Motor> CarControl<L, R> {
    pub const fn new(left_motor: L, right_motor: R) -> Self {
        Self {
            left_motor,
            right_motor,
        }
    }

    pub fn duty_limits(&self) -> DutyLimits {
        DutyLimits {
            left_min: LEFT_MOTOR_MIN_DUTY,
            left_max: self.left_motor.max_duty(),
            right_min: RIGHT_MOTOR_MIN_DUTY,
            right_max: self.right_motor.max_duty(),
        }
    }

    /// Set individual speeds for left and right motors.
    /// Inputs should be integers between -max_duty and max_duty.
    pub fn set_speeds(
        &mut self,
        left_speed: i32,
        right_speed: i32,
    ) -> Result<(), CarControlError<L::Error, R::Error>> {
        let (left_duty, left_dir) = split_speed(left_speed, self.left_motor.max_duty());
        let (right_duty, right_dir) = split_speed(right_speed, self.right_motor.max_duty());

        self.left_motor
            .set_duty(left_duty, left_dir)
            .map_err(CarControlError::LeftMotor)?;
        self.right_motor
            .set_duty(right_duty, right_dir)
            .map_err(CarControlError::RightMotor)?;

        Ok(())
    }

    pub fn stop(&mut self) -> Result<(), CarControlError<L::Error, R::Error>> {
        let left_res = self.left_motor.stop().map_err(CarControlError::LeftMotor);
        let right_res = self.right_motor.stop().map_err(CarControlError::RightMotor);
        left_res?;
        right_res?;
        Ok(())
    }

    pub fn left_motor(&self) -> &L {
        &self.left_motor
    }

    pub fn right_motor(&self) -> &R {
        &self.right_motor
    }

    pub fn left_motor_mut(&mut self) -> &mut L {
        &mut self.left_motor
    }

    pub fn right_motor_mut(&mut self) -> &mut R {
        &mut self.right_motor
    }

    pub fn handle_command(
        &mut self,
        cmd: DriveCommand,
    ) -> Result<(), CarControlError<L::Error, R::Error>> {
        if cmd.left == 0 && cmd.right == 0 {
            self.stop()
        } else {
            match self.set_speeds(cmd.left, cmd.right) {
                Ok(()) => Ok(()),
                Err(err) => {
                    let _ = self.stop();
                    Err(err)
                }
            }
        }
    }

    pub fn is_stopped(&self) -> bool {
        self.left_motor.is_stopped() && self.right_motor.is_stopped()
    }

    pub fn handle_watchdog_timeout(&mut self) {
        let _ = self.stop();
    }

    pub fn handle_disconnect(&mut self) -> Result<(), CarControlError<L::Error, R::Error>> {
        self.stop()
    }
}

pub fn split_speed(speed: i32, max_duty: u16) -> (u16, Direction) {
    let clamped = speed.clamp(-(max_duty as i32), max_duty as i32);
    if clamped >= 0 {
        (clamped as u16, Direction::Forward)
    } else {
        (clamped.unsigned_abs() as u16, Direction::Reverse)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::motor::mock::MockMotor;

    #[test]
    fn test_split_speed_zero() {
        let (duty, dir) = split_speed(0, 2500);
        assert_eq!(duty, 0);
        assert_eq!(dir, Direction::Forward);
    }

    #[test]
    fn test_split_speed_forward() {
        let (duty, dir) = split_speed(1500, 2500);
        assert_eq!(duty, 1500);
        assert_eq!(dir, Direction::Forward);
    }

    #[test]
    fn test_split_speed_reverse() {
        let (duty, dir) = split_speed(-1500, 2500);
        assert_eq!(duty, 1500);
        assert_eq!(dir, Direction::Reverse);
    }

    #[test]
    fn test_split_speed_clamping_positive() {
        let (duty, dir) = split_speed(5000, 2500);
        assert_eq!(duty, 2500);
        assert_eq!(dir, Direction::Forward);

        let (duty, dir) = split_speed(i32::MAX, 2500);
        assert_eq!(duty, 2500);
        assert_eq!(dir, Direction::Forward);
    }

    #[test]
    fn test_split_speed_clamping_negative() {
        let (duty, dir) = split_speed(-5000, 2500);
        assert_eq!(duty, 2500);
        assert_eq!(dir, Direction::Reverse);

        let (duty, dir) = split_speed(i32::MIN, 2500);
        assert_eq!(duty, 2500);
        assert_eq!(dir, Direction::Reverse);
    }

    #[test]
    fn test_split_speed_boundary_exact_max() {
        let (duty, dir) = split_speed(2500, 2500);
        assert_eq!(duty, 2500);
        assert_eq!(dir, Direction::Forward);

        let (duty, dir) = split_speed(-2500, 2500);
        assert_eq!(duty, 2500);
        assert_eq!(dir, Direction::Reverse);
    }

    #[test]
    fn test_car_control_duty_limits() {
        let left = MockMotor::new(2500);
        let right = MockMotor::new(3000);
        let car = CarControl::new(left, right);
        let limits = car.duty_limits();
        assert_eq!(limits.left_min, 200);
        assert_eq!(limits.left_max, 2500);
        assert_eq!(limits.right_min, 200);
        assert_eq!(limits.right_max, 3000);
    }

    #[test]
    fn test_car_control_set_speeds() {
        let left = MockMotor::new(2500);
        let right = MockMotor::new(2500);
        let mut car = CarControl::new(left, right);

        assert!(car.is_stopped());
        assert!(car.set_speeds(1000, -1500).is_ok());
        assert_eq!(car.left_motor().current_duty, 1000);
        assert_eq!(car.left_motor().current_direction, Direction::Forward);
        assert!(!car.left_motor().stopped);

        assert_eq!(car.right_motor().current_duty, 1500);
        assert_eq!(car.right_motor().current_direction, Direction::Reverse);
        assert!(!car.right_motor().stopped);
        assert!(!car.is_stopped());
    }

    #[test]
    fn test_car_control_stop() {
        let left = MockMotor::new(2500);
        let right = MockMotor::new(2500);
        let mut car = CarControl::new(left, right);

        assert!(car.is_stopped());
        assert!(car.set_speeds(1000, 1000).is_ok());
        assert!(!car.is_stopped());
        assert!(car.stop().is_ok());
        assert!(car.left_motor().stopped);
        assert_eq!(car.left_motor().current_duty, 0);
        assert!(car.right_motor().stopped);
        assert_eq!(car.right_motor().current_duty, 0);
        assert!(car.is_stopped());
    }

    #[test]
    fn test_car_control_motor_error() {
        let left = MockMotor::new(2500);
        let mut right = MockMotor::new(2500);
        right.fail_set_duty = true;
        let mut car = CarControl::new(left, right);

        let res = car.set_speeds(1000, 1000);
        assert_eq!(
            res,
            Err(CarControlError::RightMotor("mock motor set_duty failed"))
        );
    }

    #[test]
    fn test_car_control_motor_error_halts_motors() {
        let left = MockMotor::new(2500);
        let mut right = MockMotor::new(2500);
        right.fail_set_duty = true;
        let mut car = CarControl::new(left, right);

        let cmd = DriveCommand {
            left: 1000,
            right: 1000,
        };
        let res = car.handle_command(cmd);

        assert_eq!(
            res,
            Err(CarControlError::RightMotor("mock motor set_duty failed"))
        );
        assert!(car.left_motor().stopped);
        assert!(car.right_motor().stopped);
        assert!(car.is_stopped());
    }

    #[test]
    fn test_car_control_watchdog_timeout() {
        let left = MockMotor::new(2500);
        let right = MockMotor::new(2500);
        let mut car = CarControl::new(left, right);

        // Start motors
        assert!(car.set_speeds(1000, 1000).is_ok());
        assert!(!car.left_motor().stopped);
        assert!(!car.is_stopped());

        // Watchdog timeout occurs
        car.handle_watchdog_timeout();

        assert!(car.left_motor().stopped);
        assert_eq!(car.left_motor().current_duty, 0);
        assert!(car.right_motor().stopped);
        assert_eq!(car.right_motor().current_duty, 0);
        assert!(car.is_stopped());
    }

    #[test]
    fn test_car_control_handle_disconnect() {
        let left = MockMotor::new(2500);
        let right = MockMotor::new(2500);
        let mut car = CarControl::new(left, right);

        assert!(car.set_speeds(1000, 1000).is_ok());
        assert!(!car.is_stopped());
        let res = car.handle_disconnect();

        assert!(res.is_ok());
        assert!(car.left_motor().stopped);
        assert!(car.right_motor().stopped);
        assert!(car.is_stopped());
    }

    #[test]
    fn test_car_control_handle_command_drive_and_stop() {
        let left = MockMotor::new(2500);
        let right = MockMotor::new(2500);
        let mut car = CarControl::new(left, right);

        let cmd = DriveCommand {
            left: 1200,
            right: -1200,
        };
        let res = car.handle_command(cmd);

        assert!(res.is_ok());
        assert_eq!(car.left_motor().current_duty, 1200);
        assert_eq!(car.left_motor().current_direction, Direction::Forward);
        assert_eq!(car.right_motor().current_duty, 1200);
        assert_eq!(car.right_motor().current_direction, Direction::Reverse);
        assert!(!car.is_stopped());

        // Zero-speed command halts motors
        let stop_cmd = DriveCommand { left: 0, right: 0 };
        let res_stop = car.handle_command(stop_cmd);
        assert!(res_stop.is_ok());
        assert!(car.left_motor().stopped);
        assert!(car.right_motor().stopped);
        assert!(car.is_stopped());
    }

    #[test]
    fn test_car_control_is_stopped_lifecycle() {
        let left = MockMotor::new(2500);
        let right = MockMotor::new(2500);
        let mut car = CarControl::new(left, right);

        // Initially stopped
        assert!(car.is_stopped());

        // Moving when non-zero speeds are set
        assert!(
            car.handle_command(DriveCommand {
                left: 500,
                right: 500
            })
            .is_ok()
        );
        assert!(!car.is_stopped());

        // Stopped after zero-speed drive command
        assert!(
            car.handle_command(DriveCommand { left: 0, right: 0 })
                .is_ok()
        );
        assert!(car.is_stopped());

        // Moving when single motor is active
        assert!(
            car.handle_command(DriveCommand {
                left: 500,
                right: 0
            })
            .is_ok()
        );
        assert!(!car.is_stopped());

        // Stopped after watchdog timeout
        car.handle_watchdog_timeout();
        assert!(car.is_stopped());
    }
}
