use std::fs;

struct Supply {
    kind: String,
    online: Option<u32>,
    capacity: Option<u32>,
}

fn supplies() -> Vec<Supply> {
    let Ok(entries) = fs::read_dir("/sys/class/power_supply") else {
        return Vec::new();
    };
    entries
        .flatten()
        .map(|entry| {
            let dir = entry.path();
            let read = |name: &str| fs::read_to_string(dir.join(name)).ok();
            Supply {
                kind: read("type").map(|s| s.trim().to_string()).unwrap_or_default(),
                online: read("online").and_then(|s| s.trim().parse().ok()),
                capacity: read("capacity").and_then(|s| s.trim().parse().ok()),
            }
        })
        .collect()
}

pub fn ac_online() -> bool {
    supplies().iter().any(|s| s.kind == "Mains" && s.online == Some(1))
}

pub fn battery_percent() -> Option<u32> {
    supplies()
        .iter()
        .find(|s| s.kind == "Battery")
        .and_then(|s| s.capacity)
}

#[zbus::proxy(
    interface = "org.freedesktop.UPower.PowerProfiles",
    default_service = "org.freedesktop.UPower.PowerProfiles",
    default_path = "/org/freedesktop/UPower/PowerProfiles"
)]
trait PowerProfiles {
    #[zbus(property)]
    fn active_profile(&self) -> zbus::Result<String>;
}

pub fn performance_profile() -> bool {
    let Ok(conn) = zbus::blocking::Connection::system() else {
        return false;
    };
    let Ok(proxy) = PowerProfilesProxyBlocking::new(&conn) else {
        return false;
    };
    proxy
        .active_profile()
        .map(|profile| profile == "performance")
        .unwrap_or(false)
}
