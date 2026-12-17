// Sem janela de console atrás do app em release.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

fn main() {
    meowmory_lib::run();
}
