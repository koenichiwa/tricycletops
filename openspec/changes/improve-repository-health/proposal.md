# Proposal

## Why

The repository contains strong foundational code for both the RP2040 firmware and the Android Jetpack Compose app, but the supporting developer operations infrastructure has significant gaps. Crucial firmware checks (host unit testing, formatting, clippy) are missing from the CI pipeline, pre-commit hooks and CI checks are inconsistent, build caching is absent, task orchestration lacks unified and granular workflows, and repository hygiene lacks robust ignore rules and collaboration templates. Addressing these issues now will streamline developer onboarding, prevent regression leakage, and accelerate iteration cycles.

## What Changes

- **CI/CD Pipeline (`.gitlab-ci.yml`)**:
  - Add firmware linting (`cargo fmt --check`, `cargo clippy`) and host unit testing (`cargo test --target host-tuple`) stages to CI.
  - Add an OpenSpec validation (`openspec validate`) and pre-commit verification job in CI.
  - Implement caching for Gradle dependencies (`~/.gradle/caches`, `tricycletops-app/.gradle`) and Cargo caches (`~/.cargo/registry`, `tricycletops-fw/target`).
  - Align container environments and toolchains (Java 21, Android SDK 36, Rust nightly with `thumbv6m-none-eabi`).
  - Configure `rules:changes` path triggers to prevent unnecessary cross-component rebuilds.
  - Publish compiled firmware release binaries as CI build artifacts.
- **Developer Experience & Task Orchestration (`mise.toml`)**:
  - Expand the `doctor` task to verify target installation (`thumbv6m-none-eabi`), hardware flashing tools (`picotool`), and verification tools (`pre-commit`, `openspec`).
  - Add granular tasks for firmware (`fw-fmt`, `fw-clippy`) and Android code style (`android-ktlint`, `android-ktlint-format`).
  - Add unified composite tasks: `mise run test`, `mise run lint`, and `mise run check`.
- **Pre-Commit Hooks & Quality Assurance (`.pre-commit-config.yaml`)**:
  - Add `ktlintCheck` to ensure Kotlin formatting compliance prior to commit.
  - Add `openspec validate` check to protect specification and change schema integrity.
  - Add standard git hygiene hooks (`check-merge-conflict`, `check-added-large-files`, `detect-private-key`).
  - Explicitly target `thumbv6m-none-eabi` in the Cargo Clippy hook.
- **Directory Organization & Git Hygiene**:
  - Consolidate and expand root `.gitignore` to prevent leakage of root-level IDE directories (`.idea/`, `.gradle/`), local mise overrides (`.mise.local.toml`), environment variables (`.env*`), and OS metadata (`.DS_Store`, `Thumbs.db`).
  - Add `.vscode/extensions.json` to provide recommended extensions for Rust, Android, TOML, and YAML.
- **GitLab Collaboration Templates**:
  - Add default Merge Request template (`.gitlab/merge_request_templates/default.md`).
  - Add Issue templates (`.gitlab/issue_templates/bug_report.md`, `.gitlab/issue_templates/feature_request.md`).
- **Explicit Exclusions**:
  - Per instruction, license creation (E1), contributing guide (E2), and hardware documentation / BOM (F) are skipped.

## Capabilities

### New Capabilities
None.

### Modified Capabilities
None.

## Impact

- **Affected Systems**: CI/CD pipelines, local development environments, git commit workflows, and editor configurations.
- **No Impact**: Runtime vehicle firmware behavior, BLE communications, or Android app runtime features.
