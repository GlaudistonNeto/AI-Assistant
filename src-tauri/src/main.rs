#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

fn main() {
    if let Err(error) = ai_assistant_lib::run() {
        eprintln!("Failed to start AI Assistant: {error}");
        std::process::exit(1);
    }
}
