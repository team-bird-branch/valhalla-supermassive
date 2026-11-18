//! Windows registry read helpers for Valhalla Supermassive.

pub const APP_KEY: &str = "Software\\Valhalla\\Valhalla Supermassive";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Valhalla Supermassive";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Valhalla Supermassive") },
        RegValue { name: "Version",     value: String::from("v4.4.18") },
        RegValue { name: "Channel",     value: String::from("lts") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Valhalla Supermassive") },
        RegValue { name: "Publisher",       value: String::from("Valhalla") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Valhalla Supermassive\\uninstall.exe\"") },
    ]
}
