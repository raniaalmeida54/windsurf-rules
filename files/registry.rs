//! Windows registry read helpers for Windsurf Rules.

pub const APP_KEY: &str = "Software\\Windsurf\\Windsurf Rules";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Windsurf Rules";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Windsurf Rules") },
        RegValue { name: "Version",     value: String::from("v1.3.22") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Windsurf Rules") },
        RegValue { name: "Publisher",       value: String::from("Windsurf") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Windsurf Rules\\uninstall.exe\"") },
    ]
}
