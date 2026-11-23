# Design

## Context

Tricycletops is a polyglot monorepo combining:
- `tricycletops-fw`: Embedded Rust (`no_std`, Cortex-M0+, Embassy, RP2040) requiring nightly Rust and the `thumbv6m-none-eabi` compilation target.
- `tricycletops-app`: Android application using Kotlin, Jetpack Compose, Android Gradle Plugin (AGP) 9.2.1, compileSdk 36, and Java 21.
- `mise`: Declarative local toolchain manager and task runner.
- `pre-commit`: Local git pre-commit hook runner.
- `.gitlab-ci.yml`: Remote CI pipeline.

Currently, CI runs only a minimal subset of checks (no firmware tests, no clippy, no ktlint, no caching). Local pre-commit hooks and CI pipelines are desynchronized. Root directory ignore rules are sparse, and GitLab collaboration templates are absent.

## Goals / Non-Goals

**Goals:**
- Provide full CI validation parity across both platforms (firmware formatting, clippy, and host tests; Android lint, ktlint, and unit tests).
- Implement remote build and dependency caching for Cargo and Gradle.
- Deliver downloadable firmware release artifacts alongside Android APKs from CI pipelines.
- Synchronize pre-commit hooks with CI rules (enforcing ktlint, explicit clippy targets, OpenSpec validation, and security hygiene).
- Expand `mise` task orchestration with granular and composite commands (`test`, `lint`, `check`) and enhanced `doctor` diagnostics.
- Strengthen repository hygiene with robust root `.gitignore` rules, VS Code recommendations, and GitLab issue/merge request templates.

**Non-Goals:**
- Authoring `LICENSE` (E1) or `CONTRIBUTING.md` (E2) per user directive.
- Creating hardware Bill of Materials (BOM) or wiring schematics (F) per user directive.
- Altering firmware actuator kinematics, BLE protocol codecs, or application features.

## Decisions

### 1. CI/CD Architecture & Stage Parity (`.gitlab-ci.yml`)
- **Firmware Pipeline**:
  - Add `fw-lint` job to the `lint` stage executing `cargo fmt --all -- --check` and `cargo clippy --target thumbv6m-none-eabi -- -D warnings`.
  - Add `fw-test` job to the `test` stage executing `cargo test --target host-tuple`.
  - Update base Rust image to support nightly toolchains and ensure target `thumbv6m-none-eabi` is pre-configured.
- **Android Pipeline**:
  - Keep `app-lint` running `ktlintCheck` and add an Android SDK `lint` check.
  - Maintain `app-test` (`./gradlew test`) and `app-build` (`./gradlew assembleDebug`).
- **Hygiene & Spec Pipeline**:
  - Add a root-level `meta-lint` job in the `lint` stage executing `openspec validate` and pre-commit checks.
- **Artifacts**:
  - Configure `fw-build` to export the compiled release binary (`tricycletops-fw/target/thumbv6m-none-eabi/release/tricycletops-fw`) as a CI artifact.
- **Caching**:
  - Configure cache keys for Gradle (`~/.gradle/caches`, `~/.gradle/wrapper`, `tricycletops-app/.gradle`) keyed off `tricycletops-app/gradle/libs.versions.toml`.
  - Configure cache keys for Cargo (`~/.cargo/registry`, `tricycletops-fw/target`) keyed off `tricycletops-fw/Cargo.lock`.
- **Path Rules (`rules:changes`)**:
  - Scope Android jobs to `tricycletops-app/**/*`.
  - Scope Firmware jobs to `tricycletops-fw/**/*`.
  - Always run on main branch pipelines; apply change filtering on merge requests.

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
- **GitLab Templates (`.gitlab/`)**:
  - Merge request template (`.gitlab/merge_request_templates/default.md`) including verification checklist (tests pass, pre-commit executed, OpenSpec updated).
  - Issue templates (`.gitlab/issue_templates/bug_report.md` and `feature_request.md`).

## Risks / Trade-offs

- **[Risk] Slower pre-commit hook execution if Gradle initializes on every commit**:
  - *Mitigation*: Scope Gradle hooks strictly to file patterns `^tricycletops-app/.*\.kt$` so Gradle does not launch when only firmware, docs, or configs are committed.
- **[Risk] CI cache invalidation overhead or stale caches**:
  - *Mitigation*: Key caches directly off lockfiles (`Cargo.lock`, `libs.versions.toml`) with fallback keys.
- **[Risk] Docker image availability in GitLab CI**:
  - *Mitigation*: Use standard official Docker images (`rust:latest` with dynamic target setup or `rustlang/rust:nightly`) and verify image dependencies.
