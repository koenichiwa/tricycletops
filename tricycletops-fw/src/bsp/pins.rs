//! Categorized and strongly typed peripheral mappings for the RP2040 Tricycletops board.

use embassy_rp::peripherals::{
    DMA_CH0, DMA_CH1, PIN_0, PIN_1, PIN_2, PIN_3, PIN_15, PIN_23, PIN_24, PIN_25, PIN_29, PIO0,
    PWM_SLICE0, USB,
};
use embassy_rp::{Peri, Peripherals};

/// Hardware peripherals allocated to the dual motor drive subsystem.
pub struct MotorPins {
    /// PWM slice 0 driving speed outputs on GP0 (Channel A) and GP1 (Channel B).
    pub pwm_slice: Peri<'static, PWM_SLICE0>,
    /// Left motor speed PWM output pin (GP0, PWM_SLICE0 Channel A).
    pub left_speed: Peri<'static, PIN_0>,
    /// Right motor speed PWM output pin (GP1, PWM_SLICE0 Channel B).
    pub right_speed: Peri<'static, PIN_1>,
    /// Left motor direction digital GPIO pin (GP2).
    pub left_direction: Peri<'static, PIN_2>,
    /// Right motor direction digital GPIO pin (GP3).
    pub right_direction: Peri<'static, PIN_3>,
}

/// Hardware peripherals allocated to board status indicators.
pub struct StatusPins {
    /// Active-high status indicator LED pin (GP15).
    pub led: Peri<'static, PIN_15>,
}

/// Hardware peripherals allocated to the CYW43439 Wi-Fi/Bluetooth wireless subsystem.
pub struct WirelessPeripherals {
    /// CYW43 power control GPIO pin (GP23).
    pub pwr: Peri<'static, PIN_23>,
    /// CYW43 SPI data GPIO pin (GP24).
    pub data: Peri<'static, PIN_24>,
    /// CYW43 SPI chip select GPIO pin (GP25).
    pub cs: Peri<'static, PIN_25>,
    /// CYW43 SPI clock GPIO pin (GP29).
    pub clk: Peri<'static, PIN_29>,
    /// Dedicated PIO0 peripheral block for SPI bitbanging.
    pub pio: Peri<'static, PIO0>,
    /// DMA channel 0 for high-speed SPI transactions.
    pub dma_ch0: Peri<'static, DMA_CH0>,
    /// DMA channel 1 for high-speed SPI transactions.
    pub dma_ch1: Peri<'static, DMA_CH1>,
}

/// Root container for all physical RP2040 peripherals utilized by the Tricycletops board.
pub struct BoardPeripherals {
    /// Peripherals for motor PWM and directional control.
    pub motor: MotorPins,
    /// Peripherals for board status indication.
    pub status: StatusPins,
    /// Peripherals for wireless communication via CYW43.
    pub wireless: WirelessPeripherals,
    /// USB hardware controller for CDC-ACM logging.
    pub usb: Peri<'static, USB>,
}

impl BoardPeripherals {
    /// Extract and partition required board peripherals from RP2040 singletons.
    pub fn from_rp2040(p: Peripherals) -> Self {
        Self {
            motor: MotorPins {
                pwm_slice: p.PWM_SLICE0,
                left_speed: p.PIN_0,
                right_speed: p.PIN_1,
                left_direction: p.PIN_2,
                right_direction: p.PIN_3,
            },
            status: StatusPins { led: p.PIN_15 },
            wireless: WirelessPeripherals {
                pwr: p.PIN_23,
                data: p.PIN_24,
                cs: p.PIN_25,
                clk: p.PIN_29,
                pio: p.PIO0,
                dma_ch0: p.DMA_CH0,
                dma_ch1: p.DMA_CH1,
            },
            usb: p.USB,
        }
    }
}

pub mod motor {
    /// Left motor speed PWM output pin (GP0, PWM_SLICE0 Channel A).
    pub const LEFT_SPEED_PWM_PIN: u8 = 0;

    /// Right motor speed PWM output pin (GP1, PWM_SLICE0 Channel B).
    pub const RIGHT_SPEED_PWM_PIN: u8 = 1;

    /// Left motor direction digital GPIO pin (GP2).
    pub const LEFT_DIRECTION_PIN: u8 = 2;

    /// Right motor direction digital GPIO pin (GP3).
    pub const RIGHT_DIRECTION_PIN: u8 = 3;
}

pub mod status {
    /// Active-high status indicator LED pin (GP15).
    pub const STATUS_LED_PIN: u8 = 15;
}

pub mod wireless {
    /// CYW43 Wi-Fi/Bluetooth chip power enable pin (GP23).
    pub const CYW43_PWR_PIN: u8 = 23;

    /// CYW43 SPI data input/output pin (GP24).
    pub const CYW43_DATA_PIN: u8 = 24;

    /// CYW43 SPI chip select pin (GP25).
    pub const CYW43_CS_PIN: u8 = 25;

    /// CYW43 SPI clock pin (GP29).
    pub const CYW43_CLK_PIN: u8 = 29;
}
