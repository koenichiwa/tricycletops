# Tasks

## 1. Pre-Commit Hooks & Quality Assurance

- [x] 1.1 Update `.pre-commit-config.yaml` to add `ktlintCheck` for Android Kotlin files and verify by running `pre-commit run --all-files`
- [x] 1.2 Update `.pre-commit-config.yaml` to explicitly specify `--target thumbv6m-none-eabi` in the `cargo-clippy` hook and verify by executing the hook
- [x] 1.3 Add `openspec validate` hook to `.pre-commit-config.yaml` scoped to `openspec/` and verify with `pre-commit run openspec-validate --all-files`
- [x] 1.4 Add standard pre-commit hooks (`check-merge-conflict`, `check-added-large-files`, `detect-private-key`) and verify all pre-commit hooks pass with `pre-commit run --all-files`

## 2. Task Orchestration & Environment Health (`mise.toml`)

- [x] 2.1 Expand `mise.toml` `doctor` task with target check (`thumbv6m-none-eabi`), flashing tool checks, and CLI verifications, and verify by running `mise run doctor`
- [x] 2.2 Add granular firmware tasks (`fw-fmt`, `fw-clippy`) and Android tasks (`android-ktlint`, `android-ktlint-format`) to `mise.toml` and verify by running them individually
- [x] 2.3 Add composite tasks (`test`, `lint`, `check`) to `mise.toml` and verify by executing `mise run lint` and `mise run test`

## 3. Directory Organization & Workspace Hygiene

- [x] 3.1 Consolidate and expand root `.gitignore` to cover root `.idea/`, `.gradle/`, OS files, local mise configs (`.mise.local.toml`), and `.env*`, and verify with `git status`
- [x] 3.2 Create `.vscode/extensions.json` containing recommended extensions for Rust, probe-rs, TOML, YAML, and Kotlin, and verify valid JSON syntax
- [x] 3.3 Create GitHub collaboration templates (`.github/pull_request_template.md`, `.github/ISSUE_TEMPLATE/bug_report.md`, `.github/ISSUE_TEMPLATE/feature_request.md`), remove obsolete `.gitlab/` directory, and verify paths

## 4. CI/CD Pipeline (`.github/workflows/ci.yml`)

- [x] 4.1 Create `.github/workflows/ci.yml` with triggers (`push`, `pull_request` on `main`) and `meta-lint` job executing `openspec validate`
- [x] 4.2 Add `android` job to `.github/workflows/ci.yml` with JDK 21, Gradle caching, `ktlintCheck`, unit tests, and debug APK artifact upload
- [x] 4.3 Add `firmware` job to `.github/workflows/ci.yml` with Rust nightly, `thumbv6m-none-eabi`, `rust-cache`, lint/clippy, host unit tests, release build, and binary artifact upload
- [x] 4.4 Remove obsolete `.gitlab-ci.yml` and remove `.gitlab-ci-local/` from `.gitignore`
- [ ] 4.5 Validate `.github/workflows/ci.yml` YAML syntax and structure

## 5. End-to-End Verification

- [ ] 5.1 Run `mise run check` to verify full local test and lint suite completion
- [ ] 5.2 Run `pre-commit run --all-files` to verify all git hooks succeed
- [ ] 5.3 Run `openspec validate` to confirm specification and change artifact validity
- [ ] 5.4 Run `rg -i --hidden "gitlab" --glob '!.git/**' --glob '!openspec/**'` and `find . -iname "*gitlab*" -not -path "*/.git/*" -not -path "*/openspec/*"` to verify all GitLab references, templates, and CI files (`.gitlab/`, `.gitlab-ci.yml`, `.gitlab-ci-local/`) are completely removed
