use std::collections::HashMap;

use zbus::zvariant::Value;

pub fn send(summary: &str, body: &str) -> zbus::Result<()> {
    let conn = zbus::blocking::Connection::session()?;
    conn.call_method(
        Some("org.freedesktop.Notifications"),
        "/org/freedesktop/Notifications",
        Some("org.freedesktop.Notifications"),
        "Notify",
        &(
            "nvda-pwr-notif",
            0u32,
            "dialog-warning",
            summary,
            body,
            &[] as &[&str],
            HashMap::<&str, Value>::new(),
            10000i32,
        ),
    )?;
    Ok(())
}
