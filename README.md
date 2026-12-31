# Rust CI workflows

[![Tests](https://github.com/nemynm/ci-cd/actions/workflows/ci-tests.yml/badge.svg?branch=main)](https://github.com/nemynm/ci-cd/actions/workflows/ci-tests.yml)
[![Lint](https://github.com/nemynm/ci-cd/actions/workflows/ci-lint.yml/badge.svg?branch=main)](https://github.com/nemynm/ci-cd/actions/workflows/ci-lint.yml)
[![MSRV](https://github.com/nemynm/ci-cd/actions/workflows/ci-msrv.yml/badge.svg?branch=main)](https://github.com/nemynm/ci-cd/actions/workflows/ci-msrv.yml)
[![Coverage](https://raw.githubusercontent.com/nemynm/ci-cd/coverage/coverage.svg)](https://github.com/nemynm/ci-cd/actions/workflows/ci-tests.yml)

This repository provides reusable GitHub Actions workflows for Rust crates and workspaces.
[Set up automated tests](#quick-start) with a few lines of YAML, then add linting,
coverage reports, fuzzing or checks for your minimum supported Rust version (MSRV).

## Available workflows

| Workflow | What it does | Permissions |
| --- | --- | --- |
| [tests.yml](.github/workflows/tests.yml) | Runs tests and doctests on stable Rust and verifies your package | `contents: read` |
| [lint.yml](.github/workflows/lint.yml) | Checks formatting, runs Clippy and builds docs | `contents: read` |
| [msrv.yml](.github/workflows/msrv.yml) | Runs tests on your minimum supported Rust version | `contents: read` |
| [coverage.yml](.github/workflows/coverage.yml) | Reports line and branch coverage and creates an SVG badge | `contents: read` |
| [coverage-badge.yml](.github/workflows/coverage-badge.yml) | Publishes the badge to the `coverage` branch | `contents: write` |
| [fuzz.yml](.github/workflows/fuzz.yml) | Replays saved inputs and tests new ones | `contents: read` |

## Quick start

Save this as `.github/workflows/ci.yml` to test on Ubuntu for every pull request and push to `main`.

```yaml
name: CI
on:
  push:
    branches: [main]
  pull_request:

permissions:
  contents: read

jobs:
  tests:
    uses: nemynm/ci-cd/.github/workflows/tests.yml@main
```

<details>
<summary>Add lint, MSRV, coverage and badge publishing</summary>

Add any of these under `jobs:`. Check the [MSRV](#minimum-supported-rust-version) and [coverage](#coverage) setup first. Skip `badge` for read-only CI.

```yaml
  lint:
    uses: nemynm/ci-cd/.github/workflows/lint.yml@main

  msrv:
    uses: nemynm/ci-cd/.github/workflows/msrv.yml@main

  coverage:
    uses: nemynm/ci-cd/.github/workflows/coverage.yml@main

  badge:
    needs: coverage
    if: github.event_name == 'push' && github.ref == 'refs/heads/main'
    permissions:
      contents: write
    uses: nemynm/ci-cd/.github/workflows/coverage-badge.yml@main
```

</details>

## Configuration

Set options under each job's `with:` key. Rust jobs choose their own toolchains, even if your project pins one.

### Workspace requirements

- Stable tests, MSRV and coverage require unique binary names across the workspace, even with `test = false`.
- They create `Cargo.lock` if missing and fail if it's out of date.
- Rustdoc gives `foo-bar` and `foo_bar` the same output path. Rename one or set `doc = false` to skip its docs.

### Stable tests and lint

On Ubuntu, tests and Clippy run with default features, no default features and all features.
Each test job compiles all targets and runs enabled tests and doctests.

| Job | Option | Default | What it does |
| --- | --- | --- | --- |
| `tests` | `macos` | `false` | Adds a run with default features on `macos-26` |
| `tests` | `windows` | `false` | Adds a run with default features on `windows-latest` |
| `tests` | `verify-package` | `true` | Runs `cargo package --locked` on Ubuntu without publishing |
| `lint` | `no-std-target` | Off | Builds libraries for your chosen target without default features |

```yaml
  tests:
    uses: nemynm/ci-cd/.github/workflows/tests.yml@main
    with:
      macos: true
      windows: true
```

Packaging checks only Cargo's [default members](https://doc.rust-lang.org/cargo/commands/cargo-package.html#package-selection).
If your local dependencies lack version numbers, add `with: { verify-package: false }` to skip packaging.

Lint treats Clippy and documentation warnings as errors. It also runs rustfmt and Clippy in separate `bench/` and `fuzz/` workspaces when present.
For a `no_std` build, add `with: { no-std-target: thumbv7em-none-eabi }` to `lint`.

### Minimum supported Rust version

The `msrv` job checks all targets and tests the workspace with all features. It reads `rust-version` from each crate that declares it (`1.85` means `1.85.0`).
If versions differ or none are set, choose one by adding `with: { rust-version: '1.85' }`.

### Coverage

Add this [profile](.cargo/config.toml) to `.cargo/config.toml`. If you already have an `[unstable]` section, reuse it.

```toml
[unstable]
profile-rustflags = true

[profile.coverage]
inherits = "test"
incremental = false
rustflags = ["-Cinstrument-coverage", "-Zcoverage-options=branch"]
```

Coverage runs unit and integration tests with all features on a pinned Rust nightly. It skips doctests.
Setting `test = false` skips the target's test harness. If Cargo builds a binary for integration tests,
its code can still count toward coverage even if the tests never run it.

| Input | Default | Minimum coverage (whole numbers, 0–100%) |
| --- | --- | --- |
| `min-lines` | `100` | Lines covered by tests |
| `min-branches` | `100` | Branches covered by tests. Use `0` for crates without branches. |

**What counts toward 100%?** Test and fuzz seed coverage measure only code under each crate's `src/`.
Test code can count, and entire files or crates may be absent. Check the job summary for details. Both checks fail if no lines are measured.

Download HTML, LCOV, JSON and the SVG line coverage badge from the **coverage** artifact for 14 days, even if a threshold fails.

### Badge publication

Keep `badge` in the same workflow as `coverage` so it can read the artifact. Only `badge` needs `contents: write`.
When coverage passes on a push to `main`, the publisher saves any changes to `coverage.svg` on the `coverage` branch.

### Fuzzing

Set `target` to a binary in `fuzz/Cargo.toml`. See the [sample target](fuzz/fuzz_targets/sample.rs) and its [seeds](fuzz/seeds).

Seeds are optional. Save one input per file in `fuzz/seeds/` or set `seed-dir` to a repository-relative path.
The selected directory may be nested, but it must contain only regular files and no subdirectories.
The job rejects symlinks anywhere in the seed path, including parent directories, the selected
directory and seed files, even when the links point inside the repository.
The directory path must resolve inside the repository and outside `fuzz/corpus/<target>/`, where
fuzzing writes generated inputs. Absolute paths and `..` components are invalid.
If the folder is missing or empty, you'll see a warning. Fuzzing continues without replay or seed coverage.

<details>
<summary>Example workflow with daily fuzzing at 04:17 UTC</summary>

Save this as `.github/workflows/fuzz.yml` and replace `sample` with your target.

```yaml
name: Fuzz
on:
  push:
    branches: [main]
  pull_request:
  schedule:
    - cron: '17 4 * * *'
  workflow_dispatch:

permissions:
  contents: read

jobs:
  fuzz:
    uses: nemynm/ci-cd/.github/workflows/fuzz.yml@main
    with:
      target: sample
```

</details>

For multiple targets, replace the example's `fuzz` job with a matrix. Each job uses its own directory
for replay, fuzzing and seed coverage. For example, put seeds in `fuzz/seeds/parser/` and `fuzz/seeds/encoder/`.

```yaml
jobs:
  fuzz:
    strategy:
      matrix:
        target: [parser, encoder]
    uses: nemynm/ci-cd/.github/workflows/fuzz.yml@main
    with:
      target: ${{ matrix.target }}
      seed-dir: fuzz/seeds/${{ matrix.target }}
```

Set `seed-dir` explicitly for this layout. Omitting it selects `fuzz/seeds/` and fails validation
if that directory has subfolders. A missing target directory never falls back to shared seeds.

- **Pushes and pull requests** trigger 60 seconds of fuzzing.
- **Scheduled and manual runs** fuzz for 30 minutes, cache generated inputs and report seed coverage if available.
- **Crash inputs** are available for 14 days. If replay fails, download the full batch in `replay-seeds.tar`.

The job checks `fuzz/Cargo.lock` when present and fails if it is out of date.
If your target uses Rust's test harness, commit `fuzz/Cargo.lock` and set `test-target: true` to run release-mode tests before replay.
Follow the sample's `cfg(test)` guards to keep libFuzzer from starting during tests.

The optional `coverage-rustflags` input defaults to `''`. It appends flags to existing `RUSTFLAGS` only for
`cargo fuzz coverage`. Seed replay, fuzzing and test coverage are unaffected.

For example, if a binary-only crate's fuzz target imports `../../src/parser.rs` with `#[path]`,
remap the imported path so LLVM counts it under the crate's `src/` directory.

```yaml
with:
  target: parser
  coverage-rustflags: >-
    --remap-path-scope=coverage
    --remap-path-prefix=fuzz_targets/../../src=../src
```

## Versioning and compatibility

The examples follow `main`. Releases use `vMAJOR.MINOR.PATCH` tags. For reproducible runs, replace every `@main` with the same full commit SHA.
Use these workflows on GitHub.com. GitHub Enterprise Server doesn't support the [shared action references](https://docs.github.com/en/actions/reference/workflows-and-actions/workflow-syntax#jobsjob_idstepsuses) they use.

## License

Copyright © 2026 nemynm · [MIT](LICENSE-MIT) or [Apache 2.0](LICENSE-APACHE-2.0), at your option.
