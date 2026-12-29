> **macscope is now written in Blood.** The active project lives at **[rbalage/macscope-blood](https://github.com/rbalage/macscope-blood)** — same nine tabs, same rootless power, **2.2 MB** binary, **~5 MB** RSS, 21 palettes. This repository keeps the original Rust version for reference.
>
> **New home:** https://rbalage.github.io/macscope-blood/

<div align="center">

<img src="docs/assets/dashboard.png" alt="macscope dashboard" width="100%">

<h1>macscope</h1>

<p><strong>The macOS system monitor your terminal deserves.</strong></p>

<p>macmon-style bar charts with macOS depth: CPU, GPU and ANE power, thermal sensors, Docker, ports and logs —<br>one fast Rust binary. <b>No sudo. No password. No helper.</b></p>

<p>
  <a href="https://rbalage.github.io/macscope/"><b>Product page</b></a> ·
  <a href="#install">Install</a> ·
  <a href="#screenshots">Screenshots</a> ·
  <a href="README.hu.md">Magyar README</a>
</p>

<p>
  <img alt="macOS" src="https://img.shields.io/badge/macOS-Apple%20Silicon%20%7C%20Intel-0a84ff?style=flat-square">
  <img alt="Rust" src="https://img.shields.io/badge/Rust-1.88%2B-b7410e?style=flat-square">
  <img alt="License" src="https://img.shields.io/badge/license-MIT-30d158?style=flat-square">
  <img alt="No sudo" src="https://img.shields.io/badge/sudo-not%20required-bf5af2?style=flat-square">
  <a href="https://github.com/rbalage/macscope/releases"><img alt="downloads" src="https://img.shields.io/github/downloads/rbalage/macscope/total?style=flat-square&color=0a84ff"></a>
</p>

</div>

## Why macscope?

macOS is not Linux: there is no `/proc`, GPU power is hidden behind private frameworks, and most monitors either ask for `sudo` or only show half the picture. macscope brings the btop experience to the Mac without any of that:

- **Rootless power metrics** — CPU / GPU / ANE watts, frequencies, fans and temperatures via [macmon](https://github.com/vladkens/macmon) (IOReport + SMC + IOHID).
- **Macmon-style history bars** — one solid column per sample, fixed axes and softened colors that blend into the chart surface. No noisy grids, no flicker.
- **Nine panels in one window** — dashboard, processes, GPU/ANE, sensors, Docker, services, ports, logs and files.
- **A proper Mac look** — macOS Sonoma palette, SF system colors, traffic-light header, segmented tabs, keycap footer and eighteen themes.
- **Keyboard-first** — everything is one key away. `?` opens the full cheat sheet.
- **Small and fast** — a single ~3 MB binary, ~0.4% idle CPU and ~21 MB RSS.

## Screenshots

| Dashboard | Processes |
|:--:|:--:|
| [<img src="docs/assets/dashboard.png" alt="Dashboard">](docs/assets/dashboard.png) | [<img src="docs/assets/processes.png" alt="Processes">](docs/assets/processes.png) |

| Sensors | GPU / ANE |
|:--:|:--:|
| [<img src="docs/assets/sensors.png" alt="Sensors">](docs/assets/sensors.png) | [<img src="docs/assets/gpu.png" alt="GPU / ANE">](docs/assets/gpu.png) |

| Rootless power | CPU history |
|:--:|:--:|
| [<img src="docs/assets/crop-power.png" alt="Rootless power">](docs/assets/crop-power.png) | [<img src="docs/assets/crop-chart.png" alt="CPU chart">](docs/assets/crop-chart.png) |

More real screenshots and theme previews: **[rbalage.github.io/macscope](https://rbalage.github.io/macscope/)**.

<a id="install"></a>
## Install

Requires **macOS**. Apple Silicon is required for power/fan metrics; everything else also runs on Intel Macs.

**Homebrew (recommended):**

```bash
brew install rbalage/tap/macscope
macscope
```

**Or with Cargo (Rust 1.88+):**

```bash
cargo install --git https://github.com/rbalage/macscope
export PATH="$HOME/.cargo/bin:$PATH"
macscope
```

Cargo installs into `~/.cargo/bin`. If `macscope` is not found after installing, the export line above is the fix; add it to `~/.zshrc` to make it permanent. Homebrew installs the prebuilt Apple Silicon binary and needs no Rust toolchain.

Or build from source:

```bash
git clone https://github.com/rbalage/macscope.git
cd macscope
cargo build --release
./target/release/macscope
```

The first run creates no daemon and asks for no password. Press `?` for the keymap.

## Rootless by design

The usual way to read power on a Mac is `sudo powermetrics` — a password prompt and a root helper. macscope uses **macmon**, a MIT-licensed Rust library that reads IOReport, SMC and IOHID counters in userspace:

- CPU package, GPU and ANE power
- P/E and GPU frequencies
- fan RPM, average CPU/GPU temperatures
- chip and system power totals

GPU utilization and VRAM still come from `ioreg`, battery state from `pmset`, and PMU sensors from IOKit — also without root. If the sampler is unavailable (e.g. on Intel), the panels show `N/A` with the reason instead of asking for a password.

## Panels

| Panel | What it shows |
|---|---|
| **Dashboard** | KPI cards, CPU + per-core load, memory + pressure + top consumers, network, disk I/O, GPU and top processes |
| **Processes** | PID, user, CPU bar, MEM%, RSS, state and command; sort, filter, inspect, SIGTERM / SIGKILL |
| **GPU / ANE** | utilizations, VRAM, power, frequency, Metal driver and a full-height history |
| **Sensors** | battery, PMU temperatures, fans, thermal and rootless power |
| **Docker** | containers, state, stats, start/stop/restart/delete |
| **Services** | `brew services` + `launchctl`, filtering and Apple-service hiding |
| **Ports** | listening TCP/UDP sockets, process mapping, kill |
| **Logs** | live `log stream`, level, predicate, pause, styled macOS log lines |
| **Files** | volume usage and the biggest directories with a cancellable `du` scan |

## Keys

| | |
|---|---|
| `1`–`9`, `Tab`, `Shift+Tab` | switch panels |
| `?` | help |
| `T` | theme picker (18 palettes) |
| `-` / `+` | faster / slower refresh |
| `B` | cycle chart background (`panel` / `terminal` / `subtle` / `dark`) |
| `p` / `R` | pause / refresh now |
| `q` / `Ctrl+C` | quit |

`↑↓`/`j k` select, `Enter` opens details, `/` filters, `K` kills. Docker uses `s`/`t`/`r`/`d`. Logs use `space`, `l`, `f`, `c`. Files use `Enter`, `Backspace`, `d`, `r`.

## Themes

`sonoma` (default) · `sequoia` · `graphite` · `midnight` · `tokyo-night` · `catppuccin` · `gruvbox` · `nord` · `dracula` · `rose-pine` · `kanagawa` · `everforest` · `one-dark` · `solarized-dark` · `amoled` · `amoled-violet` · `amoled-ember` · `mono`

Press `T` anywhere for the live theme picker: `↑`/`↓` (or `j`/`k`) preview instantly, `Enter`/`Esc` keep the selection. The chart surface is independently selectable with `B`; the default `panel` avoids a contrast hole in transparent terminals.

## Configuration

`~/Library/Application Support/macscope/config.toml` — create it with `macscope --init-config`.

```toml
refresh_ms = 1000
theme = "sonoma"
chart_bg = "panel"           # panel | terminal | subtle | dark
hide_root_processes = false
log_level = "error"          # error | default | info | debug
log_predicate = ""           # e.g. 'process == "WindowServer"'
files_root = ""              # empty = $HOME
```

Useful CLI flags:

```bash
macscope --tab processes
macscope --theme sequoia
macscope --snapshot          # render one frame as text
macscope --dump | jq .       # JSON diagnostics
```

## Development

```bash
make          # debug build
make release  # release build
make test     # 27 unit tests
make fmt
```

```text
src/
├── collectors/   system, gpu, power (macmon), battery, docker, services, ports, logs, files
├── ui/           graph (bar charts), widgets, nine panels, modals
├── app.rs        state, keybindings, histories
├── theme.rs      eighteen palettes + chart backgrounds
└── workers.rs    background samplers
```

## Credits

- Rootless Apple Silicon metrics: **[macmon](https://github.com/vladkens/macmon)** (MIT).
- Inspiration: btop, macmon, mactop, and the macOS Human Interface Guidelines.
- Built with Rust, ratatui and crossterm.

## License

MIT — see [LICENSE](LICENSE).
