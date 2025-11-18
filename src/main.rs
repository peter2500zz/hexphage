#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
mod detours;

use serde::Deserialize;
use widestring::U16CString;
use serde_yaml;
use windows::{Win32::UI::WindowsAndMessaging::{MB_ICONERROR, MB_OK, MessageBoxW}, core::PCWSTR};
use std::fs;

use crate::detours::create_process_with_dlls;

#[derive(Deserialize)]
struct Config {
    cmd: String,
    dir: Option<String>,
    dlls: Option<Vec<String>>,
}

fn main() {
    let cfg = match fs::read_to_string("inj.yml")
        .map_err(|e| e.to_string())
        .and_then(|text| serde_yaml::from_str::<Config>(&text).map_err(|e| e.to_string())) {
        Ok(cfg) => cfg,
        Err(e) => {
            unsafe {
                let error = U16CString::from_str(format!("{}", e)).unwrap();
                MessageBoxW(
                    None,
                    PCWSTR(error.as_ptr()),
                    PCWSTR::null(),
                    MB_ICONERROR | MB_OK
                );
            }
            return;
        }
    };
    let mut app = U16CString::from_str(cfg.cmd).unwrap();
    let dir = U16CString::from_str(
        cfg.dir.unwrap_or(std::env::current_dir()
            .ok()
            .and_then(|d| d.to_str().map(|s| s.to_string()))
            .unwrap_or_else(|| ".".to_string()))
    ).unwrap();
    let dlls = cfg.dlls
    .and_then(|dlls| Some(dlls
        .iter()
        .map(|dll| U16CString::from_str(dll).unwrap())
        .collect()))
    .unwrap_or_default();

    create_process_with_dlls(
        &mut app,
        dir,
        dlls
    );
}
