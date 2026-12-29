//! The program on a computer: all of it is in lib.rs, which Android's activity starts too.

// a release build on Windows opens no console window beside the app
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

fn main() -> std::process::ExitCode {
    talib_app_lib::run()
}
