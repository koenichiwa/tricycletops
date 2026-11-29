#[derive(Copy, Clone, Debug, Default, PartialEq, Eq, defmt::Format)]
pub enum Direction {
    #[default]
    Forward,
    Reverse,
}

pub trait Motor {
    type Error: core::fmt::Debug;

    fn max_duty(&self) -> u16;
    fn set_duty(&mut self, duty: u16, direction: Direction) -> Result<(), Self::Error>;
    fn stop(&mut self) -> Result<(), Self::Error>;
    fn is_stopped(&self) -> bool;
}

#[cfg(test)]
pub mod mock {
    use super::*;
    #[derive(Default, Debug, Clone, PartialEq, Eq)]
    pub struct MockMotor {
        pub max_duty: u16,
        pub current_duty: u16,
        pub current_direction: Direction,
        pub stopped: bool,
        pub fail_set_duty: bool,
        pub fail_stop: bool,
    }

    impl MockMotor {
        pub const fn new(max_duty: u16) -> Self {
            Self {
                max_duty,
                current_duty: 0,
                current_direction: Direction::Forward,
                stopped: true,
                fail_set_duty: false,
                fail_stop: false,
            }
        }
    }

    impl Motor for MockMotor {
        type Error = &'static str;

        fn max_duty(&self) -> u16 {
            self.max_duty
        }

        fn set_duty(&mut self, duty: u16, direction: Direction) -> Result<(), Self::Error> {
            if self.fail_set_duty {
                return Err("mock motor set_duty failed");
            }
            self.current_duty = duty;
            self.current_direction = direction;
            self.stopped = false;
            Ok(())
        }

        fn stop(&mut self) -> Result<(), Self::Error> {
            if self.fail_stop {
                return Err("mock motor stop failed");
            }
            self.current_duty = 0;
            self.stopped = true;
            Ok(())
        }

        fn is_stopped(&self) -> bool {
            self.stopped
        }
    }
}
