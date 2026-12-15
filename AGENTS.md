# polishkeys Agent Guidelines

## Core Architecture
- **Rust Utility**: polishkeys is a background Windows tray utility in Rust. Right-Alt + letter types a Polish letter.
- **Dependency Management**: Uses standard `cargo` for dependencies and builds. `Cargo.toml` is the source of truth. Win32 bindings come from `windows-sys` (v0.101).
- **Windows Only**: `src/main.rs` stops the build on other targets with `compile_error!`. Linux users get an XKB setup in the README instead of a binary.
- **Platform Separation**: Win32 code lives in `src/platform/windows/`. `src/app.rs`, `src/keymap/`, and `src/config/` stay free of Win32 calls.
- **Entry Point**: `src/main.rs` holds the single-instance check, the elevated restart, and the start of `App`.
- **Thread Model**: The keyboard hook, the tray window, and the message loop live on the main thread. Slow work (Task Scheduler, UAC) runs through `message_loop::run_pumping`, so the hook keeps answering.

## Security Rules
- **Hook Scope**: The hook MUST only act on the configured trigger + one of the nine trigger keys. All other input passes through unchanged.
- **No Key Logging**: Never store, log, or send typed keys. Logs may show trigger events only.
- **Elevation**: Only the autostart task may elevate polishkeys. Do not add other UAC paths.
- **No Secrets in the Repo**: Never commit a registry export, a token, or personal paths.

## Rust Coding Conventions
- **Formatting**: Code MUST follow `rustfmt` conventions and pass `cargo clippy`.
- **Typing & Ownership**: Leverage Rust's type system, enums, and ownership rules to guarantee memory and thread safety around OS-level hooks.
- **Error Handling**: Use `thiserror` (`src/errors.rs`). Avoid `unwrap()` and `expect()` outside startup code and `build.rs`. Log Win32 failures with `std::io::Error::last_os_error()`.
- **Unsafe Code**: Keep each `unsafe` block as small as practical. Edition 2024 requires explicit `unsafe` blocks inside `unsafe fn`.

## Specifications
- **[Spec Table of Contents](specs/_table_of_contents.md)**: The single index of all specifications. Read it first to find the spec for a task; do not guess by filename or read all specs.
- **Spec Conformance on Change**: When you change code that implements a documented feature, you MUST check the related spec. If the spec no longer matches, you MUST update it in the same change.
- **Spec Creation for New Features**: If no spec covers a new feature, you MUST create one and register it in the table of contents. A feature is not complete until a spec documents it.

## Workflow and Quality
- **Code Quality**: MUST run `cargo fmt` and `cargo clippy --all-targets -- -D warnings` after major code changes and before each commit. On Linux add `--target x86_64-pc-windows-gnu`.
- **Tests**: Run `cargo test` on Windows. On Linux, `cargo test --target x86_64-pc-windows-gnu --no-run` only checks that the tests build.
- **Pre-commit**: Hooks live in `.pre-commit-config.yaml`. Install them with `pre-commit install -t pre-commit -t commit-msg`. Do not skip them with `--no-verify`.
- **Git Protocol**: Agents MUST NOT stage, commit, or push changes without an explicit user request for EVERY individual commit. Approval for one task does not grant blanket permission for subsequent ones. The agent MUST provide a 'Hard Stop' before any Git operation, explicitly asking: "I am ready to commit/push these changes. Do you approve?" and waiting for a positive response. There are NO exceptions.
- **Releases**: Creating or pushing a version tag is a Git operation. It needs the same explicit approval.
- **Git Commits**: Use Conventional Commits (`feat:`, `fix:`, `docs:`, `refactor:`, `chore:`, `style:`, `test:`, `ci:`). No AI attribution in commit messages.
- **Temporary Files**: Use `.tmp/` for staging assets, downloads, or work-in-progress files before moving them to their final location.
- **Context7 MCP**: Encourage usage of Context7 MCP for getting the latest documentation, frameworks and dependencies versions as well as code examples.
