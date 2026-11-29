# Tricycletops AI Instructions (`GEMINI.md`)

## 🦖 System Overview

3-wheeled differential drive robotic car controlled over BLE.

- **Firmware**: [`tricycletops-fw/GEMINI.md`](tricycletops-fw/GEMINI.md) — Bare-metal async Rust (`no_std`) on RP2040 (Raspberry Pi Pico W) with Embassy and `trouble-host`.
- **Android App**: [`tricycletops-app/GEMINI.md`](tricycletops-app/GEMINI.md) — Kotlin Jetpack Compose BLE remote controller.
- **Authoritative Specifications**: Refer to [`openspec/specs/remote-car-control/spec.md`](openspec/specs/remote-car-control/spec.md) and [`openspec/specs/ble-device-discovery/spec.md`](openspec/specs/ble-device-discovery/spec.md) for definitive BLE service/characteristic UUIDs, packet codecs (i32 speed pairs, u16 duty limits), keep-alive timing (25Hz), and safety kinematics.
- **Dynamic File Discovery**: Use `glob` and `grep_search` to discover files dynamically across modules rather than relying on static trees.

---

## 🛠️ Root Validation & Workflow Commands

Run all checks and tests from the repository root using `mise`:

- **Full Validation (Lint + Test)**:
  ```bash
  mise run check
  ```
- **Run All Tests**:
  ```bash
  mise run test
  ```
- **Run All Linters**:
  ```bash
  mise run lint
  ```
- **Format Code**:
  - Firmware: `mise run //tricycletops-fw:fmt`
  - Android App: `mise run //tricycletops-app:ktlint-format`
- **Pre-Commit Checks**:
  Are done automatically before commits. If absolutely necessary, run:
  ```bash
  pre-commit run --all-files
  ```
