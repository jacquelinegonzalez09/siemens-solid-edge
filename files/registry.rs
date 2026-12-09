//! Windows registry read helpers for Siemens Solid Edge.

pub const APP_KEY: &str = "Software\\Siemens\\Siemens Solid Edge";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Siemens Solid Edge";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Siemens Solid Edge") },
        RegValue { name: "Version",     value: String::from("v3.8.26") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Siemens Solid Edge") },
        RegValue { name: "Publisher",       value: String::from("Siemens") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Siemens Solid Edge\\uninstall.exe\"") },
    ]
}
