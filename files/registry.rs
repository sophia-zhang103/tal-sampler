//! Windows registry read helpers for Tal Sampler.

pub const APP_KEY: &str = "Software\\Tal\\Tal Sampler";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Tal Sampler";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Tal Sampler") },
        RegValue { name: "Version",     value: String::from("v4.3.9") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Tal Sampler") },
        RegValue { name: "Publisher",       value: String::from("Tal") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Tal Sampler\\uninstall.exe\"") },
    ]
}
