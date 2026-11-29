//! Categorized GPIO pin assignments for the RP2040 Tricycletops board.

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
