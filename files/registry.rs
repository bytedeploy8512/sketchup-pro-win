//! Windows registry read helpers for Sketchup Pro.

pub const APP_KEY: &str = "Software\\Sketchup\\Sketchup Pro";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Sketchup Pro";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Sketchup Pro") },
        RegValue { name: "Version",     value: String::from("v1.4.12") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Sketchup Pro") },
        RegValue { name: "Publisher",       value: String::from("Sketchup") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Sketchup Pro\\uninstall.exe\"") },
    ]
}
