# PortSide
Travel App for Understanding Where You Are Connecting

## Development setup

Everything below gets a fresh Linux or macOS machine ready to build and test PortSide. Windows isn't a supported native
dev target — see `Documentation/tripwire-project-plan.md` §6; if you're on Windows, do this setup inside a Linux VM 
instead.

### 1. Install Rust

PortSide is pure Rust (ADR-001) — no other language toolchain needed. Install via `rustup`, the official installer:

```bash
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
```

Accept the default installation, then restart your shell (or run `source "$HOME/.cargo/env"`). This gives you `rustc`,
`cargo`, and `rustup` itself, plus `rustfmt` and `clippy`, which ship with the default profile.

Verify:

```bash
rustc --version
cargo --version
cargo clippy --version
cargo fmt --version
```

### 2. Platform-specific system libraries

PortSide's dependency set (`clap`, `reqwest`/`rustls`, `serde`, `default-net`, `anyhow`/`thiserror`) is pure Rust and 
needs nothing extra. The one exception is **`pnet`**, used for Tier B raw packet capture (ARP spoofing detection, VPN 
killswitch verification — Sprint 3), which links against `libpcap`.

**macOS:** `libpcap` and its headers ship with the system / Xcode Command Line Tools. If you don't already have the 
Command Line Tools installed:

```bash
xcode-select --install
```

Nothing further needed.

**Linux (Debian/Ubuntu):**

```bash
sudo apt-get update
sudo apt-get install -y libpcap-dev pkg-config build-essential
```

**Linux (Fedora):**

```bash
sudo dnf install -y libpcap-devel pkgconf-pkg-config gcc
```

`libpcap-dev`/`libpcap-devel` provides the headers `pnet`'s build script needs; `pkg-config` is how that build script 
locates them; `build-essential`/`gcc` gives you a linker, which any crate with a native build step needs regardless of 
`pnet`.

### 3. Recommended (not required) dev tooling

Not needed to build or test PortSide, but referenced in `Documentation/EngineeringStandards-Rust.md` and worth having:

```bash
cargo install bacon          # watch-mode test runner (cargo test on every save)
cargo install cargo-llvm-cov # code coverage
cargo install cargo-audit    # dependency vulnerability scanning (RustSec)
rustup component add llvm-tools-preview   # required by cargo-llvm-cov
```

### 4. Verify the setup

```bash
cargo build
cargo test
```

A clean build confirms your toolchain is wired up correctly. The test run may show failures rather than a clean pass — 
see §5 below for why that's expected right now, not a setup problem.

### 5. Writing tests (the TDD workflow)

PortSide is built test-first, strictly. The full policy — including when a test contract has to be written independently 
of the implementation — lives in `Documentation/EngineeringStandards-Rust.md`. This section is the practical day-to-day 
version: how to actually do it.

### The cycle

1. **Stub.** Write the function/type signature. The body is `todo!()` (or, for a simple data type, just the type 
definition — there's no behavior to stub). It has to compile.
2. **Write tests against the contract** you intend to implement — call the thing the way real code will, assert the 
outcome you expect. Every one of them should fail.
3. **Confirm red.** Run `cargo test` and check that the new tests fail, and read *why* — a `todo!()` panics with "not 
yet implemented"; make sure that's actually what you're seeing, not a typo in the test itself passing by accident.
4. **Implement until green.**
5. **Refactor without breaking tests** — re-run `cargo test` after any cleanup.

Step 3 isn't optional. If a test passes before the implementation exists, the test is wrong — fix the test, not your 
assumption about the code.

### Where tests go

Rust convention: an inline block at the bottom of the same file as the code it tests, not a separate mirrored file.

```rust
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn descriptive_name_of_the_behavior_under_test() {
        let input = /* ... */;
        let result = function_under_test(input);
        assert_eq!(result, expected);
    }
}
```

`src/engine.rs` is a live, current example of this mid-cycle: `run_checks()` is a `todo!()` stub, and three tests are 
written against the contract it's supposed to satisfy. Run `cargo test` right now and you should see all three fail — 
that's step 3, and it's exactly where this project currently sits. Don't implement `run_checks()` yet if you're picking 
this up; the next step is confirming those three failures, not writing the fix.

Real integration tests — spinning up the compiled binary, touching real network or privileged access — go in a top-level
`tests/` directory instead, one file per test binary. None exist yet; the first ones land with US-015 (Sprint 3), gated 
behind `--ignored` so they don't run in a normal `cargo test`.

### Running tests

```bash
cargo test                       # everything
cargo test engine::                # only tests under a module path
cargo test dispatches_a_single      # only tests whose name contains this substring
cargo test -- --nocapture            # show println! output even on a pass
bacon test                            # rerun automatically on every save
```

Red looks like `FAILED` plus a panic message and `file:line`. Green looks like `test result: ok. N passed; 0 failed`.

### A couple of conventions

- One test, one behavior. If the name needs "and" to describe what it's checking, it's probably two tests.
- A test can return `Result<(), E>` instead of `()` and use `?` inside it — useful when setup itself is fallible.
- No mocking framework is needed yet — US-001 has no I/O to fake. Once checks make real HTTP calls (US-003), tests 
substitute a local mock server via `wiremock` instead of hitting the real network; see the mocking example in 
`Documentation/EngineeringStandards-Rust.md`.

### A note on privileges

Tier B checks (Sprint 3) need raw-socket access, which normally means running PortSide with `sudo`. On Linux, you can 
grant the compiled binary the specific capability it needs instead of running the whole thing as root:

```bash
sudo setcap cap_net_raw,cap_net_admin=eip target/debug/portside
```

Not needed for Sprint 1 (Tier A checks run unprivileged) — noted here since it's a one-time setup step worth doing once 
Tier B work starts, not something to rediscover mid-sprint.
