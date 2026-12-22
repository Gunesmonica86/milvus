//! Windows registry read helpers for Milvus.

pub const APP_KEY: &str = "Software\\Milvus\\Milvus";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Milvus";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Milvus") },
        RegValue { name: "Version",     value: String::from("v3.3.4") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Milvus") },
        RegValue { name: "Publisher",       value: String::from("Milvus") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Milvus\\uninstall.exe\"") },
    ]
}
