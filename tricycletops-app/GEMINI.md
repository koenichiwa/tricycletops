# Android Application Instructions (`tricycletops-app`)

Kotlin Android Jetpack Compose controller app for Tricycletops.

## Architecture & Conventions

- **Reactive State Pattern**: Use `StateFlow` and `MutableStateFlow` for asynchronous UI events (device discovery, scanning, connection).
- **Declarative UI**: Modern modular Jetpack Compose & Material 3 components. Primary theme is in `com.koenichiwa.tricycletops.ui.theme`.
- **Permissions**: Check and prompt for `BLUETOOTH_SCAN`, `BLUETOOTH_CONNECT`, and `ACCESS_FINE_LOCATION` before scanning. Handle denied states gracefully in UI.
- **Testing**: Maintain unit tests in `app/src/test/java/...` for GATT UUID parsing, peripheral discovery, and protocol message formatting.

## Common Commands

- **Build**: `mise run build` (or `./gradlew assembleDebug`)
- **Unit Tests**: `mise run test` (or `./gradlew test`)
- **Linting & Formatting**: `mise run lint`, `mise run ktlint`, `mise run ktlint-format`
- **Deploy**: `mise run install` (or root `mise run android-install`)
