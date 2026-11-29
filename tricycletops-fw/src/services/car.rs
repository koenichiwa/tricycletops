use defmt::{info, warn};
use embassy_sync::blocking_mutex::raw::ThreadModeRawMutex;
use embassy_sync::signal::Signal;
use embassy_time::{Duration, with_timeout};

use crate::bsp::MotorControl;
use crate::domain::car::{CarControl, CarState};
use crate::domain::protocol::CarCommand;

pub async fn run_car(
    mut car: CarControl<MotorControl<'static>, MotorControl<'static>>,
    car_command_signal: &'static Signal<ThreadModeRawMutex, CarCommand>,
) -> ! {
    const WATCHDOG_TIMEOUT: Duration = Duration::from_millis(500);

    let mut state = CarState::Stopped;

    loop {
        let command_res = match state {
            CarState::Stopped => Ok(car_command_signal.wait().await),
            CarState::Moving => with_timeout(WATCHDOG_TIMEOUT, car_command_signal.wait()).await,
        };

        match command_res {
            Ok(CarCommand::Drive(cmd)) => {
                info!(
                    "Car control task: setting speeds left={}, right={}",
                    cmd.left, cmd.right
                );
                let is_moving = cmd.left != 0 || cmd.right != 0;
                state = match car.handle_command(cmd) {
                    Ok(()) if is_moving => CarState::Moving,
                    Ok(()) => CarState::Stopped,
                    Err(err) => {
                        warn!(
                            "Motor error setting speeds: {:?}",
                            defmt::Debug2Format(&err)
                        );
                        CarState::Stopped
                    }
                };
            }
            Ok(CarCommand::Disconnected) => {
                if let Err(err) = car.handle_disconnect() {
                    warn!(
                        "Motor error during disconnect: {:?}",
                        defmt::Debug2Format(&err)
                    );
                }
                state = CarState::Stopped;
            }
            Err(_) => {
                // Watchdog timeout elapsed without receiving a new drive command -> safety halt
                car.handle_watchdog_timeout();
                state = CarState::Stopped;
            }
        }
    }
}

#[embassy_executor::task]
pub async fn car_control_task(
    car: CarControl<MotorControl<'static>, MotorControl<'static>>,
    command_signal: &'static Signal<ThreadModeRawMutex, CarCommand>,
) -> ! {
    run_car(car, command_signal).await
}
