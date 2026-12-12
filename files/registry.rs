//! Windows registry read helpers for Helicon Focus.

pub const APP_KEY: &str = "Software\\Helicon\\Helicon Focus";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Helicon Focus";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Helicon Focus") },
        RegValue { name: "Version",     value: String::from("v3.0.24") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Helicon Focus") },
        RegValue { name: "Publisher",       value: String::from("Helicon") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Helicon Focus\\uninstall.exe\"") },
    ]
}
