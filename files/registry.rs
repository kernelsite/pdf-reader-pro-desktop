//! Windows registry read helpers for Pdf Reader Pro Desktop.

pub const APP_KEY: &str = "Software\\Pdf\\Pdf Reader Pro Desktop";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Pdf Reader Pro Desktop";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Pdf Reader Pro Desktop") },
        RegValue { name: "Version",     value: String::from("v4.6.17") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Pdf Reader Pro Desktop") },
        RegValue { name: "Publisher",       value: String::from("Pdf") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Pdf Reader Pro Desktop\\uninstall.exe\"") },
    ]
}
