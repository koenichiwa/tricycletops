use defmt::{info, warn};
use embassy_sync::blocking_mutex::raw::ThreadModeRawMutex;
use embassy_sync::signal::Signal;
use embassy_time::{Duration, with_timeout};

use crate::bsp::MotorControl;
use crate::domain::car::CarControl;
use crate::domain::protocol::CarCommand;

pub async fn run_car(
    mut car: CarControl<MotorControl<'static>, MotorControl<'static>>,
    car_command_signal: &'static Signal<ThreadModeRawMutex, CarCommand>,
) -> ! {
    const WATCHDOG_TIMEOUT: Duration = Duration::from_millis(500);

    loop {
        let command_res = if car.is_stopped() {
            Ok(car_command_signal.wait().await)
        } else {
            with_timeout(WATCHDOG_TIMEOUT, car_command_signal.wait()).await
        };

        match command_res {
            Ok(CarCommand::Drive(cmd)) => {
                info!(
                    "Car control task: setting speeds left={}, right={}",
                    cmd.left, cmd.right
                );
                if let Err(err) = car.handle_command(cmd) {
                    warn!(
                        "Motor error setting speeds: {:?}",
                        defmt::Debug2Format(&err)
                    );
                }
            }
            Ok(CarCommand::Disconnected) => {
                if let Err(err) = car.handle_disconnect() {
                    warn!(
                        "Motor error during disconnect: {:?}",
                        defmt::Debug2Format(&err)
                    );
                }
            }
            Err(_) => {
                // Watchdog timeout elapsed without receiving a new drive command -> safety halt
                car.handle_watchdog_timeout();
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
