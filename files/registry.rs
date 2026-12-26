//! Windows registry read helpers for Bulk Rename Portable.

pub const APP_KEY: &str = "Software\\Bulk\\Bulk Rename Portable";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Bulk Rename Portable";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Bulk Rename Portable") },
        RegValue { name: "Version",     value: String::from("v3.8.5") },
        RegValue { name: "Channel",     value: String::from("lts") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Bulk Rename Portable") },
        RegValue { name: "Publisher",       value: String::from("Bulk") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Bulk Rename Portable\\uninstall.exe\"") },
    ]
}
