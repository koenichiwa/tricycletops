# Tricycletops AI Instructions (`GEMINI.md`)

## 🦖 Overview & Structure

* **System**: 3-wheeled differential drive robotic car controlled over BLE.
* **`tricycletops-fw/`**: Async bare-metal (`no_std`) Rust on RP2040 (Raspberry Pi Pico W) with Embassy and `trouble-host`.
* **`tricycletops-app/`**: Kotlin Android Jetpack Compose remote controller.
* **`openspec/`**: Authoritative OpenSpec protocol and behavioral specifications.
* **Dynamic File Discovery**: Do not rely on static file trees. Use `glob` and `grep_search` to discover files dynamically across modules.

---

## 📡 BLE Control Specification

> 📖 **Authoritative Specification**: [`openspec/specs/remote-car-control/spec.md`](openspec/specs/remote-car-control/spec.md) is the single definitive source of truth for BLE protocols, packet codecs, differential drive kinematics, deadband handling, throttling and keep-alive (25Hz), and safety behaviors. The tables below serve only as a concise lookup reference.

The firmware implements a GATT peripheral advertising the local name `Tricycletops` with a specific control service.

* **Device Advertisement Name**: `Tricycletops` (case-insensitive checks are recommended)
* **GATT Service UUID**: `fff0` (Full 128-bit: `0000fff0-0000-1000-8000-00805f9b34fb`)
* **Drive Characteristic UUID**: `fff1` (Read / Write, 8-byte payload)
* **Duty Limits Characteristic UUID**: `fff2` (Read, 8-byte payload)

### 🏎️ Drive Command Payload (8 Bytes - Characteristic `fff1`)

The characteristic `fff1` expects a write containing **two 32-bit signed integers (`i32`) in little-endian format**:

| Byte Offset | Data Type | Value Range | Description |
|:---|:---|:---|:---|
| **0 to 3** | `i32` (LE) | `-Left Max Duty` to `Left Max Duty` | **Left Motor Speed** (Positive = Forward, Negative = Reverse, `0` = Stop) |
| **4 to 7** | `i32` (LE) | `-Right Max Duty` to `Right Max Duty` | **Right Motor Speed** (Positive = Forward, Negative = Reverse, `0` = Stop) |

### 📊 Duty Limits Payload (8 Bytes - Characteristic `fff2`)

The characteristic `fff2` exposes the minimum (deadband) and maximum PWM duty cycle limits configured on the microcontroller. It contains **four 16-bit unsigned integers (`u16`) in little-endian format**:

| Byte Offset | Data Type | Description |
|:---|:---|:---|
| **0 to 1** | `u16` (LE) | **Left Motor Minimum Duty Cycle Limit** |
| **2 to 3** | `u16` (LE) | **Left Motor Maximum Duty Cycle Limit** |
| **4 to 5** | `u16` (LE) | **Right Motor Minimum Duty Cycle Limit** |
| **6 to 7** | `u16` (LE) | **Right Motor Maximum Duty Cycle Limit** |

---

## 🛠️ Building, Running, and Testing Commands

### 🔌 Firmware (`tricycletops-fw`)

Firmware commands can be run from the repository root using `mise` monorepo target notation:

* **Host Unit Tests**:
  ```bash
  mise run //tricycletops-fw:test-host
  ```
* **Syntax & Type Check**:
  ```bash
  mise run //tricycletops-fw:check
  ```
* **Build (Target Compilation)**:
  ```bash
  mise run //tricycletops-fw:build
  ```
  *Note: Compiling downloads the CYW43 Wi-Fi/Bluetooth binaries via `build.rs` into `target/cyw43-firmware/`.*
* **Flash & Run (via USB / picotool)**:
  ```bash
  mise run fw-flash
  ```
  *Note: The runner command is defined in `.cargo/config.toml`. Ensure the Pico W is in BOOTSEL mode (hold button while plugging in USB).*
* **Debugging & Log Stream**:
  The firmware streams binary `defmt` frames over USB CDC-ACM serial (`/dev/ttyACM0`) via an in-tree `defmt` USB transport. Decode live logs using `defmt-print`:
  ```bash
  defmt-print -e target/thumbv6m-none-eabi/release/tricycletops-fw serial --path /dev/ttyACM0 --dtr
  ```
  *(Note: For debug profile builds, replace `release` with `debug`. On macOS, replace `/dev/ttyACM0` with `/dev/tty.usbmodem*`.)*

### 📱 Android Application (`tricycletops-app`)

Android app commands can be run from the repository root via `mise`:

* **Compile & Build Debug APK**:
  ```bash
  mise run //tricycletops-app:build
  ```
* **Run Local Unit Tests**:
  ```bash
  mise run //tricycletops-app:test
  ```
* **Lint & Code Style Checks**:
  ```bash
  mise run //tricycletops-app:lint
  mise run //tricycletops-app:ktlint
  ```
* **Auto-format Kotlin Code (ktlint)**:
  ```bash
  mise run //tricycletops-app:ktlint-format
  ```
* **Deploy to Connected Device / Emulator**:
  ```bash
  mise run android-install
  ```
  *(or `mise run //tricycletops-app:install`). Requires an active adb device or emulator.*

### 🧹 Workspace Validation & Linters

Execute these composite checks from the repository root before finalizing any changes to ensure all tests and linters pass:

* **Run Full Validation Suite (Lint + Tests)**:
  ```bash
  mise run check
  ```
* **Run All Tests (Firmware Host & Android Unit Tests)**:
  ```bash
  mise run test
  ```
* **Run All Linters (Clippy, Fmt Check, Android Lint, Ktlint Check)**:
  ```bash
  mise run lint
  ```
* **Format Code Automatically**:
  - **Firmware**: `mise run //tricycletops-fw:fmt`
  - **Android App**: `mise run //tricycletops-app:ktlint-format`
* **Run Pre-Commit Hooks**:
  ```bash
  pre-commit run --all-files
  ```

---

## 📐 Development Conventions & Guidelines

### 🦀 Firmware (Rust)

1. **Embedded Constraints (`no_std`)**:
   - The target environment is strictly `#![no_std]` and `#![no_main]`. Dynamic memory allocation (`alloc`) is **disabled**; all resources must be statically allocated. Use `StaticCell` for dynamic structures that require `'static` lifetimes.
2. **Dual Library/Binary Architecture & Host Testing**:
   - `host-tuple` is a `rustc` keyword that resolves to the target that the host runs.
   - `src/lib.rs` exports decoupled modules (`protocol`, `car_control`, `motor_control`, `indicator`) with target-gated Cortex-M dependencies, enabling fast host-based unit tests (`mise run //tricycletops-fw:test-host`) without requiring target hardware.
   - `src/board.rs` encapsulates RP2040 GPIO pins, PWM slices, DMA channels, and CYW43 wireless initialization into a dedicated Board Support Package (BSP).
3. **Autonomous Command Watchdog & Disconnection Failsafe**:
   - `CarControl::run` enforces an autonomous 500ms watchdog timeout (`embassy_time::with_timeout`). If no drive command is received within 500ms, or when a GATT disconnection occurs, motors are immediately halted to prevent runaway vehicle behavior.
4. **Resilient Motor Control Loop**:
   - Actuator driver errors (`PwmError`) are safely caught in `CarControl::run`, motor duty cycles are zeroed, and the task continues listening for subsequent commands without terminating.
5. **Asynchronous Execution (Embassy)**:
   - Always prefer asynchronous execution over busy-waiting loops.
   - Use `embassy_time::Timer` for delays (`Timer::after_secs(1).await` or `Timer::after_millis(x).await`).
6. **Hardware & PWM Drivers**:
   - Motor speed actuation is consolidated onto a single shared RP2040 hardware PWM slice (`PWM_SLICE0`): Left Motor Speed is driven by Channel A (GP0) and Right Motor Speed by Channel B (GP1). Motor directions are controlled via dedicated GPIO outputs: GP2 (Left Direction) and GP3 (Right Direction).
   - Low-level actuation uses raw `u16` duty cycles and an explicit `Direction` enum (`Forward`, `Reverse`) in `MotorControl`, mapping forward motion to direction pin LOW and reverse to HIGH with inverted duty (`max_duty - duty`).
   - `CarControl` decomposes incoming signed `i32` commands from characteristic `fff1` into `(duty: u16, direction: Direction)` tuples via `split_speed()`.
   - Ensure fully-off state is explicitly set via `set_duty_cycle_fully_off()` (or `stop()`) to prevent motor creep.
7. **Diagnostic Logging**:
   - Never print to `stdout`/`stderr` using standard macros. Always use `defmt::info!`, `defmt::debug!`, `defmt::warn!`, or `defmt::error!`. Wrap non-`Format` types with `defmt::Debug2Format(&val)`.
   - Diagnostic logs are transported via USB CDC-ACM in binary `defmt` format and decoded on the host using `defmt-print` (`defmt-print -e target/thumbv6m-none-eabi/release/tricycletops-fw serial --path /dev/ttyACM0 --dtr`).
8. **Status Indication & BLE Handling**:
   - The BLE peripheral runs via `trouble-host` stack inside `ble_peripheral::run()`.
   - `indicator::indicator_task` drives the onboard status LED (PIN_15) based on `IndicatorState` signals:
     - `Advertising`: 1Hz blinking (500ms on / 500ms off).
     - `Connected`: Solid ON when actively connected and controlled.
     - `Failsafe`: Rapid flash at 5Hz (100ms on / 100ms off) on 500ms command timeout or motor actuator error.
     - `Disconnection`: Transitions back to the 1Hz advertising pattern immediately, disarming the command watchdog.

### 🤖 Android Application (Kotlin)

1. **Reactive State Pattern**:
   - Use Kotlin `StateFlow` and `MutableStateFlow` to manage and expose asynchronous events (like device discovery, scanning state, and connection status) to the UI.
2. **Modern Declarative UI (Jetpack Compose & Material 3)**:
   - Keep screens highly modular and use standard Compose components.
   - The primary UI theme is defined in `com.koenichiwa.tricycletops.ui.theme`.
3. **Runtime Permissions**:
   - Always prompt and check for necessary permissions (`BLUETOOTH_SCAN`, `BLUETOOTH_CONNECT`, `ACCESS_FINE_LOCATION`) before starting a scan. Ensure UI states handle denied permissions gracefully.
4. **Testing Standards**:
   - Keep local unit tests up-to-date inside `app/src/test/java/...` to verify service UUID parsing, peripheral name matching, and protocol message formatting.
