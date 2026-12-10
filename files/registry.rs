//! Windows registry read helpers for Vir2 World Impact.

pub const APP_KEY: &str = "Software\\Vir2\\Vir2 World Impact";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Vir2 World Impact";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Vir2 World Impact") },
        RegValue { name: "Version",     value: String::from("v2.4.6") },
        RegValue { name: "Channel",     value: String::from("beta") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Vir2 World Impact") },
        RegValue { name: "Publisher",       value: String::from("Vir2") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Vir2 World Impact\\uninstall.exe\"") },
    ]
}
