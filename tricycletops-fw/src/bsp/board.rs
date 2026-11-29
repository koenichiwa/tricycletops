use cyw43::Cyw43439;
use cyw43_pio::PioSpi;
use embassy_rp::gpio::{Level, Output};
use embassy_rp::peripherals::{DMA_CH0, DMA_CH1, PIO0, USB};
use embassy_rp::pio::{InterruptHandler as PioInterruptHandler, Pio};
use embassy_rp::pwm::{Config as PwmConfig, Pwm};
use embassy_rp::usb::InterruptHandler as UsbInterruptHandler;
use embassy_rp::{
    bind_interrupts, dma::Channel as DmaChannel, dma::InterruptHandler as DmaInterruptHandler,
};

use crate::bsp::motor_driver::MotorControl;
use crate::bsp::pins::{BoardPeripherals, motor, status, wireless};

bind_interrupts!(struct Irqs {
    PIO0_IRQ_0 => PioInterruptHandler<PIO0>;
    DMA_IRQ_0 => DmaInterruptHandler<DMA_CH0>, DmaInterruptHandler<DMA_CH1>;
    USBCTRL_IRQ => UsbInterruptHandler<USB>;
});

pub type Cyw43Spi = PioSpi<'static, PIO0, 0>;
pub type Cyw43Runner = cyw43::Runner<'static, cyw43::SpiBus<Output<'static>, Cyw43Spi>, Cyw43439>;
pub type UsbDriver = embassy_rp::usb::Driver<'static, USB>;

pub struct Board {
    pub left_motor: MotorControl<'static>,
    pub right_motor: MotorControl<'static>,
    pub led_pin: Output<'static>,
    pub cyw43_pwr: Output<'static>,
    pub cyw43_spi: Cyw43Spi,
    pub usb_driver: UsbDriver,
}

impl Board {
    pub fn init() -> Self {
        let p = embassy_rp::init(embassy_rp::config::Config::default());
        let bp = BoardPeripherals::from_rp2040(p);

        // Status LED on STATUS_LED_PIN (GP15)
        const _: () = assert!(status::STATUS_LED_PIN == 15);
        let led_pin = Output::new(bp.status.led, Level::High);

        // Motor drivers:
        // Left: Speed on LEFT_SPEED_PWM_PIN (GP0, PWM 0A), Direction on LEFT_DIRECTION_PIN (GP2)
        // Right: Speed on RIGHT_SPEED_PWM_PIN (GP1, PWM 0B), Direction on RIGHT_DIRECTION_PIN (GP3)
        const _: () = assert!(motor::LEFT_SPEED_PWM_PIN == 0);
        const _: () = assert!(motor::RIGHT_SPEED_PWM_PIN == 1);
        const _: () = assert!(motor::LEFT_DIRECTION_PIN == 2);
        const _: () = assert!(motor::RIGHT_DIRECTION_PIN == 3);

        let pwm_config = PwmConfig::default();
        let pwm = Pwm::new_output_ab(
            bp.motor.pwm_slice,
            bp.motor.left_speed,
            bp.motor.right_speed,
            pwm_config,
        );
        let (Some(left_speed), Some(right_speed)) = pwm.split() else {
            unreachable!("Both pins A and B were provided to new_output_ab");
        };
        let left_dir = Output::new(bp.motor.left_direction, Level::Low);
        let left_motor = MotorControl::new(left_speed, left_dir);

        let right_dir = Output::new(bp.motor.right_direction, Level::Low);
        let right_motor = MotorControl::new(right_speed, right_dir);

        // CYW43 Wi-Fi / Bluetooth pins and SPI bus:
        // Power on CYW43_PWR_PIN (GP23)
        // Data on CYW43_DATA_PIN (GP24)
        // Chip Select on CYW43_CS_PIN (GP25)
        // Clock on CYW43_CLK_PIN (GP29)
        const _: () = assert!(wireless::CYW43_PWR_PIN == 23);
        const _: () = assert!(wireless::CYW43_DATA_PIN == 24);
        const _: () = assert!(wireless::CYW43_CS_PIN == 25);
        const _: () = assert!(wireless::CYW43_CLK_PIN == 29);

        let cyw43_pwr = Output::new(bp.wireless.pwr, Level::Low);
        let cs = Output::new(bp.wireless.cs, Level::High);
        let mut pio = Pio::new(bp.wireless.pio, Irqs);
        let cyw43_spi = PioSpi::new(
            &mut pio.common,
            pio.sm0,
            cyw43_pio::DEFAULT_CLOCK_DIVIDER,
            pio.irq0,
            cs,
            bp.wireless.data,
            bp.wireless.clk,
            DmaChannel::new(bp.wireless.dma_ch0, Irqs),
            DmaChannel::new(bp.wireless.dma_ch1, Irqs),
        );

        let usb_driver = UsbDriver::new(bp.usb, Irqs);

        Self {
            left_motor,
            right_motor,
            led_pin,
            cyw43_pwr,
            cyw43_spi,
            usb_driver,
        }
    }
}
