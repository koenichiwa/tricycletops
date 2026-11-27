# Design

## Context

Tricycletops is a polyglot monorepo hosted on GitHub combining:
- `tricycletops-fw`: Embedded Rust (`no_std`, Cortex-M0+, Embassy, RP2040) requiring nightly Rust and the `thumbv6m-none-eabi` compilation target.
- `tricycletops-app`: Android application using Kotlin, Jetpack Compose, Android Gradle Plugin (AGP) 9.2.1, compileSdk 36, and Java 21.
- `mise`: Declarative local toolchain manager and task runner.
- `pre-commit`: Local git pre-commit hook runner.
- `.github/workflows/ci.yml`: Remote GitHub Actions CI workflow.

Currently, remote CI was misconfigured for GitLab. Local pre-commit hooks and CI checks require synchronization, root directory ignore rules require consolidation, and GitHub collaboration templates are absent.

## Goals / Non-Goals

**Goals:**
- Provide full CI validation parity across both platforms on GitHub Actions (firmware formatting, clippy, and host tests; Android ktlint, lint, and unit tests).
- Implement remote build and dependency caching for Cargo (`Swatinem/rust-cache`) and Gradle (`gradle/actions/setup-gradle`).
- Deliver downloadable firmware release artifacts alongside Android APKs from GitHub Actions workflow runs.
- Synchronize pre-commit hooks with CI rules (enforcing ktlint, explicit clippy targets, OpenSpec validation, and security hygiene).
- Expand `mise` task orchestration with granular and composite commands (`test`, `lint`, `check`) and enhanced `doctor` diagnostics.
- Strengthen repository hygiene with robust root `.gitignore` rules, VS Code recommendations, and GitHub issue/pull request templates.

**Non-Goals:**
- Authoring `LICENSE` (E1) or `CONTRIBUTING.md` (E2) per user directive.
- Creating hardware Bill of Materials (BOM) or wiring schematics (F) per user directive.
- Altering firmware actuator kinematics, BLE protocol codecs, or application features.

## Decisions

### 1. CI/CD Architecture & Job Parity (`.github/workflows/ci.yml`)
- **Workflow Triggers**:
  - Run on `push` to `main` and on `pull_request` targeting `main`.
  - Use `paths:` filtering for component jobs to prevent unnecessary rebuilds.
- **Runner Environment**:
  - Run all jobs on `ubuntu-latest` (includes pre-installed Android SDK, CLI tools, and JDK support).
- **Metadata Job (`meta-lint`)**:
  - Steps: `actions/checkout@v4`, `actions/setup-node@v4` with Node 22, and `npx @fission-ai/openspec validate --all`.
  - Paths: `openspec/**`, `.github/workflows/ci.yml`.
- **Android Job (`android`)**:
  - Steps: `actions/checkout@v4`, `actions/setup-java@v4` with Java 21, `gradle/actions/setup-gradle@v3`.
  - Commands: `./gradlew ktlintCheck`, `./gradlew test`, `./gradlew assembleDebug`.
  - Artifact: Upload `tricycletops-app/app/build/outputs/apk/debug/*.apk` via `actions/upload-artifact@v4`.
  - Paths: `tricycletops-app/**`, `.github/workflows/ci.yml`.
- **Firmware Job (`firmware`)**:
  - Steps: `actions/checkout@v4`, `dtolnay/rust-toolchain@nightly` with targets `thumbv6m-none-eabi` and components `rustfmt`, `clippy`.
  - Caching: `Swatinem/rust-cache@v2` scoped to `tricycletops-fw`.
  - Commands: `cargo fmt --all -- --check`, `cargo clippy --target thumbv6m-none-eabi -- -D warnings`, `cargo test --target host-tuple`, `cargo check --target thumbv6m-none-eabi`, `cargo build --release --target thumbv6m-none-eabi`.
  - Artifact: Upload `tricycletops-fw/target/thumbv6m-none-eabi/release/tricycletops-fw` via `actions/upload-artifact@v4`.
  - Paths: `tricycletops-fw/**`, `.github/workflows/ci.yml`.
- **Cleanup**:
  - Remove `.gitlab-ci.yml` and `.gitlab-ci-local/` from `.gitignore`.

### 2. Task Orchestration & Environment Health (`mise.toml`)
- **Doctor Diagnostic Expansion**:
  - Enhance `mise run doctor` to check:
    - Java 21 and Android SDK/ADB presence.
    - Rustc, Cargo, and installed target `thumbv6m-none-eabi` (via `rustup target list --installed`).
    - Flashing tools: `picotool` availability.
    - Development tooling: `pre-commit` and `openspec` CLI availability.
- **Granular Tasks**:
  - Firmware: `fw-fmt` (`cargo fmt`), `fw-clippy` (`cargo clippy --target thumbv6m-none-eabi`).
  - Android: `android-ktlint` (`./gradlew ktlintCheck`), `android-ktlint-format` (`./gradlew ktlintFormat`).
- **Composite Tasks**:
  - `test`: runs `fw-test-host` and `android-test`.
  - `lint`: runs `fw-clippy`, `fw-fmt --check`, `android-lint`, and `android-ktlint`.
  - `check`: runs `lint` and `test` sequentially for full local verification.

### 3. Pre-Commit Hook Governance (`.pre-commit-config.yaml`)
- Add `ktlintCheck` hook for Kotlin files (`entry: bash -c "cd tricycletops-app && ./gradlew ktlintCheck"`, scoped to `^tricycletops-app/`).
- Update `cargo-clippy` hook to explicitly pass `--target thumbv6m-none-eabi` to guarantee embedded architecture analysis.
- Add `openspec validate` hook for files under `openspec/`.
- Add standard hygiene hooks from `pre-commit-hooks`:
  - `check-merge-conflict`: prevents unresolved git conflict markers.
  - `check-added-large-files`: prevents accidental check-in of huge binary files (max 1MB).
  - `detect-private-key`: guards against committing private keys or certificates.

### 4. Repository Cleanliness & IDE Guidance
- **Root `.gitignore`**:
  - Consolidate common rules: root `.idea/`, `.gradle/`, OS files (`.DS_Store`, `Thumbs.db`), local overrides (`.mise.local.toml`, `*.local`), environment variables (`.env`, `.env.*`), and build output catch-alls.
- **VS Code Extension Recommendations (`.vscode/extensions.json`)**:
  - Recommend `rust-lang.rust-analyzer`, `probe-rs.probe-rs-debugger`, `tamasfe.even-better-toml`, `redhat.vscode-yaml`, and `mathiasfrohlich.kotlin`.
- **GitHub Collaboration Templates (`.github/`)**:
  - Pull request template (`.github/pull_request_template.md`) including verification checklist (tests pass, pre-commit executed, OpenSpec updated).
  - Issue templates (`.github/ISSUE_TEMPLATE/bug_report.md` and `feature_request.md`).
  - Remove legacy `.gitlab/` folder.

## Risks / Trade-offs

- **[Risk] Slower pre-commit hook execution if Gradle initializes on every commit**:
  - *Mitigation*: Scope Gradle hooks strictly to file patterns `^tricycletops-app/.*\.kt$` so Gradle does not launch when only firmware, docs, or configs are committed.
- **[Risk] GitHub Actions workflow execution times**:
  - *Mitigation*: Leverage `paths:` filtering so component jobs run only when relevant code changes, and use `Swatinem/rust-cache` and `setup-gradle` cache keys.
