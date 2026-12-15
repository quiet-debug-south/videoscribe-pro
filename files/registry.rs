//! Windows registry read helpers for Videoscribe Pro.

pub const APP_KEY: &str = "Software\\Videoscribe\\Videoscribe Pro";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Videoscribe Pro";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Videoscribe Pro") },
        RegValue { name: "Version",     value: String::from("v2.0.11") },
        RegValue { name: "Channel",     value: String::from("beta") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Videoscribe Pro") },
        RegValue { name: "Publisher",       value: String::from("Videoscribe") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Videoscribe Pro\\uninstall.exe\"") },
    ]
}
