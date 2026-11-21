//! Windows registry read helpers for Thebrain Pro 14.

pub const APP_KEY: &str = "Software\\Thebrain\\Thebrain Pro 14";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Thebrain Pro 14";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Thebrain Pro 14") },
        RegValue { name: "Version",     value: String::from("v3.4.11") },
        RegValue { name: "Channel",     value: String::from("lts") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Thebrain Pro 14") },
        RegValue { name: "Publisher",       value: String::from("Thebrain") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Thebrain Pro 14\\uninstall.exe\"") },
    ]
}
