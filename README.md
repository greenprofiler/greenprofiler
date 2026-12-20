<p align="center">
  <img src="assets/logo.png" alt="Green Profiler Logo" width="180" />
</p>

# Green Profiler

**Universal Process-Level Energy & Code Quality Profiler for Modern Web Applications**

[![License: MIT](https://img.shields.io/badge/License-MIT-emerald.svg)](LICENSE)
[![Engine: Rust](https://img.shields.io/badge/Engine-Rust%20Native%201.75+-F74C00.svg?logo=rust&logoColor=white)](https://www.rust-lang.org)
[![Runtime: Standalone](https://img.shields.io/badge/Runtime-Zero%20Dependency-10b981.svg)]()
[![Website](https://img.shields.io/badge/Website-greenprofiler.github.io-10b981.svg)](https://greenprofiler.github.io)
[![Version](https://img.shields.io/badge/Version-1.9.3-blue.svg)](https://github.com/greenprofiler/greenprofiler/releases)

Green Profiler v1.9.3 is a high-performance auditing framework for software energy efficiency (_Green Software Engineering_), calibrated static architectural quality analysis, and runtime capacity modeling. Built in **Pure Native Rust**, it isolates active CPU kernel execution time from network and database I/O wait distortions, delivering deterministic, process-level computational metrics without requiring any external interpreter or runtime dependency.

🌐 **Official Website & Installation Guide**: [https://greenprofiler.github.io](https://greenprofiler.github.io)

---

## Overview

Green Profiler is engineered with a strict **Zero-Dependency Runtime** philosophy. End users, security auditors, and software engineers **do not need** to install a Rust toolchain, Python runtime, Node.js, or PHP on their host machines to profile their systems. The profiler is shipped as a lightweight standalone binary (`greenprofiler` and `gp`).

### Key Features

1. **Zero-Overhead Rust Native Engine:** Compiles directly to native machine code without a Garbage Collector, keeping profiler CPU overhead minimal ($< 0.5\%$) and scanning $> 1,200$ source files in under 5 seconds.
2. **Process-Level I/O Wait Isolation:** Estimates compute energy strictly from active CPU kernel time ($t_{\text{active}} = t_{\text{user}} + t_{\text{system}}$) per target server PID via Windows NT Kernel APIs (`GetProcessTimes`) and Linux `/proc/[PID]/stat`, minimizing distortions caused by network latency or database I/O wait queues.
3. **Calibrated Static Code Quality Inspection:** Evaluates Cyclomatic Complexity (CCN), calibrated 4-tier Maintainability Index (MI Grade A–D), Non-Comment Lines of Code (NCLOC) with adaptive back-end/UI thresholds (plus `--strict` uniform mode), and architectural code smells (_Fat Controller / Large Class_ and pure control-flow _Deep Nesting_).
4. **PHP Runtime Auditing & Native Extension Candidate Detector:** Audits critical PHP extensions (MySQL, OpenSSL, cURL), CPU cycle accelerators (_Zend OPcache_, _PHP JIT Compiler_), and energy-heavy debuggers (_Xdebug_). Automatically detects duplicated or loop-invoked PHP hot-loop functions, ranks them by **Offload Score**, and recommends selective compilation to Native PHP Extensions (`ext-php-rs`, C Zend API, or Zephir) with modeled CPU cycle savings of 30%–75%.
5. **Multi-User Capacity & Energy Simulator:** Projects server behavior across concurrency tiers (`100` to `50,000` concurrent users, plus custom `--users N`), estimating CPU utilization (%), P95 latency (with M/M/c queuing penalties as load approaches saturation), required vCPU cores (sized for 75% target utilization), safe 80% capacity ceiling, monthly electricity usage (kWh & IDR), and carbon footprint ($\text{kgCO}_2\text{e}$).
6. **Green Framework Benchmark & Migration Advisor (Amdahl's Law):** Decomposes project complexity into _Framework Overhead_ ($f_{\text{fw}}$) vs. _Intrinsic Business Logic_ ($f_{\text{logic}}$) using average CCN and projects energy, CPU, and safe concurrent user capacity across **Laravel (PHP-FPM)**, **Node.js (Express/Fastify)**, **Python (FastAPI/Uvicorn)**, **Laravel Octane (FrankenPHP/Swoole)**, **Phalcon PHP**, **Yaf**, **Go (Fiber/Gin) / Rust (Axum)**, **Next.js (App Router SSR)**, **React.js (Pure SPA/Vite)**, **Svelte/SolidJS**, and **CrootJS** (`croot.js.org`) using TechEmpower Round 22 and Krausest JS Benchmark reference coefficients.
7. **Monorepo & Multi-Service Support:** Discovers and benchmarks decoupled full-stack monorepos (e.g., Next.js front-end + Laravel back-end) simultaneously via `services` and `source_dirs`.
8. **Language-Agnostic Web & Mobile Dev Profiling:** Runs outside the target application process. Natively analyzes & benchmarks **Web** (**Node.js**/Next.js/Express/NestJS, **PHP**/Laravel, **Python**/FastAPI/Flask/Django, **Go**, **Rust**) and **Mobile Dev** (**Flutter/Dart**, **React Native/Expo**, **Ionic/Capacitor**, **Android Kotlin/Java**, **iOS Swift**).
9. **Offline-First & NDA-Safe Reporting:** Generates self-contained HTML dashboards and structured JSON reports with embedded offline assets and zero external telemetry, keeping proprietary source code and credentials local.
10. **Automated Cross-Language Route Discovery & Endpoint Aggregation:** Scans source routes across route groups, nested handlers, and file-based routers (skipping parameterized routes during initial suites to avoid HTTP 404 false positives) and consolidates repeated benchmark iterations into single-row averages per endpoint.
11. **Dual CLI Commands & Targeted Filtering:** Supports both canonical `greenprofiler` and short alias `gp`, with `--filter`, `--exclude`, `--strict`, and `--output` flags for side-by-side before/after comparative audits.

---

## Quick Installation (One-Line Script)

Choose your operating system:

### 1. Windows (PowerShell)

```powershell
irm https://greenprofiler.github.io/install/install.ps1 | iex
```

> Automatically installs to `~\.greenprofiler\bin`, adds it to User `PATH`, and configures your PowerShell profile so both `greenprofiler` and `gp` work in every new terminal.

### 2. Windows (Command Prompt / CMD)

```cmd
curl -fsSL https://greenprofiler.github.io/install/install.cmd -o install.cmd && install.cmd && del install.cmd
```

### 3. macOS & Linux (bash / zsh / fish)

```bash
curl -fsSL https://greenprofiler.github.io/install/install.sh | bash
```

> Installs to `~/.greenprofiler/bin`, adds `PATH` export, and injects `alias gp="greenprofiler"` into your shell profile (`.bashrc`, `.zshrc`, or fish config). After installation, run `source ~/.bashrc` (or `~/.zshrc`), or simply open a new terminal.

Once installed, both `greenprofiler` and `gp` are available globally across **PowerShell, CMD, bash, zsh, and fish**:

```bash
gp version        # Green Profiler v1.9.3
gp update         # Check & install the latest version automatically
gp init           # Discover routes & generate greenprofiler.json
gp run            # Energy profiling, code quality & multi-user simulation
gp analyze        # Calibrated static analysis, PHP offload & framework advisor
gp simulate --users 2500 --cores 8
```

> **PowerShell note:** On Windows, PowerShell reserves `gp` as a built-in alias for `Get-ItemProperty`. The installer automatically overrides it in your PowerShell profile by adding `function gp { & greenprofiler @args }`. No manual step needed.

---

## CLI Command Reference

Both `greenprofiler` and `gp` accept identical flags and subcommands:

| Command                  | Alias                             | Arguments & Flags                                                                                                                       | Description                                                                                                                                              |
| :----------------------- | :-------------------------------- | :-------------------------------------------------------------------------------------------------------------------------------------- | :------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `greenprofiler init`     | `gp init`                         | `[--force] [--filter K] [--exclude K]`                                                                                                  | Generate `greenprofiler.json` configuration with automatic route discovery                                                                               |
| `greenprofiler run`      | `gp run`                          | `[config.json] [--strict] [--users N] [--rpu N] [--cores C] [--window S] [--no-open] [--filter K] [--exclude K] [--output file]`        | Run process-level energy profiling, static code quality analysis & multi-user simulation                                                                 |
| `greenprofiler analyze`  | `gp analyze`                      | `[config.json \| dir] [--strict] [--users N] [--rpu N] [--cores C] [--window S] [--no-open] [--filter K] [--exclude K] [--output file]` | Run calibrated static code quality analysis, PHP Extension candidate detection, multi-user projection & Amdahl framework advisor                         |
| `greenprofiler simulate` | `gp simulate` (`sim`, `simulasi`) | `[report.json] [--users N] [--rpu N] [--cores C] [--window S] [--no-open] [--output file]`                                              | Simulate multi-user concurrency load (100–50,000+ users), CPU saturation, P95 latency, monthly kWh & $\text{CO}_2\text{e}$ from an existing audit report |
| `greenprofiler update`   | `gp update` (`upgrade`)           | `[--check]`                                                                                                                             | Check GitHub Releases for a newer version and automatically download & replace local binaries (reports if already on the latest version)                 |
| `greenprofiler routes`   | `gp routes`                       | `[dir] [--limit N] [--filter K] [--exclude K]`                                                                                          | Discover and list valid application routes from source code                                                                                              |
| `greenprofiler detect`   | `gp detect`                       | `[language]`                                                                                                                            | Detect active application server processes, PIDs, and bound ports                                                                                        |
| `greenprofiler ui`       | `gp ui`                           | -                                                                                                                                       | Open the latest HTML report (`greenprofiler_report.html`, `code_quality.html`, or `simulation_report.html`) in your default browser                      |
| `greenprofiler version`  | `gp version` (`-v`, `--version`)  | -                                                                                                                                       | Display version information                                                                                                                              |
| `greenprofiler help`     | `gp help` (`-h`, `--help`)        | -                                                                                                                                       | Show interactive CLI usage guide and available options                                                                                                   |

> **Default report outputs:** `gp run` writes `reports/greenprofiler_report.{html,json}`, `gp analyze` writes `reports/code_quality.{html,json}`, and `gp simulate` writes `reports/simulation_report.{html,json}`. Use `--output <path>` (`-o`) to save comparative snapshots to custom filenames.

---

## Configuration Schema (`greenprofiler.json`)

Example configuration for a full-stack monorepo application:

```json
{
  "project_name": "Fullstack Platform",
  "runtime": "fullstack",
  "base_url": "http://127.0.0.1:8000",
  "services": {
    "frontend": "http://127.0.0.1:3000",
    "backend": "http://127.0.0.1:8000"
  },
  "source_dirs": ["backend/app", "frontend/src"],
  "repeats": 5,
  "cpu_tdp_watts": 15.0,
  "endpoints": [
    {
      "name": "[FE] Dashboard Overview",
      "method": "GET",
      "path": "/admin/dashboard",
      "service": "frontend",
      "url": "http://127.0.0.1:3000/admin/dashboard"
    },
    {
      "name": "[BE] User Data API",
      "method": "GET",
      "path": "/api/users",
      "service": "backend",
      "url": "http://127.0.0.1:8000/api/users"
    }
  ]
}
```

---

## Audit Evaluation Metrics & Calibrated Thresholds

Generated reports evaluate codebases against calibrated engineering thresholds designed for modern full-stack frameworks:

| Metric                                    | Unit / Scale         | Target / Calibrated Threshold                                                                                       | Technical Meaning                                                                                                              |
| :---------------------------------------- | :------------------- | :------------------------------------------------------------------------------------------------------------------ | :----------------------------------------------------------------------------------------------------------------------------- |
| **Compute Energy ($E$)**                  | Joules (J) / kWh     | $< 2.0\text{ J}$ per request                                                                                        | Estimated active CPU compute energy per process ($E = P_{\text{CPU}} \times u_{\text{cpu}} \times t_{\text{active}}$)          |
| **Active CPU Time ($t_{\text{active}}$)** | Seconds (s)          | Workload-dependent                                                                                                  | Pure user + kernel execution time ($t_{\text{user}} + t_{\text{system}}$) isolated from I/O wait                               |
| **Green Efficiency Score**                | 10 – 100             | $\ge 85$ (Optimal)                                                                                                  | Clamped per-endpoint efficiency score derived from total active compute energy ($\text{clamp}(100 - 20 \cdot E,\; 10,\; 100)$) |
| **NCLOC (Adaptive)**                      | Lines / File         | $\le 300$ (Back-End) / $\le 450$ (`.tsx`, `.jsx`, `.vue`, `.svelte`, `.dart` UI); uniform $\le 300$ with `--strict` | Non-Comment Lines of Code; higher UI allowance accommodates declarative templates                                              |
| **CCN**                                   | Integer              | 1–10 (Ideal), 11–20 (Moderate), $> 20$ (High)                                                                       | McCabe Cyclomatic Complexity Number measuring independent control-flow paths                                                   |
| **Maintainability Index (MI)**            | 0 – 100 (Calibrated) | **A:** $\ge 70$ \| **B:** 55–69 \| **C:** 40–54 \| **D:** $< 40$                                                    | SEI-derived maintainability score recalibrated into 4 tiers for sharper technical debt resolution                              |
| **Control-Flow Nesting**                  | Depth Level          | $< 4$ levels (default) / $< 3$ levels (`--strict`)                                                                  | Measures pure control logic (`if`, `for`, `while`, `switch`, `match`, `try/catch`) only—nested JSX markup is not penalized     |
| **Code Smells**                           | Count                | 0 findings                                                                                                          | Architectural smell detections (_Fat Controller / Large Class_ and _Deep Nesting_)                                             |

---

## Energy, Carbon & Amdahl Modeling Methodology

### 1. Process-Level CPU Energy & Carbon Estimation

Green Profiler samples per-process CPU time directly from OS kernel counters (`utime`/`stime` on Linux, `GetProcessTimes` on Windows) over the measured wall-clock window ($t_{\text{wall}}$):

$$t_{\text{active}} = t_{\text{user}} + t_{\text{system}}, \quad u_{\text{cpu}} = \min\!\left(\frac{t_{\text{active}}}{t_{\text{wall}}},\; 1.0\right)$$

$$E_{\text{dynamic}}\text{ (Joule)} = P_{\text{CPU}} \times u_{\text{cpu}} \times t_{\text{active}}$$

$$\text{Carbon Emissions (gCO}_2\text{e)} = \left(\frac{E\text{ (Joule)}}{3{,}600{,}000}\right) \times CI$$

- For static-only projections (`gp analyze` / `gp simulate` from `code_quality.json`), baseline compute energy is estimated from CCN/MI complexity as $E_{\text{static}} = P_{\text{CPU}} \times t_{\text{active}}$.
- Default calibrated processor power ($P_{\text{CPU}}$): **15.0 W** (configurable via `cpu_tdp_watts`).
- Default simulation parameters: **10 req/user**, **60 s** concurrency window, **8 peak hours/day**, Carbon Intensity ($CI$) **850 $\text{gCO}_2\text{e/kWh}$**, and electricity tariff **Rp 1,444.70/kWh**.
- **Power Usage Effectiveness (PUE)** is intentionally excluded because the scope is process-level CPU compute energy rather than total data-center facility energy.

### 2. Amdahl's Law Workload Decomposition

To project cross-framework efficiency and native offloading gains, Green Profiler decomposes baseline compute workload into **Framework Overhead** ($f_{\text{fw}}$) and **Intrinsic Business Logic** ($f_{\text{logic}}$) using a calibrated heuristic linked to average Cyclomatic Complexity ($\overline{\text{CCN}}$):

$$f_{\text{logic}} = \text{clamp}\left(0.25 + \frac{\overline{\text{CCN}}}{45.0};\; 0.25;\; 0.70\right), \quad f_{\text{fw}} = 1 - f_{\text{logic}}$$

$$E_{\text{new}} = E_{\text{baseline}} \times \left(\frac{f_{\text{fw}}}{S_{\text{fw}}} + \frac{f_{\text{logic}}}{S_{\text{logic}}}\right)$$

> For front-end framework comparisons, the framework-tax share is weighted by $0.65 \cdot f_{\text{fw}}$ to reflect client/SSR rendering overhead relative to shared application logic.

### Modeling Scope & Caveats

- **Comparative TDP Model:** Energy calculations use a constant TDP-based power model rather than physical wattmeter or hardware RAPL readings. Results are best interpreted as **comparative metrics** (e.g., before vs. after refactoring) under consistent power assumptions.
- **Projected Simulations:** Multi-user capacity tiers, native PHP extension offload savings (30%–75%), and cross-framework comparisons rely on analytical modeling and synthetic benchmark coefficients—they serve as planning baselines and hypotheses to be validated with controlled load testing, not guaranteed production measurements.

---

## Building & Testing from Source

To compile the binaries directly from source (requires Rust 1.75+):

```bash
git clone https://github.com/greenprofiler/greenprofiler.git
cd greenprofiler
cargo build --release
```

Both release binaries are generated from the same entry point (`Cargo.toml`):

- Windows: `target/release/greenprofiler.exe` and `target/release/gp.exe`
- Linux / macOS: `target/release/greenprofiler` and `target/release/gp`

To run the calibrated audit and simulation test suite:

```bash
cargo test
```

---

## Repository Structure

```
greenprofiler/
├── .github/
│   └── workflows/
│       └── release.yml                     - Automated cross-platform release builder
├── assets/
│   └── logo.png                            - Official Green Profiler branding logo
├── bin/
│   ├── greenprofiler.exe                   - Native Windows release binary
│   └── gp.exe                              - Short-alias Windows release binary
├── install/
│   ├── install.ps1                         - PowerShell installer for Windows
│   ├── install.cmd                         - Command Prompt installer for Windows
│   └── install.sh                          - Shell installer for macOS & Linux
├── src/
│   ├── main.rs                             - Entry point & CLI dispatcher
│   ├── engine.rs                           - ProcessEnergyEngine (Windows FFI / Linux procfs)
│   ├── attributor.rs                       - ModuleAttributor & native TcpStream tracer
│   ├── correlator.rs                       - Energy & code quality correlation engine
│   ├── framework_advisor.rs                - Amdahl's Law green framework benchmark & migration advisor
│   ├── analyzer/                           - Static code quality analyzer (NCLOC, CCN, MI, Smells, PHP offload)
│   ├── cli/                                - Flag parser, filter logic, and interactive help
│   ├── commands/                           - Subcommand implementations (init, run, analyze, simulate, routes, detect)
│   ├── detector/                           - Runtime detector & multi-language route discovery
│   ├── php_auditor/                        - PHP runtime, OPcache/JIT & Xdebug audit module
│   ├── reporter/                           - Structured offline HTML & JSON report generator
│   ├── simulator/                          - Multi-user concurrency, capacity, energy & CO2 simulator
│   └── logo_base64.txt                     - Embedded Base64 logo for offline reports
├── tests/
│   └── calibrated_audit_and_simulation.rs  - Integration tests for calibrated thresholds & simulation
├── examples/                               - Sample configuration files (Laravel, Next.js, FastAPI, Go Fiber)
├── reports/                                - Generated HTML & JSON audit reports
├── Cargo.toml                              - Rust manifest & build targets (greenprofiler, gp)
├── LICENSE                                 - MIT License
└── README.md                               - Project documentation
```

---

## License

This project is licensed under the terms of the [MIT License](LICENSE).
