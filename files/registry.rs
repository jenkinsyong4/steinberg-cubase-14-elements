//! Windows registry read helpers for Steinberg Cubase 14 Elements.

pub const APP_KEY: &str = "Software\\Steinberg\\Steinberg Cubase 14 Elements";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Steinberg Cubase 14 Elements";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Steinberg Cubase 14 Elements") },
        RegValue { name: "Version",     value: String::from("v4.8.2") },
        RegValue { name: "Channel",     value: String::from("beta") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Steinberg Cubase 14 Elements") },
        RegValue { name: "Publisher",       value: String::from("Steinberg") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Steinberg Cubase 14 Elements\\uninstall.exe\"") },
    ]
}
