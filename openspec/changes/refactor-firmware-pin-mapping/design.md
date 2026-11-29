# Design

## Context

In `tricycletops-fw`, MCU peripherals and GPIO pins are managed through `embassy-rp`. Embassy represents each hardware peripheral singleton as a zero-sized type (e.g. `embassy_rp::peripherals::PIN_0`, `PWM_SLICE0`) wrapped in `Peri<'static, T>`. Drivers such as `Pwm::new_output_ab` and `PioSpi::new` rely on static trait implementations (`ChannelAPin<T>`, `ChannelBPin<T>`, `PioPin`) to verify hardware correctness at compile time.

Currently, `src/bsp/pins.rs` defines pin numbers as integer constants (`u8`), while `src/bsp/board.rs` hardcodes peripheral singletons and asserts numerical equality at compile time (`assert!(status::STATUS_LED_PIN == 15)`). See `proposal.md` for the motivation to eliminate this pattern.

## Goals / Non-Goals

**Goals:**
- Eliminate all 8 compile-time assertions in `src/bsp/board.rs`.
- Centralize all physical RP2040 GPIO assignments and coupled hardware blocks in `src/bsp/pins.rs`.
- Provide a clean, strongly typed `BoardPeripherals` struct consumed by `Board::init()`.
- Bind tightly coupled hardware peripherals (such as `PWM_SLICE0` with GP0 and GP1) into cohesive subsystem structures.

**Non-Goals:**
- Modifying physical pin assignments on the robot car.
- Refactoring `MotorControl` driver internals or domain kinematics.
- Altering external task APIs or signatures in `src/main.rs`.

## Decisions

### 1. Unified Subsystem Peripherals (`BoardPeripherals`)
Instead of dead integer constants or a flat pin list, `src/bsp/pins.rs` defines semantic structs representing the hardware resources needed by each subsystem:

```rust
pub struct MotorPins {
    pub pwm_slice: Peri<'static, PWM_SLICE0>,
    pub left_speed: Peri<'static, PIN_0>,
    pub right_speed: Peri<'static, PIN_1>,
    pub left_direction: Peri<'static, PIN_2>,
    pub right_direction: Peri<'static, PIN_3>,
}

pub struct StatusPins {
    pub led: Peri<'static, PIN_15>,
}

pub struct WirelessPeripherals {
    pub pwr: Peri<'static, PIN_23>,
    pub data: Peri<'static, PIN_24>,
    pub cs: Peri<'static, PIN_25>,
    pub clk: Peri<'static, PIN_29>,
    pub pio: Peri<'static, PIO0>,
    pub dma_ch0: Peri<'static, DMA_CH0>,
    pub dma_ch1: Peri<'static, DMA_CH1>,
}

pub struct BoardPeripherals {
    pub motor: MotorPins,
    pub status: StatusPins,
    pub wireless: WirelessPeripherals,
    pub usb: Peri<'static, USB>,
}
```

*Rationale:*
- **Silicon coupling**: On the RP2040, GP0 and GP1 are physically hardwired to `PWM_SLICE0` Channels A and B. Coupling `pwm_slice` with `left_speed` and `right_speed` ensures that reassigning speed pins requires updating the PWM slice in the same struct definition.
- **Subsystem boundary**: Grouping by subsystem aligns with the driver initialization sequence in `board.rs`.

*Alternatives Considered:*
- *Flat `BoardPins` struct*: Loses subsystem cohesion and leaves non-pin peripherals (`PWM_SLICE0`, `PIO0`, etc.) hanging in `board.rs`.
- *Split `BoardPins` + `BoardHardware`*: Divorces `PWM_SLICE0` from the speed pins even though they are inseparable at the type level.

### 2. Single-Step Peripheral Extraction via `from_rp2040`
`BoardPeripherals` provides a constructor:
```rust
impl BoardPeripherals {
    pub fn from_rp2040(p: embassy_rp::Peripherals) -> Self
}
```

*Rationale:*
`embassy_rp::Peripherals` is an owned struct without a `Drop` implementation. Taking it by value allows destructuring and moving the required peripherals into `BoardPeripherals` in safe Rust without macros or `unsafe`. Unused MCU peripherals (unused GPIOs, SPI/UART controllers) are safely discarded.

*Alternatives Considered:*
- *Macro extraction (`take_pins!(p)`)*: Avoids taking `p` by value, but introduces macro syntax where standard struct instantiation is more transparent.
- *Borrowing `&mut Peripherals`*: `Peri<'static, T>` cannot be moved out of a mutable reference.

### 3. Board Initialization Flow in `board.rs`
`Board::init()` simplifies to:
1. `let p = embassy_rp::init(embassy_rp::config::Config::default());`
2. `let bp = BoardPeripherals::from_rp2040(p);`
3. Direct instantiation of `Output`, `Pwm::new_output_ab`, `PioSpi`, and `UsbDriver` from `bp.status`, `bp.motor`, `bp.wireless`, and `bp.usb`.
4. Zero assertions.

## Risks / Trade-offs

- **[Unused Peripherals Consumed]** → Passing `embassy_rp::Peripherals` by value consumes all RP2040 singletons.
  - *Mitigation*: `BoardPeripherals` captures all peripherals currently utilized by `Board`. If future peripherals are needed (e.g. I2C sensors), fields can be added to `BoardPeripherals`.
- **[Host Test Portability]** → `bsp/pins.rs` uses ARM-specific Embassy singletons (`Peri<'static, PIN_x>`).
  - *Mitigation*: The entire `bsp` module is target-gated (`#[cfg(all(target_arch = "arm", target_os = "none"))]`). Host unit tests in `src/domain` and `src/services` remain unaffected and run on the host tuple.
