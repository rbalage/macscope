> **macscope is now written in Blood.** The active project lives at **[rbalage/macscope-blood](https://github.com/rbalage/macscope-blood)** — same nine tabs, same rootless power, **2.2 MB** binary, **~5 MB** RSS, 21 palettes. This repository keeps the original Rust version for reference.
>
> **New home:** https://rbalage.github.io/macscope-blood/

# macscope

**Mindenre kiterjedő, btop-stílusú TUI rendszermonitor macOS-re** – macOS Sonoma ihlette megjelenéssel, macmon-stílusú, lágy színű block bar grafikonokkal és **teljesen rootless** CPU/GPU/ANE teljesítményméréssel. Egyetlen Rust bináris, jelszó és sudo nélkül.

Példa kimenet: [docs/snapshot.txt](docs/snapshot.txt) (140×42-es szöveges snapshot).

**English README:** [README.md](README.md) · **Product page:** [rbalage.github.io/macscope](https://rbalage.github.io/macscope/)

## Dizájn

A cél az volt, hogy ne egy „Linuxos” monitor legyen, hanem otthon érezze magát egy Macen:

- **Sonoma dark paletta** – Apple SF system színek (`#0A84FF`, `#30D158`, `#FF453A`, `#BF5AF2`, `#64D2FF`), rétegezett háttérek, puha lekerekített panelek.
- **Macmon-stílusú bar chartok** – a CPU, GPU, hálózat, disk I/O és a KPI-kártyák tömör block-oszlopokat rajzolnak mint a macmon; a színek a chart hátteréhez keverednek, így lágyabbak. A grafikonok kitöltik a rendelkezésre álló panelmagasságot.
- **Chart surface** – minden grafikon **0–100% tengellyel** (CPU/MEM/GPU) vagy **rate tengellyel** (NET/DISK) fut, 100/50/0 felirattal és 25/50/75 tickekkel, rácspontok nélkül. A plot minden frame-ben explicit törlődik, így nincs „régi pont” maradvány. A háttér `B`-vel váltható: **panel** (alap, nincs kontraszt-lyuk), **terminal** (átlátszik a terminál háttere/transzparenciája), **subtle** (enyhén sötétebb) vagy **dark** (mély plotfelület).
- **Gradiens sávok** – minden meter (CPU magok, memória, disk, hőmérséklet, akkumulátor) cellánként színezett.
- **KPI-strip** – CPU / MEM / POWER / NET kártyák nagy számmal, alfelirattal és mini sparkline-nal.
- **macOS ablak-chrome** – három traffic-light pont, gradiens `◆ macscope` wordmark, kapszula-státuszok, élő pulzáló LIVE pont.
- **Szegmentált tab-bar** – ikonok, aktív tab kiemelés, adaptive rövid/ számokra váltó mód keskeny terminálnál.
- **Keycap footer** – billentyű-kapszulák, jobb oldalon téma és státusz.
- **Zebra táblák, státusz-pillek, kék kiválasztás** – processzek, konténerek, szolgáltatások, portok.
- **Színezett macOS log-sorok** – típus-badge (ERROR/FAULT/INFO/DEBUG), időbélyeg, process, üzenet.
- **18 téma** – `T` megnyitja a témaválasztót, a nyilakkal azonnal előnézhető; a startup téma a configban állítható.

## Mit tud?

| Panel | Adatok | Root kell? |
|---|---|---|
| **Dashboard** | KPI-kártyák, CPU összesítve + magonként, memória + pressure + top memória processzek, hálózat (dual bar), disk I/O és kötetek, GPU, top processzek | nem |
| **Processes** | PID, user, CPU bar, MEM%, RSS, státusz, parancs; rendezés, szűrés, részletek, SIGTERM/SIGKILL | nem |
| **GPU / ANE** | GPU utilization (device/renderer/tiler), VRAM, GPU/ANE fogyasztás és frekvencia rootless (macmon) | nem |
| **Sensors** | akkumulátor, 20+ PMU hőmérséklet, ventilátorok, CPU/GPU/ANE teljesítmény – mind rootless | nem |
| **Docker** | konténerek, state-pillek, CPU-sáv, MEM, portok; start/stop/restart/delete | nem |
| **Services** | `brew services` + `launchctl list`, státuszpontok, szűrés, Apple szolgáltatások elrejtése | nem |
| **Ports** | listening TCP/UDP portok, process–port mapping, proto-pillek, kill | nem |
| **Logs** | élő `log stream`, szintváltás, predicate, pause, színezett macOS log-sorok | nem |
| **Files** | kötetek + `du` alapú legnagyobb könyvtárak, gradiens méret-sávok, drill-down | nem |

A TUI 80×24 alatt nem indul el; 120×42 felett mutat mindent egyszerre. A layout adaptive: KPI-strip csak elég magas terminálnál jelenik meg.

## Telepítés

**Homebrew (ajánlott):**

```bash
brew install rbalage/tap/macscope
macscope
```

**Vagy Cargo-val (Rust 1.88+):**

```bash
cargo install --git https://github.com/rbalage/macscope
export PATH="$HOME/.cargo/bin:$PATH"
macscope
```

A Cargo a `~/.cargo/bin` mappába telepít. Ha a `macscope` nem található, a fenti `export` a megoldás; tartósan a `~/.zshrc`-be írd be. A Homebrew az Apple Silicon binaryt telepíti, Rust nélkül.

Forrásból:

```bash
git clone https://github.com/rbalage/macscope.git
cd macscope
cargo build --release
./target/release/macscope
```

Követelmény: **macOS** (Apple Silicon vagy Intel), 24-bit színű terminál (Terminal.app, iTerm2, Ghostty, WezTerm, Kitty) és monospace font (Menlo, SF Mono, JetBrains Mono, Fira Code). Forrásból való buildhez **Rust 1.88+** is kell.
Opcionális: Docker/Colima a Docker panelhez, Homebrew a services panelhez.

### Első indítás

```bash
macscope --init-config          # példakonfig létrehozása
macscope --snapshot             # egy frame kirajzolása szövegként (TUI nélkül)
macscope --dump | jq .          # egy JSON pillanatkép minden collectorról
macscope --tab processes        # adott tabon indulás
macscope --theme sequoia        # téma felülírása
```

A konfig helye: `~/Library/Application Support/macscope/config.toml`.

```toml
refresh_ms = 1000
theme = "sonoma"             # sonoma | sequoia | graphite | midnight | tokyo-night | catppuccin | gruvbox | nord | dracula | rose-pine | kanagawa | everforest | one-dark | solarized-dark | amoled | amoled-violet | amoled-ember | mono
chart_bg = "panel"           # panel | terminal | subtle | dark (B billentyű is váltja)
hide_root_processes = false
log_level = "error"          # error | default | info | debug
log_predicate = ""           # pl. 'process == "WindowServer"'
files_root = ""              # üres = $HOME
```

## Témák

| Téma | Hangulat |
|---|---|
| `sonoma` *(default)* | macOS Sonoma dark, SF-blue accent, semleges szürkék |
| `sequoia` | mély navy + aurora teal/lila/rózsaszín |
| `graphite` | monokróm, profi „Pro app” érzés |
| `midnight` | sötét indigó, GitHub-szerű kék/zöld |
| `tokyo-night` | klasszikus kék-lila éjszakai |
| `catppuccin` | lágy pasztell mocha |
| `gruvbox` | meleg retro |
| `nord` | hideg skandináv |
| `amoled` | igazi fekete háttér, macOS kék |
| `amoled-violet` | igazi fekete, lila |
| `amoled-ember` | igazi fekete, borostyán |
| `dracula` | klasszikus sötét, élénk lila |
| `rose-pine` | lágy rózsa-fekete |
| `kanagawa` | japán ihletésű, mély kék |
| `everforest` | erdei zöld |
| `one-dark` | Atom One Dark |
| `solarized-dark` | klasszikus Solarized |
| `mono` | szín nélküli, ANSI-barát |

A `T` bármelyik panelen megnyitja a témaválasztót; a nyilakkal azonnal előnézhető, Enter/Esc megtartja. A startup téma a configban állítható.

## Billentyűk

| | |
|---|---|
| `1`–`9`, `Tab`, `Shift+Tab` | tab váltás |
| `?` | súgó |
| `T` | témaválasztó (18 paletta) |
| `B` | chart-háttér váltása (panel / terminal / subtle / dark) |
| `p` | frissítés szüneteltetése |
| `-` / `+` | gyorsabb / lassabb refresh (250 ms – 5 s) |
| `R` | azonnali frissítés |
| `q` / `Ctrl+C` | kilépés |

**Processes:** `↑↓`/`j k`, `PgUp/PgDn`, `Enter` részletek, `s` rendezési szempont, `o` irány, `/` vagy `f` szűrő, `x` szűrő törlése, `K` kill (megerősítés; `y` = SIGTERM, `x` = SIGKILL).

**Docker:** `↑↓`, `Enter` részletek, `s` start, `t` stop, `r` restart, `d` delete (megerősítés).

**Services:** `↑↓`, `Enter` részletek, `/` szűrő, `a` Apple szolgáltatások ki/be.

**Ports:** `↑↓`, `/` szűrő, `t` TCP/UDP/ALL, `K` kill.

**Logs:** `space` pause/follow, `l` szint (`error → default → info → debug`), `f` predicate, `j k`/`PgUp PgDn` scroll, `g/G`, `c` törlés.

**Files:** `↑↓`, `Enter` belépés, `Backspace` szülő, `d` útvonal, `r` újraszkennelés.

## Rootless teljesítmény (macmon)

Nincs sudo, nincs jelszó, nincs `powermetrics`. A CPU/GPU/ANE fogyasztást, a P/E és GPU frekvenciát, a ventilátorokat és az átlaghőmérsékleteket a **[macmon](https://github.com/vladkens/macmon)** Rust library olvassa (MIT), IOReport + SMC + IOHID privát API-kon keresztül – ugyanaz az adatforrás, amit a mactop/macmon használ.

- Apple Siliconon ez alapból működik; a macOS 27 CLPC-workaround is benne van.
- Intel Macen a power/ANE adatok nem elérhetők, de a GPU utilization, VRAM, battery és a többi panel működik.
- A GPU utilization/VRAM továbbra is `ioreg`-ből jön, a battery `pmset`-ből, a PMU hőmérsékletek pedig sysinfo/IOHID-ból – szintén root nélkül.
- Ha a sampler nem indul el, a panelek `N/A`-t és a hiba okát mutatják, nem kérnek jelszót.

## Architektúra

```
src/
├── main.rs              event loop, --dump / --snapshot
├── app.rs               állapot, keybindingek, tabok, timeline-ek
├── workers.rs           háttér-samplerek (GPU, docker, services, ports, files)
├── collectors/
│   ├── system.rs        sysinfo + vm_stat + sysctl (CPU, mem, disk, net, procs)
│   ├── gpu.rs           ioreg IOAccelerator parser (root nélkül)
│   ├── power.rs         rootless macmon sampler (IOReport/SMC/IOHID)
│   ├── battery.rs       pmset
│   ├── docker.rs        docker ps / docker stats
│   ├── services.rs      launchctl list + brew services --json
│   ├── ports.rs         lsof
│   ├── logs.rs          log stream (saját process group, tiszta kilépés)
│   └── files.rs         du -x -d 1, megszakítható process group, generáció-számláló
├── ui/
│   ├── graph.rs         saját BarGraph / DualBarGraph / MiniBars
│   ├── widgets.rs       gradiens meter, panelek, pills, keycaps
│   └── …                dashboard, processes, gpu, sensors, docker, services,
│                        ports, logs, files, help/modals
├── config.rs / theme.rs / format.rs / event.rs
```

- A UI csak akkor rajzol, ha változott valami (1 fps + események), ezért idle-ben olcsó.
- A process-tábla csak a látható ablakot rendereli (nem 700 sort minden frame-ben).
- A lassú/privilegizált collectorok külön threaden futnak és csatornán küldenek eseményt.
- A `log stream` és a `du` saját process groupban fut; kilépéskor a teljes csoport SIGTERM-et kap. A power sampler egy tiszta Rust thread, nem indít processzt.
- A `--dump` JSON és a `--snapshot` szöveges mód CI/teszteléshez használható.

Mért lábnyom a fejlesztői gépen (M1 Pro, release build, 140×42, GPU/dashboard és Processes tab):
**~0.4% CPU medián (0.0–0.7%), ~21 MB RSS**, 2.9 MB bináris. Induláskor rövid, egyszeri gyűjtés van; a log stream csak a Logs tab megnyitásakor indul.

## Adatforrások

- **CPU / memória / processzek:** `sysinfo` (macOS-en libproc/host_statistics), `vm_stat`, `sysctl`
- **Memórianyomás:** `kern.memorystatus_vm_pressure_level` (Normal / Warning / Critical)
- **Hálózat / disk:** `sysinfo` (getifaddrs, statfs, IOKit/Ethernet statisztikák) + interface IP
- **GPU:** `ioreg -r -d 1 -c IOAccelerator` → `PerformanceStatistics`
- **Fogyasztás / frekvencia / fan / átlaghőmérséklet:** `macmon` crate (IOReport + SMC + IOHID, rootless)
- **Hőmérséklet:** sysinfo Components (AppleSMC/IOHID) + macmon átlagok, root nélkül
- **Docker:** Docker CLI; **Services:** `launchctl`, `brew services`; **Ports:** `lsof`; **Logs:** `log stream`

## Ismert korlátok

- Apple Silicon szükséges a CPU/GPU/ANE power, frekvencia és fan metrikákhoz; Intel Macen ezek `N/A`-k, a többi panel működik.
- Nincs per-process GPU/ANE bontás; a macmon SoC-szintű adatokat ad.
- A `du` alapú Files szkennelés nagy könyvtáron (pl. `$HOME`) sokáig fut; közben `scanning…` látszik, az új szkennelés/kilépés megszakítja, a stale eredményeket generáció-számláló dobja el.
- A Docker panel 8 mp-enként próbálkozik; ha a daemon áll, a hibaüzenet mellett `colima start` / `open -a Docker` tippet mutat.
- A log stream `default` szinten nagyon zajos lehet; az alapértelmezett `error` szint használható.
- A súgó 24 soros terminálnál a legalacsonyabb felbontáson még elfér, de a legjobb 100×30 felett.

## Fejlesztés

```bash
make            # debug build
make release    # release build
make test       # unit tesztek (parserok, formázás, bar render, színek)
make run        # futtatás
make fmt        # rustfmt
```

Új collector hozzáadása: `src/collectors/<név>.rs` + `collectors/mod.rs`, küldj `AppEvent`-et a `workers.rs`-ből, add hozzá a state-et az `app.rs`-ben és a panelt az `ui/` alatt. Új vizuális elem: `ui/graph.rs` vagy `ui/widgets.rs`.

## Licenc

MIT – lásd [LICENSE](LICENSE).
