//! Windows registry read helpers for Mobiletrans Pro 11.

pub const APP_KEY: &str = "Software\\Mobiletrans\\Mobiletrans Pro 11";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Mobiletrans Pro 11";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Mobiletrans Pro 11") },
        RegValue { name: "Version",     value: String::from("v4.7.5") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Mobiletrans Pro 11") },
        RegValue { name: "Publisher",       value: String::from("Mobiletrans") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Mobiletrans Pro 11\\uninstall.exe\"") },
    ]
}
