mod config;
mod icon;
mod notify;
mod power;
mod system;
mod tray;

use std::sync::mpsc::{Receiver, RecvTimeoutError, channel};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::Duration;

use crossbeam_channel::{Receiver as CrossReceiver, select};
use tray_icon::menu::MenuEvent;
use tray_icon::TrayIconBuilder;

enum Cmd {
    SetInterval(u64),
    Refresh,
}

enum WorkerMsg {
    Reading(Vec<power::GpuInfo>),
    Error(String),
}

#[derive(PartialEq, Clone, Copy)]
enum PowerLevel {
    Low,
    Normal,
}

#[derive(PartialEq, Clone)]
enum IconState {
    Value(u32, PowerLevel),
    Error,
    Unknown,
}

#[derive(Clone)]
struct LowInfo {
    name: String,
    current: f32,
    default: f32,
}

struct UiState {
    icon: IconState,
    tooltip: String,
}

fn main() {
    if std::env::args()
        .skip(1)
        .any(|arg| arg == "--version" || arg == "-V")
    {
        println!("nvda-pwr-notif {}", env!("CARGO_PKG_VERSION"));
        return;
    }

    let cfg = config::Config::load();

    let (cmd_tx, cmd_rx) = channel::<Cmd>();
    let (worker_tx, worker_rx) = crossbeam_channel::unbounded::<WorkerMsg>();

    thread::Builder::new()
        .name("power-poll".into())
        .spawn(move || poll_worker(cmd_rx, worker_tx, cfg.interval_minutes))
        .expect("failed to spawn polling thread");

    let low: Arc<Mutex<Option<LowInfo>>> = Arc::default();
    let notify_low = Arc::clone(&low);
    thread::Builder::new()
        .name("notify-check".into())
        .spawn(move || notify_worker(notify_low))
        .expect("failed to spawn notification thread");

    let tray_menu = tray::build(cfg.interval_minutes);
    let tray = TrayIconBuilder::new()
        .with_icon(icon::marker('?'))
        .with_tooltip("nvda-pwr-notif: starting")
        .with_menu(Box::new(tray_menu.menu))
        .build()
        .expect("failed to create tray icon; is a D-Bus session bus running?");

    let menu_rx: CrossReceiver<MenuEvent> = MenuEvent::receiver().clone();
    let mut state = UiState {
        icon: IconState::Unknown,
        tooltip: String::new(),
    };

    loop {
        select! {
            recv(&worker_rx) -> msg => {
                let msg = match msg {
                    Ok(m) => m,
                    Err(_) => break,
                };
                let (icon, tooltip) = match msg {
                    WorkerMsg::Reading(gpus) => {
                        if let Some(g) = gpus.first()
                            && tray_menu.gpu_item.text() != g.name
                        {
                            tray_menu.gpu_item.set_text(&g.name);
                        }
                        *low.lock().unwrap() = low_info(&gpus);
                        format_reading(&gpus)
                    }
                    WorkerMsg::Error(e) => {
                        *low.lock().unwrap() = None;
                        (IconState::Error, e)
                    }
                };
                if icon != state.icon {
                    let img = match &icon {
                        IconState::Value(w, level) => icon::digits(*w, *level),
                        IconState::Error => icon::marker('!'),
                        IconState::Unknown => icon::marker('?'),
                    };
                    let _ = tray.set_icon(Some(img));
                    state.icon = icon;
                }
                if tooltip != state.tooltip {
                    let _ = tray.set_tooltip(Some(&tooltip));
                    state.tooltip = tooltip;
                }
            }
            recv(&menu_rx) -> ev => {
                let ev = match ev {
                    Ok(e) => e,
                    Err(_) => break,
                };
                match ev.id.0.as_str() {
                    "refresh" => {
                        let _ = cmd_tx.send(Cmd::Refresh);
                    }
                    "quit" => break,
                    id if id.starts_with("interval-") => {
                        if let Ok(minutes) = id["interval-".len()..].parse::<u64>() {
                            let _ = cmd_tx.send(Cmd::SetInterval(minutes));
                            config::Config { interval_minutes: minutes }.save();
                            for (i, item) in tray_menu.interval_items.iter().enumerate() {
                                item.set_checked(tray::INTERVAL_MINUTES[i] == minutes);
                            }
                        }
                    }
                    _ => {}
                }
            }
        }
    }
}

fn poll_worker(
    cmd_rx: Receiver<Cmd>,
    tx: crossbeam_channel::Sender<WorkerMsg>,
    interval_minutes: u64,
) {
    let mut interval = Duration::from_secs(interval_minutes);
    loop {
        let msg = match power::poll() {
            Ok(gpus) => WorkerMsg::Reading(gpus),
            Err(e) => WorkerMsg::Error(e),
        };
        if tx.send(msg).is_err() {
            break;
        }
        match cmd_rx.recv_timeout(interval) {
            Ok(Cmd::SetInterval(m)) => interval = Duration::from_secs(m),
            Ok(Cmd::Refresh) => {}
            Err(RecvTimeoutError::Timeout) => {}
            Err(RecvTimeoutError::Disconnected) => break,
        }
    }
}

fn notify_worker(low: Arc<Mutex<Option<LowInfo>>>) {
    let mut delay = Duration::from_secs(5);
    loop {
        thread::sleep(delay);
        delay = Duration::from_secs(300);
        let info = low.lock().unwrap().clone();
        if let Some(info) = info
            && system::ac_online()
            && system::battery_percent().is_some_and(|soc| soc > 50)
            && system::performance_profile()
        {
            let _ = notify::send(
                "GPU power limit is low",
                &format!(
                    "{}: {} W (default {} W), on AC power in Performance mode",
                    info.name,
                    fmt_watts(info.current),
                    fmt_watts(info.default)
                ),
            );
        }
    }
}

fn is_laptop(name: &str) -> bool {
    name.to_lowercase().contains("laptop")
}

fn low_info(gpus: &[power::GpuInfo]) -> Option<LowInfo> {
    let gpu = gpus.first()?;
    if !is_laptop(&gpu.name) {
        return None;
    }
    let (Some(current), Some(default)) = (gpu.current_limit_w, gpu.default_limit_w) else {
        return None;
    };
    (current < default).then(|| LowInfo {
        name: gpu.name.clone(),
        current,
        default,
    })
}

fn format_reading(gpus: &[power::GpuInfo]) -> (IconState, String) {
    if gpus.is_empty() {
        return (IconState::Error, "no NVIDIA GPUs reported by nvidia-smi".into());
    }

    let g = &gpus[0];
    if !is_laptop(&g.name) {
        return (IconState::Unknown, format!("{}: not a laptop GPU", g.name));
    }

    match g.current_limit_w {
        Some(w) => {
            let level = match g.default_limit_w {
                Some(default) if w < default => PowerLevel::Low,
                _ => PowerLevel::Normal,
            };
            let lines: Vec<String> = gpus.iter().map(format_gpu_line).collect();
            (IconState::Value(w.floor() as u32, level), lines.join(" | "))
        }
        None => (IconState::Error, format!("{}: power limit unavailable", g.name)),
    }
}

fn format_gpu_line(g: &power::GpuInfo) -> String {
    let Some(w) = g.current_limit_w else {
        return format!("{}: limit N/A", g.name);
    };
    let mut line = format!("{}: {} W", g.name, fmt_watts(w));
    if let Some(max) = g.max_limit_w {
        line.push_str(&format!(" (max {} W", fmt_watts(max)));
        if let Some(default) = g.default_limit_w {
            line.push_str(&format!(", default {} W", fmt_watts(default)));
        }
        line.push(')');
    }
    line
}

fn fmt_watts(w: f32) -> String {
    if w.fract() == 0.0 {
        format!("{}", w as u32)
    } else {
        format!("{w:.1}")
    }
}