// Prevents additional console window on Windows in release, DO NOT REMOVE!!
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod commands;

use commands::*;
use std::env;

fn main() {
    // 检查命令行参数
    let args: Vec<String> = env::args().collect();

    // 如果是卸载模式
    if args.len() > 1 && args[1] == "--uninstall" {
        let quiet = args.len() > 2 && args[2] == "--quiet";
        run_uninstaller(quiet);
        return;
    }

    // 正常的安装器模式
    tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![
            get_default_install_path,
            check_admin_privileges,
            is_directory_empty,
            validate_install_path,
            check_write_permission,
            get_disk_space,
            install_cfmail,
            uninstall_cfmail,
            check_config_exists,
            get_config_file_path,
            get_config_language,
            update_config_language,
            force_stop_installation,
            force_stop_uninstallation,
            safe_close_window,
        ])
        .on_window_event(|event| match event.event() {
            tauri::WindowEvent::CloseRequested { api, .. } => {
                let window = event.window();

                // 简化实现：总是先阻止关闭，让前端处理状态检查
                api.prevent_close();

                // 通知前端处理关闭请求
                let _ = window.emit("window-close-requested", ());
            }
            _ => {}
        })
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}

fn run_uninstaller(quiet: bool) {
    if quiet {
        // 静默卸载模式
        println!("正在静默卸载 CFMail...");
        // 这里可以直接调用卸载逻辑，不启动GUI
        // 暂时先启动GUI，后续可以优化
    }

    // 启动卸载器GUI
    tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![uninstall_cfmail])
        .run(tauri::generate_context!())
        .expect("error while running uninstaller");
}
