//! Windows registry read helpers for V Ray 7.

pub const APP_KEY: &str = "Software\\V\\V Ray 7";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\V Ray 7";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\V Ray 7") },
        RegValue { name: "Version",     value: String::from("v2.3.16") },
        RegValue { name: "Channel",     value: String::from("lts") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("V Ray 7") },
        RegValue { name: "Publisher",       value: String::from("V") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\V Ray 7\\uninstall.exe\"") },
    ]
}
