//! Windows registry read helpers for Koboldcpp.

pub const APP_KEY: &str = "Software\\Koboldcpp\\Koboldcpp";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Koboldcpp";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Koboldcpp") },
        RegValue { name: "Version",     value: String::from("v3.7.1") },
        RegValue { name: "Channel",     value: String::from("lts") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Koboldcpp") },
        RegValue { name: "Publisher",       value: String::from("Koboldcpp") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Koboldcpp\\uninstall.exe\"") },
    ]
}
