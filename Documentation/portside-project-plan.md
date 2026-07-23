# PortSide — Pre-Development Project Plan

A wifi/network security checker for use on hotel, airport, and cafe networks while traveling. Written in Rust, targeting Linux and macOS natively. Windows isn't targeted as a native platform — on Windows, PortSide runs inside a Linux VM instead, which avoids the Npcap dependency and OS-specific raw-socket handling entirely. This document covers everything that should be settled before Week 1 of implementation begins.

## Contents

1. Project Charter
2. Requirements
3. Technical Architecture
4. Risk Register
5. Test & Validation Plan
6. Development Environment & Toolchain
7. Milestone Plan
8. Definition of Done (v1)

---

## 1. Project Charter

**Problem statement.** When joining an untrusted network (hotel, airport, cafe wifi), there's currently no quick way to check whether the network is doing anything hostile — DNS tampering, ARP spoofing/MITM, TLS interception, or a VPN killswitch silently failing — before doing anything sensitive on it.

**Goals.**
- A single static binary, run manually on connecting to a new network, that reports pass/fail/warn on a defined set of checks in under 5 seconds.
- Works identically across Linux and macOS, both for unprivileged and privileged checks.
- No telemetry, no phone-home behavior — the entire point is a tool you can trust on hostile networks, so it must not itself introduce a new trust dependency.

**Non-goals for v1.**
- No native Windows support. Windows users (including you, on a Windows host) run PortSide inside a Linux VM rather than maintaining a separate native port — this eliminates the Npcap dependency and the WinAPI-based network-info code entirely, and removes what was previously the largest single chunk of extra engineering effort.
- No GUI (CLI/TUI only).
- No full packet capture or deep packet inspection — checks are targeted, not a general Wireshark replacement.
- No phone app (see prior discussion — raw socket restrictions on iOS/Android make this a separate, much larger project).
- No "audit someone else's network" functionality — this tool is scoped to checking the safety of a network you're a guest on, not scanning or fingerprinting other devices on it.

**Success criteria.** You can run `PortSide check` on a real hotel/airport network (or inside a Linux VM tethered to that network, if your host is Windows) and get an accurate, fast, honest answer about whether that network looks safe enough for sensitive traffic — validated first in a home lab (see Section 5) before ever being trusted in the field.

**Platform support matrix.**

| Check tier | Linux | macOS |
|---|---|---|
| Tier A (no privilege) | v1 | v1 |
| Tier B (elevated) | v1 | v1 |

---

## 2. Requirements

**Tier A — no elevated privileges.**
- Captive portal detection: request a known "expect 204" endpoint; flag if redirected instead.
- DNS resolver sanity check: read the active resolver(s) and flag anything unexpected (e.g., a resolver that doesn't match the DHCP-assigned range, or an unusual injected secondary resolver).
- TLS certificate pinning: connect to a small set of known-good HTTPS endpoints and compare certificate fingerprints against a pinned baseline; flag any mismatch (signals a TLS-intercepting proxy).

**Tier B — elevated privileges (root/sudo), Linux and macOS.**
- ARP spoofing detection: watch for multiple, differing MAC addresses claiming the gateway's IP.
- VPN killswitch verification: drop the VPN interface and confirm outbound traffic actually stops rather than silently falling back to the raw interface.

**Non-functional requirements.**
- Single static binary per platform, no runtime dependencies — Linux and macOS both ship with the packet-capture plumbing (`libpcap`) `pnet` needs, so there's nothing extra to install on either target.
- Full run completes in under 5 seconds for Tier A, under ~15 seconds including Tier B.
- Two output modes: human-readable (colored pass/fail/warn) and `--json` for scripting.
- Zero outbound network calls beyond the specific, documented checks — no analytics, no update-checking without explicit opt-in.
- Config file support for per-network "known good" baselines (pinned certs, expected DNS ranges) so repeat visits to the same network don't need re-establishing trust from scratch.

---

## 3. Technical Architecture

**High-level design.** A small core engine runs a list of independent checks, each implementing a shared `Check` trait (`fn run(&self, ctx: &Context) -> CheckResult`). Tier A and Tier B checks are structurally identical from the engine's point of view — Tier B checks simply require a `Context` populated with elevated-privilege data, and report "skipped: insufficient privileges" cleanly if run without `sudo` instead of crashing.

**Module breakdown.**
- `cli` — argument parsing and output mode selection (`clap`).
- `checks/` — one module per check (`captive_portal.rs`, `dns_sanity.rs`, `tls_pin.rs`, `arp_spoof.rs`, `vpn_killswitch.rs`), each implementing the `Check` trait.
- `platform/` — thin OS abstraction layer for gateway/DNS/ARP-table lookups, gated behind `cfg(target_os = "linux" | "macos")`. Since both targets share BSD-family networking conventions much more closely than either does with Windows, this layer stays small — mostly differences in `/proc/net/*` (Linux) vs. `scutil`/BSD `route` (macOS) parsing. Tier A checks don't touch this module at all since `reqwest`/`rustls` behave uniformly across both.
- `report/` — formats results as colored terminal output or JSON (`serde`/`serde_json`).

**Crate choices.**

| Purpose | Crate | Notes |
|---|---|---|
| CLI parsing | `clap` | Standard choice, well-maintained |
| HTTP/TLS checks | `reqwest` + `rustls` | Cross-platform, no OS-specific TLS stack needed |
| Serialization | `serde`, `serde_json` | For `--json` output and config file |
| Interface/gateway detection | `default-net` | Cross-platform abstraction; avoids hand-rolling per-OS route parsing where possible |
| Raw packet capture (Tier B) | `pnet` | Uses `libpcap`, present by default on Linux and available via Xcode Command Line Tools on macOS — no separate driver install needed on either platform, unlike the Npcap requirement Windows would have added |
| Error handling | `anyhow` / `thiserror` | Standard pairing — `thiserror` for library-style check errors, `anyhow` at the CLI boundary |

Dropping Windows removes an entire class of engineering work that would otherwise have shown up here: no runtime Npcap detection, no `IPHLPAPI`/WinAPI-based network-info code path, no separate Windows build/test cycle. The `platform/` module is meaningfully smaller as a result.

---

## 4. Risk Register

| Risk | Likelihood | Impact | Mitigation |
|---|---|---|---|
| Raw socket operations require root/admin, creating friction for casual use | High | Low | Clear, specific error messaging when not run with sufficient privileges; document `sudo`/Linux capabilities (`setcap`) usage as an alternative to full `sudo` |
| False positives in ARP detection (some corporate/hotel networks legitimately run multiple gateways or unusual NAT setups) | Medium | Medium | Tunable thresholds; per-network "known good" config so repeat visits don't re-trigger false alarms |
| Output creates false confidence — a "pass" doesn't guarantee the network is safe, only that these specific checks didn't trip | Medium | Medium | Explicit disclaimer in both the CLI output and README: this is a signal, not a guarantee; VPN use is still the primary defense, PortSide is a supplementary check |
| Active probing (ARP requests, repeated cert checks) on a network you don't administer could brush up against a network's acceptable-use terms, and in stricter readings, computer-misuse-type statutes — even though the checks are passive/defensive and scoped to your own traffic | Low | Medium-High if it ever became relevant | Keep all checks passive or limited to your own traffic (no scanning of other devices on the network); document explicitly that this tool is for checking your own connection, not auditing infrastructure you don't own or operate. This isn't legal advice — if you want certainty here, it's worth a genuine read of the specific networks' acceptable-use policies, since this note is just flagging the consideration, not resolving it |
| Running PortSide inside a Linux VM on a Windows host adds a layer of network virtualization (NAT/bridged adapter) between the VM and the physical wifi, which could mask or alter what the ARP/DNS checks actually observe compared to running natively | Medium | Medium | Use a bridged (not NAT) network adapter for the VM so it gets its own DHCP lease and sees the real gateway/ARP traffic directly; document this requirement clearly, since NAT mode would make Tier B checks unreliable |

---

## 5. Test & Validation Plan

Testing the ARP spoofing detector against a real, random public network isn't a good idea — you can't ethically simulate a MITM attack against strangers' devices, and you can't rely on stumbling into a genuinely hostile network on demand for testing.

**Home lab setup.** Two VMs (or a spare Pi plus your laptop) on an isolated host-only virtual network:
- One VM acts as "attacker," running a tool like `arpspoof` or `bettercap` to simulate ARP-based MITM.
- PortSide runs on the "victim" VM and should flag the spoofing attempt.
- Separately, use `mitmproxy` locally to deliberately intercept your own test HTTPS traffic and confirm the TLS-pinning check catches it.
- If you'll be running PortSide from inside a Linux VM on Windows day-to-day, include that exact configuration (bridged adapter, real wifi uplink) in the lab tests rather than only testing on bare-metal Linux — that's the setup you'll actually rely on while traveling.

**Automated tests.**
- Unit tests for parsing logic, using canned fixture text for Linux and macOS ARP table / route output formats, so parsing correctness doesn't depend on having both OSes on hand for every test run.
- Integration tests that require real network access, gated behind a `--ignored` flag or feature flag so they don't run in normal CI.

**Field validation.** Only after the home lab confirms true positives (and an acceptably low false-positive rate) should PortSide be trusted as an actual signal on real travel wifi.

---

## 6. Development Environment & Toolchain

- Rust stable via `rustup`; `rustfmt` and `clippy` as standard lint/format tooling.
- Primary development happens natively on your daily-driver OS (or the Linux VM, if that's how you'll actually run it day-to-day). Stand up a second VM for whichever of Linux/macOS you don't use daily, for Tier A/B cross-testing during weeks 1–3.
- No Windows toolchain, no Npcap install, no Windows VM needed at any point — dropping native Windows support removes an entire dev/test environment from the project.
- No cross-compilation toolchain setup needed for v1 beyond what `cargo` handles natively, since development targets whatever OS you're actually testing on rather than cross-compiling blind.

---

## 7. Milestone Plan

- **Phase 0 (this document).** Scope, requirements, architecture, and risk register finalized.
- **Week 1.** Tier A checks — captive portal, DNS sanity, TLS pinning. Runs identically on Linux and macOS with no elevated privileges.
- **Week 2.** CLI polish: pass/fail/warn human output, `--json` mode, config file for per-network known-good baselines.
- **Week 3.** Tier B — ARP spoofing detection and VPN killswitch test, validated against the home lab from Section 5, including the bridged-VM-on-Windows configuration.
- **Week 4 (now stretch, freed up by dropping Windows).** `ratatui` live dashboard instead of one-shot CLI output; packaged builds for Linux and macOS.

Dropping native Windows support compresses this from a 4-week critical path to a realistic 3-week core build, with the fourth week now optional polish rather than required platform work.

---

## 8. Definition of Done (v1)

- Runs without crashing on Linux and macOS, including inside a bridged-network Linux VM on a Windows host.
- All Tier A checks covered by unit and integration tests.
- Tier B checks validated against the home-lab MITM simulation, with documented true-positive/false-positive results.
- README includes install instructions for Linux and macOS, a note on the bridged-adapter VM requirement for Windows-hosted use, and an explicit "what this tool does not do" section.
- No outbound network calls beyond the documented checks.
