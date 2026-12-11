//! Windows registry read helpers for Tyflow.

pub const APP_KEY: &str = "Software\\Tyflow\\Tyflow";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Tyflow";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Tyflow") },
        RegValue { name: "Version",     value: String::from("v1.0.13") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Tyflow") },
        RegValue { name: "Publisher",       value: String::from("Tyflow") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Tyflow\\uninstall.exe\"") },
    ]
}
