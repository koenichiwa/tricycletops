#![no_std]
#![no_main]

use defmt::info;
use embassy_executor::Spawner;
use embassy_sync::blocking_mutex::raw::ThreadModeRawMutex;
use embassy_sync::signal::Signal;
use panic_probe as _;

use tricycletops_fw::bsp::Board;
use tricycletops_fw::domain::car::CarControl;
use tricycletops_fw::domain::protocol::DriveCommand;
use tricycletops_fw::services::ble;
use tricycletops_fw::services::car::car_control_task;
use tricycletops_fw::services::indicator::{self, IndicatorState};
use tricycletops_fw::services::usb_logger;

// Signals
static DRIVE_COMMAND_SIGNAL: Signal<ThreadModeRawMutex, DriveCommand> = Signal::new();
static INDICATOR_SIGNAL: Signal<ThreadModeRawMutex, IndicatorState> = Signal::new();

#[embassy_executor::main]
async fn main(spawner: Spawner) {
    let board = Board::init();

    spawner.spawn(usb_logger::logger_task(board.usb_driver).unwrap());
    info!("Board initialized, USB logging active");

    let ble_controller = ble::init(spawner, board.cyw43_pwr, board.cyw43_spi).await;
    info!("CYW43 and BLE controller initialized");

    spawner.spawn(indicator::indicator_task(board.led_pin, &INDICATOR_SIGNAL).unwrap());

    let car = CarControl::new(board.left_motor, board.right_motor);
    let duty_limits = car.duty_limits();
    spawner.spawn(car_control_task(car, &DRIVE_COMMAND_SIGNAL).unwrap());

    info!("Running BLE peripheral...");
    ble::run(
        ble_controller,
        &DRIVE_COMMAND_SIGNAL,
        &INDICATOR_SIGNAL,
        duty_limits,
    )
    .await;
}
