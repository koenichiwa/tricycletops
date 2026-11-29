# Tricycletops 🦖

Tricycletops is a Bluetooth Low Energy (BLE) controlled robotics/car platform consisting of:
1. **`tricycletops-fw`**: An asynchronous, `no_std` Rust firmware for the **RP2040** (configured for Raspberry Pi Pico W) driving a dual-motor differential drive system via PWM.
2. **`tricycletops-app`**: A Kotlin Jetpack Compose Android app acting as a BLE remote control to command the robotic car's speed and direction.

---

## Repository Structure

```
tricycletops/
├── tricycletops-fw/          # Async Rust Firmware (Embassy & trouble-host)
├── tricycletops-app/         # Kotlin Android Application (Jetpack Compose)
└── openspec/                 # OpenSpec specifications and documentation workflows
```

---

## System Prerequisites & Tools Installation

### 1. Task Runner & Environment (`mise`)

This project uses [mise](https://mise.jdx.dev/) as a task runner and environment manager. `mise` automatically handles the installation of the tools used in this project.
```sh
# Installation
curl -fsSL https://mise.run | sh

# Quick setup for zsh
zshrc="${ZDOTDIR:-$HOME}/.zshrc"
activation='eval "$(mise activate zsh)"'
mkdir -p "$(dirname "$zshrc")"

grep -qxF "$activation" "$zshrc" 2>/dev/null || printf '%s\n' "$activation" >> "$zshrc"
```

### 2. Firmware Flashing Tools (RP2040)

To compile and flash Rust firmware to the RP2040 micro-controller, install the following:

*   **Picotool**: Required to flash the RP2040 board over a USB cable without a debugger. Follow the [Raspberry Pi Picotool Installation Guide](https://github.com/raspberrypi/picotool) to compile or install it on your OS.
*   **Probe-rs (Optional)**: If you use a physical SWD debug probe (like another Pico running Picoprobe), install [probe-rs](https://probe.rs/) to flash and debug in real-time.

### 3. Android App Tooling (`tricycletops-app`)

*   **Android Studio**: Install the official IDE from [Android Studio Download](https://developer.android.com/studio).

---

## 🚀 Getting Started

### 🛠️ Setting up and Running the Firmware

Run these commands from the repository root:

1.  **Verify compilation**:
    Run a fast syntax and type check on the project:
    ```bash
    mise run //tricycletops-fw:check
    # OR (inside tricycletops-fw/)
    cargo check --target thumbv6m-none-eabi
    ```
2.  **Run host unit tests**:
    Execute fast unit tests on your host machine without physical hardware:
    ```bash
    mise run //tricycletops-fw:test-host
    # OR (inside tricycletops-fw/)
    cargo test --target host-tuple
    ```
3.  **Build the binary**:
    Compile the release-optimized binary:
    ```bash
    mise run //tricycletops-fw:build
    # OR (inside tricycletops-fw/)
    cargo build --release --target thumbv6m-none-eabi
    ```
    *Note: The compilation automatically downloads the necessary Cyw43 Wi-Fi/Bluetooth firmware binaries into `target/cyw43-firmware/` via `build.rs`.*
4.  **Flash the RP2040 / Pi Pico W**:
    *   **Using Picotool (Recommended)**: Put your Pico W into BOOTSEL mode by holding the `BOOTSEL` button while plugging in the USB cable. Then run:
        ```bash
        mise run fw-flash
        # OR
        mise run //tricycletops-fw:flash
        # OR (inside tricycletops-fw/)
        cargo run
        ```
        You need picotool installed for this. See https://github.com/raspberrypi/picotool
        This invokes `picotool load -u -v -x -t elf` as defined in `.cargo/config.toml` to load and automatically start the program.
    *   **Using Probe-rs (Debugger)**: Edit `.cargo/config.toml` to swap the runner to `probe-rs run --chip RP2040` and execute `mise run fw-flash`.

---

### 📱 Setting up and Running the Android App

Run these commands from the repository root:

1.  **Compile and build the Debug APK**:
    Use the Gradle wrapper to build the package:
    ```bash
    mise run //tricycletops-app:build
    # OR (inside tricycletops-app/)
    ./gradlew assembleDebug
    ```
2.  **Run tests**:
    Validate build sanity by executing the unit tests:
    ```bash
    mise run //tricycletops-app:test
    # OR (inside tricycletops-app/)
    ./gradlew test
    ```
3.  **Install on a Device/Emulator**:
    - **Via CLI**: Run `mise run android-install` (or `mise run //tricycletops-app:install`) to deploy the app via USB.
    - **Via Android Studio**:
      - Open the `tricycletops-app` folder inside **Android Studio**.
      - Connect your Android phone via USB with **Developer Options & USB Debugging** enabled, or start an Android Virtual Device (AVD) emulator.
      - Click the green **Run 'app'** button (or press `Shift + F10`) in Android Studio to build, deploy, and launch the application.

---

### 🧪 Workspace Validation & Testing

Run composite tasks from the repository root to validate the full monorepo:

*   **Run All Tests (Firmware Host & Android Unit Tests)**:
    ```bash
    mise run test
    ```
*   **Run All Linters & Formatters**:
    ```bash
    mise run lint
    ```
*   **Run Full Verification Suite (Lint + Tests)**:
    ```bash
    mise run check
    ```

---

## 📡 Control Protocol (BLE Spec)

When the firmware boots, the Raspberry Pi Pico W acts as a Bluetooth Low Energy (BLE) peripheral:

*   **Advertised Name**: `Tricycletops` (case-insensitive checks recommended)
*   **GATT Service UUID**: `fff0` (`0000fff0-0000-1000-8000-00805f9b34fb`)
*   **Drive Characteristic UUID**: `fff1` (`0000fff1-0000-1000-8000-00805f9b34fb`, Read / Write, 8-byte payload)
*   **Duty Limits Characteristic UUID**: `fff2` (`0000fff2-0000-1000-8000-00805f9b34fb`, Read, 8-byte payload)

> 📖 **Authoritative Specification**: The single source of truth for BLE protocols, packet codecs, differential drive kinematics, deadband handling, throttling and keep-alive (25Hz), and safety failsafes is defined in [`openspec/specs/remote-car-control/spec.md`](openspec/specs/remote-car-control/spec.md).

### Drive Command Payload (8 Bytes - Characteristic `fff1`)

To steer and move the Tricycletops car, write an 8-byte payload to characteristic `fff1` containing **two 32-bit signed integers (`i32`) in little-endian format**:

| Byte Offset | Data Type | Value Range | Description |
|---|---|---|---|
| **0 to 3** | `i32` (LE) | `-Left Max Duty` to `Left Max Duty` | **Left Motor Speed** (Positive = Forward, Negative = Reverse, `0` = Stop) |
| **4 to 7** | `i32` (LE) | `-Right Max Duty` to `Right Max Duty` | **Right Motor Speed** (Positive = Forward, Negative = Reverse, `0` = Stop) |

### Duty Limits Payload (8 Bytes - Characteristic `fff2`)

Characteristic `fff2` exposes the minimum (deadband) and maximum PWM duty cycle limits configured on the microcontroller. Central clients read this 8-byte payload containing **four 16-bit unsigned integers (`u16`) in little-endian format**:

| Byte Offset | Data Type | Description |
|---|---|---|
| **0 to 1** | `u16` (LE) | **Left Motor Minimum Duty Cycle Limit** |
| **2 to 3** | `u16` (LE) | **Left Motor Maximum Duty Cycle Limit** |
| **4 to 5** | `u16` (LE) | **Right Motor Minimum Duty Cycle Limit** |
| **6 to 7** | `u16` (LE) | **Right Motor Maximum Duty Cycle Limit** |

---

## 🛠️ Diagnostics & Logs

The firmware outputs real-time `defmt` diagnostic logs over USB CDC-ACM serial (virtual COM port `/dev/ttyACM0`) using an in-tree USB transport, unifying application, BLE host (`trouble-host`), Wi-Fi/Bluetooth driver (`cyw43`), and panic traces under a single high-efficiency binary protocol.

*   **Streaming Live Logs over USB Serial**:
    Connect the Pico W to your development machine with a USB cable and decode live logs using `defmt-print`:
    ```bash
    defmt-print -e target/thumbv6m-none-eabi/release/tricycletops-fw serial --path /dev/ttyACM0 --dtr
    ```
    *(Note: For debug profile builds, replace `release` with `debug`. On macOS, replace `/dev/ttyACM0` with `/dev/tty.usbmodem*`.)*
*   **SWD Debugger (Optional)**: If using `probe-rs`, logs will stream directly to your terminal.
*   **Onboard Status LED**:
    The onboard LED on the Raspberry Pi Pico W indicates peripheral operational state:
    - **Advertising**: 1Hz blinking (500ms ON / 500ms OFF).
    - **Connected**: Solid ON when actively connected and controlled.
    - **Failsafe**: 5Hz rapid blinking (100ms ON / 100ms OFF) if the 500ms command watchdog times out or a motor actuator error occurs.

---

## 🔌 Hardware Pinout & Wiring

The Tricycletops robotic car connects a Raspberry Pi Pico W to a dual-channel DC motor driver:

| Pico W Header Pin | GPIO | Function | Connection |
|---|---|---|---|
| **Pin 1** | GP0 | `PWM_SLICE0` Channel A | Left Motor Speed (PWM) |
| **Pin 2** | GP1 | `PWM_SLICE0` Channel B | Right Motor Speed (PWM) |
| **Pin 3** | GND | Common Ground | Motor Driver Logic GND |
| **Pin 4** | GP2 | GPIO Output | Left Motor Direction (DIR) |
| **Pin 5** | GP3 | GPIO Output | Right Motor Direction (DIR) |
| **Pin 20** | GP15 | GPIO Output | Onboard Status Indicator LED |
