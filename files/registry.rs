//! Windows registry read helpers for Waves Diamond Bundle.

pub const APP_KEY: &str = "Software\\Waves\\Waves Diamond Bundle";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Waves Diamond Bundle";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Waves Diamond Bundle") },
        RegValue { name: "Version",     value: String::from("v3.1.3") },
        RegValue { name: "Channel",     value: String::from("lts") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Waves Diamond Bundle") },
        RegValue { name: "Publisher",       value: String::from("Waves") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Waves Diamond Bundle\\uninstall.exe\"") },
    ]
}
