use tray_icon::menu::{CheckMenuItem, MenuItem, Menu, MenuId, PredefinedMenuItem, Submenu};

pub const INTERVAL_MINUTES: [u64; 3] = [1, 3, 5];

pub struct TrayMenu {
    pub menu: Menu,
    pub interval_items: Vec<CheckMenuItem>,
    pub gpu_item: MenuItem,
}

pub fn build(initial_interval_minutes: u64) -> TrayMenu {
    let menu = Menu::new();

    let gpu_item = MenuItem::new("detecting…", false, None);
    menu.append(&gpu_item).expect("append gpu item");
    let version_item = MenuItem::new(
        format!("Version {}", env!("CARGO_PKG_VERSION")),
        false,
        None,
    );
    menu.append(&version_item).expect("append version item");
    menu.append(&PredefinedMenuItem::separator()).expect("append gpu separator");

    let interval_items: Vec<CheckMenuItem> = INTERVAL_MINUTES
        .iter()
        .map(|m| {
            CheckMenuItem::with_id(
                MenuId::new(format!("interval-{m}")),
                format!("{m} min"),
                true,
                *m == initial_interval_minutes,
                None,
            )
        })
        .collect();

    let interval_sub = Submenu::with_id(MenuId::new("interval"), "Refresh interval", true);
    for item in &interval_items {
        interval_sub.append(item).expect("append interval item");
    }
    menu.append(&interval_sub).expect("append interval submenu");

    let refresh = MenuItem::with_id(MenuId::new("refresh"), "Refresh now", true, None);
    let separator = PredefinedMenuItem::separator();
    let quit = MenuItem::with_id(MenuId::new("quit"), "Quit", true, None);

    menu.append(&refresh).expect("append refresh item");
    menu.append(&separator).expect("append separator");
    menu.append(&quit).expect("append quit item");

    TrayMenu { menu, interval_items, gpu_item }
}