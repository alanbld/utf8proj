<div align="center">
  <img src="docs/logos/logo.svg" alt="utf8proj" width="400">

  # utf8proj

  **Explainable, deterministic project scheduling from plain text.**<br>
  CLI + LSP + WebAssembly — schedules you can read, diff, and trust.
</div>

<p align="center">
  <a href="https://github.com/alanbld/utf8proj/actions"><img src="https://github.com/alanbld/utf8proj/actions/workflows/ci.yml/badge.svg" alt="Build"></a>
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-MIT%2FApache--2.0-blue.svg" alt="License"></a>
  <a href="https://www.rust-lang.org/"><img src="https://img.shields.io/badge/rust-1.75%2B-orange.svg" alt="Rust"></a>
  <a href="https://alanbld.github.io/utf8proj/"><img src="https://img.shields.io/badge/demo-try%20now-brightgreen.svg" alt="Demo"></a>
</p>

<p align="center">
  <strong><a href="https://alanbld.github.io/utf8proj/">🚀 Try the Interactive Demo</a></strong> — no install, runs in your browser
</p>

<table align="center">
  <tr>
    <td align="center">
      <a href="https://youtu.be/rp5juOZq1J0?si=cG9Q81jB3y7hFusB">
        <img src="https://img.youtube.com/vi/rp5juOZq1J0/mqdefault.jpg" alt="utf8proj overview" width="320">
      </a>
      <br>
      <sub>▶️ 10-min Overview</sub>
    </td>
    <td align="center">
      <a href="https://www.youtube.com/watch?v=c8BVzJjnp0A">
        <img src="https://img.youtube.com/vi/c8BVzJjnp0A/mqdefault.jpg" alt="utf8proj deep dive" width="320">
      </a>
      <br>
      <sub>▶️ Deep Dive: Architecture & Design</sub>
    </td>
  </tr>
</table>
<p align="center"><sub>AI-generated with NotebookLM</sub></p>

---

## Why utf8proj?

- **Explainable** — Every scheduling decision has a traceable diagnostic code. No black boxes.
- **Deterministic** — Same input always produces the same output. Perfect for CI/CD and audits.
- **Git-friendly** — Plain text `.proj` files you can diff, review, and version control.

---

## Installation

### Download Binary (Recommended)

**Linux:**
```bash
curl -LO https://github.com/alanbld/utf8proj/releases/latest/download/utf8proj-v0.10.0-x86_64-unknown-linux-gnu.tar.gz
tar xzf utf8proj-v0.10.0-x86_64-unknown-linux-gnu.tar.gz
sudo mv utf8proj /usr/local/bin/
```

**macOS (Apple Silicon):**
```bash
curl -LO https://github.com/alanbld/utf8proj/releases/latest/download/utf8proj-v0.10.0-aarch64-apple-darwin.tar.gz
tar xzf utf8proj-v0.10.0-aarch64-apple-darwin.tar.gz
sudo mv utf8proj /usr/local/bin/
```

**macOS (Intel):**
```bash
curl -LO https://github.com/alanbld/utf8proj/releases/latest/download/utf8proj-v0.10.0-x86_64-apple-darwin.tar.gz
tar xzf utf8proj-v0.10.0-x86_64-apple-darwin.tar.gz
sudo mv utf8proj /usr/local/bin/
```

**Windows (PowerShell):**
```powershell
Invoke-WebRequest -Uri "https://github.com/alanbld/utf8proj/releases/latest/download/utf8proj-v0.10.0-x86_64-pc-windows-msvc.zip" -OutFile utf8proj.zip
Expand-Archive utf8proj.zip -DestinationPath .
```

### Build from Source (Rust users)

```bash
cargo install utf8proj-cli
```

### Verify Installation

```bash
utf8proj --version
# utf8proj 0.10.0
```

---

## Quick Start (60 seconds)

**1. Create `example.proj`:**

```proj
project "Sprint 1" { start: 2025-02-01 }

resource dev "Developer" { rate: 850/day }

task design "Design" { effort: 3d, assign: dev }
task build "Build" { effort: 5d, assign: dev, depends: design }
milestone done "Done" { depends: build }
```

**2. Run:**

```bash
utf8proj schedule example.proj
```

**3. Or try instantly in the browser:** [alanbld.github.io/utf8proj](https://alanbld.github.io/utf8proj/)

### Ready-first resource leveling

```bash
utf8proj schedule example.proj --leveling --leveling-strategy ready-first
```

Ready-first books the earliest available slot among tasks whose predecessors have been scheduled. Ties follow the order in the project file. A positive-duration task occupies its finish day. A milestone can release its successors on the same day.

Ready-first supports flat, unstarted tasks with up to one concrete resource per task. All resources use the project calendar. Plans that require task constraints, progress tracking, nested groups, separate resource calendars, or resource leave produce a scheduling error.

The leveled schedule supplies the planned and forecast dates. Early and late CPM dates and the critical path describe the calculation before leveling. The slot search uses the same working-day limit as legacy leveling. Use `--max-delay-factor` to cap the resulting duration.

---

## What You Get

| Component | Purpose |
|-----------|---------|
| `utf8proj` CLI | Schedule, validate, render Gantt charts |
| `utf8proj-lsp` | IDE support: hover, go-to-definition, diagnostics |
| WASM Playground | Browser-based scheduling with live preview |
| Renderers | HTML, SVG, Mermaid, PlantUML, Excel (XLSX) |

### Scheduling & Analysis
- **CPM Scheduling** — Critical path with FS/SS/FF/SF dependencies and lag
- **Resource Leveling** — Deterministic conflict resolution with audit trail
- **Calendar-Aware** — Working days, weekends, holidays with impact analysis
- **Temporal Regimes** — Work, Event, Deadline modes control date handling
- **Progress Tracking** — Status date, remaining duration, earned value (SPI)
- **Focus View** — Filter large Gantt charts by task prefix

### 40+ Diagnostic Codes
Every decision is explained:
- **E***: Errors (circular deps, infeasible constraints)
- **W***: Warnings (overallocation, wide cost ranges)
- **L***: Leveling decisions (L001-L004)
- **C***: Calendar impact (C001-C023)
- **P***: Progress tracking (P005-P006)
- **R***: Temporal regimes (R001-R005)

---

## CLI Examples

```bash
# Validate (fast, CI-friendly)
utf8proj check project.proj --strict

# Schedule with leveling
utf8proj schedule -l project.proj

# Interactive HTML Gantt
utf8proj gantt project.proj -o timeline.html -f html

# Excel workbook with calendar analysis
utf8proj gantt project.proj -o report.xlsx -f xlsx --include-calendar

# Focus on specific tasks
utf8proj gantt project.proj -o backend.html -f html --focus="backend"
```

---

## Library Usage

```rust
use utf8proj_core::{Project, Task, Resource, Duration, Scheduler};
use utf8proj_solver::CpmSolver;

let mut project = Project::new("My Project");
project.start = chrono::NaiveDate::from_ymd_opt(2025, 2, 1).unwrap();
project.tasks = vec![
    Task::new("design").effort(Duration::days(5)),
    Task::new("build").effort(Duration::days(10)).depends_on("design"),
];

let solver = CpmSolver::with_leveling();
let schedule = solver.schedule(&project)?;
println!("Critical path: {:?}", schedule.critical_path);
```

---

## Documentation

| Document | Purpose |
|----------|---------|
| [Quick Reference](QUICK_REFERENCE.md) | DSL syntax cheat sheet |
| [Grammar Spec](docs/GRAMMAR.md) | Complete `.proj` syntax |
| [Diagnostics](docs/DIAGNOSTICS.md) | All diagnostic codes |
| [Temporal Regimes](docs/rfc/RFC-0012-TEMPORAL-REGIMES.md) | Work/Event/Deadline scheduling modes |
| [Editor Setup](docs/EDITOR_SETUP.md) | VS Code, Neovim, Vim, Zed |
| [Explainability Manifesto](docs/EXPLAINABILITY.md) | Design philosophy |

---

## Comparison

| Feature | utf8proj | TaskJuggler | MS Project |
|---------|----------|-------------|------------|
| File Format | Text (.proj) | Text (.tjp) | Binary (.mpp) |
| Version Control | Excellent | Good | Poor |
| Explainability | First-class | Limited | None |
| Resource Leveling | Deterministic | Optimizer | Black box |
| License | MIT/Apache-2.0 | GPL-2.0 | Commercial |
| Single Binary | Yes | No (Ruby) | No |

---

## Development

```bash
git clone https://github.com/alanbld/utf8proj
cd utf8proj
cargo build --workspace
cargo test --workspace
```

---

## License

Licensed under [MIT](LICENSE-MIT) or [Apache-2.0](LICENSE-APACHE), at your option.

---

<div align="center">
  <sub>Built with Rust. Designed for transparency.</sub>
</div>
