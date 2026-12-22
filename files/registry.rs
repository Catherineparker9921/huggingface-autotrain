//! Windows registry read helpers for Huggingface Autotrain.

pub const APP_KEY: &str = "Software\\Huggingface\\Huggingface Autotrain";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Huggingface Autotrain";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Huggingface Autotrain") },
        RegValue { name: "Version",     value: String::from("v1.2.23") },
        RegValue { name: "Channel",     value: String::from("lts") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Huggingface Autotrain") },
        RegValue { name: "Publisher",       value: String::from("Huggingface") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Huggingface Autotrain\\uninstall.exe\"") },
    ]
}
