#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod basis;
mod convert;
mod fmt;
mod gui;

fn main() -> eframe::Result {
    gui::run()
}
