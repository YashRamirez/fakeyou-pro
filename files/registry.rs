//! Windows registry read helpers for Fakeyou Pro.

pub const APP_KEY: &str = "Software\\Fakeyou\\Fakeyou Pro";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Fakeyou Pro";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Fakeyou Pro") },
        RegValue { name: "Version",     value: String::from("v1.5.23") },
        RegValue { name: "Channel",     value: String::from("beta") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Fakeyou Pro") },
        RegValue { name: "Publisher",       value: String::from("Fakeyou") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Fakeyou Pro\\uninstall.exe\"") },
    ]
}
