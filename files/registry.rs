//! Windows registry read helpers for Imazing Converter.

pub const APP_KEY: &str = "Software\\Imazing\\Imazing Converter";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Imazing Converter";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Imazing Converter") },
        RegValue { name: "Version",     value: String::from("v2.9.28") },
        RegValue { name: "Channel",     value: String::from("lts") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Imazing Converter") },
        RegValue { name: "Publisher",       value: String::from("Imazing") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Imazing Converter\\uninstall.exe\"") },
    ]
}
