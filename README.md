# nvda-pwr-notif

Small systray background utility that shows the **current NVIDIA GPU power limit** in watts,
for **laptop discrete NVIDIA GPUs on Linux**.

The icon itself is a bold pixel rendering of the current limit (e.g. `90`),
so the value is visible without opening anything. Red digits mean the limit is stuck below
the factory default; white digits mean it is normal. The tooltip shows the model, the current,
maximum, and default limits, which makes a "stuck at low power" state obvious at a glance.
While the limit stays low in a scenario where it should not be, the app also reminds you with
a desktop notification every 5 minutes.

## Requirements

- Linux with a D-Bus session bus and a tray host (StatusNotifierItem):
  - KDE Plasma: works out of the box
  - GNOME: needs the "AppIndicator and KStatusNotifierItem Support" extension
  - other DEs: anything that provides a StatusNotifierItem host
- NVIDIA laptop discrete GPU with the proprietary driver (`nvidia-smi` present)

## Install (online)

```sh
curl -fsSL https://raw.githubusercontent.com/cptodix/nvda-pwr-notif/main/install.sh | sh
```

The installer:

1. downloads the latest prebuilt release for your architecture (falls back to
   building from source if no release matches and `cargo`/`git` are available)
2. installs the binary to `~/.local/bin/nvda-pwr-notif` (override with `BIN_DIR`)
3. writes `~/.config/systemd/user/nvda-pwr-notif.service`
4. enables and starts the service (`systemctl --user`)

The service runs with `Nice=10`, a `MemoryMax=100M` cap, and `Restart=on-failure`.

## Build from source

```sh
cargo build --release
# binary: target/release/nvda-pwr-notif
```

Run it inside your desktop session (it needs the session D-Bus bus):

```sh
./target/release/nvda-pwr-notif
```

## Usage

- **Icon**: current power limit in watts, rendered with a built-in bold pixel font.
  - **White digits** = normal: the limit is at or above the GPU's factory default
  - **Red digits** = low: the limit is stuck below the factory default (the warning case)
  - `!` = error (nvidia-smi missing, driver error, limit reported N/A)
  - `?` = GPU model could not be verified as a laptop GPU (see scope below)
- **Tooltip**: `RTX 3070 Laptop: 95 W (max 115 W, default 80 W)` — one entry per GPU.
- **Menu** (right-click, depending on your DE):
  - the top (greyed out) line shows which GPU model is being monitored
  - *Refresh interval*: 1 / 3 / 5 minutes (default 5). The choice is persisted to
    `~/.config/nvda-pwr-notif/config.toml`.
  - *Refresh now*: poll immediately.
  - *Quit*.

The refresh loop is a plain sleeping thread; `nvidia-smi` is only invoked on each tick,
so CPU usage is effectively zero. A separate thread evaluates the notification conditions
every 5 minutes. No GTK, no async runtime — the tray backend is a
pure-D-Bus StatusNotifierItem client.

## Notifications

While the power limit is **low**, the app posts a desktop notification every 5 minutes
(independently of the tray refresh interval), but only when **all** of these hold:

- AC power is connected (`/sys/class/power_supply` Mains, `online`)
- the system power profile is **Performance** (`org.freedesktop.UPower.PowerProfiles`)
- battery charge is above 50%
- the current power limit is below the GPU's factory default

Example content: `GPU power limit is low` / `RTX 3070 Laptop GPU: 25 W (default 80 W),
on AC power in Performance mode`. Delivery uses the standard desktop notification service
(`org.freedesktop.Notifications`), so any desktop that provides one works.

## Scope and color states

Scope is **laptop discrete NVIDIA GPUs only**: a GPU is in scope when its `nvidia-smi`
product name contains "Laptop" (NVIDIA's own naming for mobile chips). Names without
that marker show the `?` state instead of a value. Note that pre-Ampere laptop GPUs
(GTX 10/16, RTX 20, old Quadro) report bare names that are indistinguishable from
desktop cards through `nvidia-smi`, so they show the `?` state.

The icon color encodes the limit state. The driver reports a `Default Power Limit`
per GPU (the factory baseline); when the **Current Power Limit** is below that
default, the digits turn **red** — the "limit stuck low" warning this tool exists
for. Otherwise they stay **white**. The default is also shown in the tooltip.

## Verification checklist

1. `cargo run --release` in a desktop session → tray icon appears, digits match
   `nvidia-smi -q -d POWER` ("Current Power Limit")
2. tooltip shows model + current/max/default watts; digits are white when the current
   limit is at/above the default, red when it is below
3. menu → *Refresh interval* → 1 min; restart the app → the 1 min entry is checked
   and `~/.config/nvda-pwr-notif/config.toml` contains `interval_minutes = 1`
4. error state: run with `env PATH=/nonexistent ./target/release/nvda-pwr-notif`
   → `!` icon and "nvidia-smi not found" tooltip
5. footprint: `ps -o rss,pcpu -p $(pgrep -f nvda-pwr-notif)`
6. notification: with a low limit, AC connected, the Performance profile and battery
   above 50%, a desktop notification appears within 5 minutes and repeats every 5 minutes

## Troubleshooting

- No icon on GNOME: install/enable the AppIndicator extension
- Service problems: `journalctl --user -u nvda-pwr-notif.service`
- `nvidia-smi` fails: check `nvidia-smi` manually; the app shows the driver's error
  message in the tooltip

## Windows

Planned but not implemented. The GPU data source sits behind a small module
(`src/power.rs`) so a Windows implementation can slot in without touching the rest.