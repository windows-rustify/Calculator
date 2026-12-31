#![forbid(unsafe_code)]
#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]

#[cfg(windows)]
mod reactor_ui;

#[cfg(windows)]
fn main() -> windows::core::Result<()> {
    windows_reactor::App::run_component::<reactor_ui::CalculatorWindow>(())
}

#[cfg(not(windows))]
fn main() {
    eprintln!("Winova Calculator uses native WinUI 3. Build and run it on Windows; the domain tests can also run on other platforms.");
}
