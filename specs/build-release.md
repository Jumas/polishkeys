# Build and Release

## Prerequisites

- Rust stable, edition 2024. The minimum version is `rust-version` in `Cargo.toml`. `clippy.toml` repeats it.
- Windows: MSVC target `x86_64-pc-windows-msvc`.
- Linux cross build: target `x86_64-pc-windows-gnu` and the `mingw-w64-gcc` package.

## Build

Windows:

```powershell
cargo build --release
```

Linux:

```bash
cargo build --release --target x86_64-pc-windows-gnu
```

Release builds use the `windows` subsystem and have no console. Debug builds keep the console for logs and Ctrl+C.

The release profile optimizes for size: `opt-level = "z"`, LTO, one codegen unit, `strip`, `panic = "abort"`.

## Resources (build.rs)

- `winres` embeds the icon `polishkeys.ico` as resource 101.
- The manifest enables Common Controls v6. `TaskDialogIndirect` needs it.
- Version fields: CompanyName "Jumas Labs", ProductName "polishkeys", version from `Cargo.toml`.
- On a Linux host, `build.rs` uses `x86_64-w64-mingw32-windres` and `-ar`.
- For GNU targets, `build.rs` passes `resource.o` to the linker. Without it, GNU ld drops the resources.

## Checks

| Check | Command |
|-------|---------|
| Format | `cargo fmt --all -- --check` |
| Lint | `cargo clippy --all-targets -- -D warnings` |
| Tests | `cargo test` |

On Linux, add `--target x86_64-pc-windows-gnu` to clippy. Tests run only on Windows. On Linux, `cargo test --target x86_64-pc-windows-gnu --no-run` checks that they build.

`.pre-commit-config.yaml` runs format and lint and validates Conventional Commits:

```bash
pre-commit install -t pre-commit -t commit-msg
```

## CI

`.github/workflows/ci.yml` runs on pushes and pull requests to `main`, and every Monday at 06:00 UTC.

| Job | Runner | Steps | Runs on schedule |
|-----|--------|-------|------------------|
| Format, Lint & Test | `windows-latest` | fmt, clippy, test, release build | No |
| Dependency audit | `ubuntu-latest` | `cargo deny check` | Yes |

`deny.toml` configures `cargo deny`:

- Graph: only Windows targets (`x86_64-pc-windows-msvc`, `x86_64-pc-windows-gnu`).
- Advisories: RustSec vulnerabilities, unmaintained and yanked crates fail the job.
- Licenses: MIT, Apache-2.0, Unicode-3.0, Unlicense.
- Sources: crates.io only. Wildcard versions are not allowed.

## Code Scanning

`.github/workflows/codeql.yml` runs CodeQL with `build-mode: none`. It uses the same triggers as CI.

| Language | Runner | Reason |
|----------|--------|--------|
| `rust` | `windows-latest` | `windows-sys` resolves only on Windows. |
| `actions` | `ubuntu-latest` | Checks the workflow files. |

Results go to the Security tab. Secret scanning and push protection are enabled in the repository settings.

## SonarQube Cloud

`.github/workflows/sonar.yml` runs on pushes and pull requests to `main`, on `windows-latest`.

1. It writes a Clippy JSON report to `clippy-report.json`.
2. `SonarSource/sonarqube-scan-action` uploads the analysis with the report.

- `sonar-project.properties` sets the organization `jumas` and the project `Jumas_polishkeys`.
- Sources: `src`, `build.rs`, and `.github`. Tests: `tests`.
- The token is the repository secret `SONAR_TOKEN`. Without it, the scan step is skipped.
- Automatic Analysis must stay off in the Sonar project. Otherwise the CI scan fails.

## Action Pinning

Third-party actions are pinned to a full commit SHA. A comment holds the version, for example `# v2.9.3`.
Actions from `actions/*` and `github/*` use version tags. Dependabot updates both forms.

## Dependency Updates

`.github/dependabot.yml` opens monthly update pull requests:

- `cargo`: minor and patch updates in one group. Releases younger than 7 days are skipped.
- `github-actions`: action versions in the workflows.

Enable Dependabot alerts and security updates in the repository settings.

## Release

1. Push a tag `vX.Y.Z`.
2. `.github/workflows/release.yml` generates the release notes with git-cliff and `cliff.toml`.
3. It creates a GitHub release with these notes.
4. It sets the `Cargo.toml` version from the tag.
5. It builds `x86_64-pc-windows-msvc` and uploads `polishkeys-x86_64-pc-windows-msvc.zip`.
6. It uploads the SHA256 hash of the zip as `polishkeys-x86_64-pc-windows-msvc.sha256`.

Release notes:

- They list the Conventional Commits since the previous tag, grouped by type (Features, Bug Fixes, ...).
- Commits without a Conventional Commits prefix are left out.
- A "Full Changelog" link compares the tag with the previous one.
