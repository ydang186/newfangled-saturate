//! Windows registry read helpers for Newfangled Saturate.

pub const APP_KEY: &str = "Software\\Newfangled\\Newfangled Saturate";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Newfangled Saturate";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Newfangled Saturate") },
        RegValue { name: "Version",     value: String::from("v4.7.3") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Newfangled Saturate") },
        RegValue { name: "Publisher",       value: String::from("Newfangled") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Newfangled Saturate\\uninstall.exe\"") },
    ]
}
