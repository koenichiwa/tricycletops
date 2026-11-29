use embassy_rp::{
    gpio::Output,
    pwm::{PwmError, PwmOutput, SetDutyCycle},
};

use crate::domain::motor::{Direction, Motor};

pub struct MotorControl<'a> {
    speed_pin: PwmOutput<'a>,
    direction_pin: Output<'a>,
    stopped: bool,
}

impl<'a> MotorControl<'a> {
    pub const fn new(speed_pin: PwmOutput<'a>, direction_pin: Output<'a>) -> Self {
        Self {
            speed_pin,
            direction_pin,
            stopped: true,
        }
    }
}

impl<'a> Motor for MotorControl<'a> {
    type Error = PwmError;

    fn max_duty(&self) -> u16 {
        self.speed_pin.max_duty_cycle()
    }

    fn set_duty(&mut self, duty: u16, direction: Direction) -> Result<(), Self::Error> {
        let max_duty = self.max_duty();
        let duty = duty.min(max_duty);

        if duty == 0 {
            return self.stop();
        }

        match direction {
            Direction::Forward => {
                self.speed_pin.set_duty_cycle(duty)?;
                self.direction_pin.set_low();
            }
            Direction::Reverse => {
                self.speed_pin.set_duty_cycle(max_duty - duty)?;
                self.direction_pin.set_high();
            }
        }

        self.stopped = false;

        Ok(())
    }

    fn stop(&mut self) -> Result<(), Self::Error> {
        self.speed_pin.set_duty_cycle_fully_off()?;
        self.direction_pin.set_low();
        self.stopped = true;
        Ok(())
    }

    fn is_stopped(&self) -> bool {
        self.stopped
    }
}
