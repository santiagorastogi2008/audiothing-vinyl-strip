//! Windows registry read helpers for Audiothing Vinyl Strip.

pub const APP_KEY: &str = "Software\\Audiothing\\Audiothing Vinyl Strip";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Audiothing Vinyl Strip";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Audiothing Vinyl Strip") },
        RegValue { name: "Version",     value: String::from("v2.2.25") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Audiothing Vinyl Strip") },
        RegValue { name: "Publisher",       value: String::from("Audiothing") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Audiothing Vinyl Strip\\uninstall.exe\"") },
    ]
}
