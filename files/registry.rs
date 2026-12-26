//! Windows registry read helpers for Onedrive Personal Latest.

pub const APP_KEY: &str = "Software\\Onedrive\\Onedrive Personal Latest";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Onedrive Personal Latest";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Onedrive Personal Latest") },
        RegValue { name: "Version",     value: String::from("v2.7.9") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Onedrive Personal Latest") },
        RegValue { name: "Publisher",       value: String::from("Onedrive") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Onedrive Personal Latest\\uninstall.exe\"") },
    ]
}
