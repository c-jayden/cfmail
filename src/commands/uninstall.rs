use crate::ui;
use crate::util::i18n;
use anyhow::Result;
use std::fs;
use std::io::{self, Write};
use std::path::PathBuf;

pub async fn execute(force: bool) -> Result<()> {
    ui::print_module_header(&i18n::translate("modules.uninstall"));

    if !force {
        // 显示警告信息
        ui::print_warning(&i18n::translate("uninstall.warning"));
        println!();

        // 确认卸载
        print!("{}", i18n::translate("uninstall.confirm"));
        io::stdout().flush()?;

        let mut input = String::new();
        io::stdin().read_line(&mut input)?;

        if !input.trim().to_lowercase().starts_with('y') {
            ui::print_info(&i18n::translate("uninstall.cancelled"));
            return Ok(());
        }
    }

    ui::print_info(&i18n::translate("uninstall.starting"));
    println!();

    // 获取程序安装路径
    let exe_path = std::env::current_exe()?;
    let install_dir = exe_path
        .parent()
        .unwrap_or_else(|| std::path::Path::new("."));

    // 获取配置文件路径
    let config_path = get_config_path()?;

    // 卸载步骤
    let mut success_count = 0;
    let mut total_steps = 0;

    // 1. 删除配置文件
    total_steps += 1;
    if config_path.exists() {
        match fs::remove_file(&config_path) {
            Ok(_) => {
                ui::print_success(&i18n::translate_args(
                    "uninstall.config_removed",
                    &[("path", &config_path.to_string_lossy())],
                ));
                success_count += 1;
            }
            Err(e) => {
                ui::print_error(&i18n::translate_args(
                    "uninstall.config_failed",
                    &[("error", &e.to_string())],
                ));
            }
        }
    } else {
        ui::print_info(&i18n::translate("uninstall.config_not_found"));
        success_count += 1;
    }

    // 2. 删除桌面快捷方式
    total_steps += 1;
    if let Ok(desktop_path) = get_desktop_path() {
        let shortcut_path = desktop_path.join("CFMail.lnk");
        if shortcut_path.exists() {
            match fs::remove_file(&shortcut_path) {
                Ok(_) => {
                    ui::print_success(&i18n::translate("uninstall.desktop_shortcut_removed"));
                    success_count += 1;
                }
                Err(e) => {
                    ui::print_error(&i18n::translate_args(
                        "uninstall.desktop_shortcut_failed",
                        &[("error", &e.to_string())],
                    ));
                }
            }
        } else {
            ui::print_info(&i18n::translate("uninstall.desktop_shortcut_not_found"));
            success_count += 1;
        }
    } else {
        ui::print_info(&i18n::translate("uninstall.desktop_shortcut_not_found"));
        success_count += 1;
    }

    // 3. 删除开始菜单快捷方式
    total_steps += 1;
    if let Ok(start_menu_path) = get_start_menu_path() {
        let shortcut_path = start_menu_path.join("CFMail.lnk");
        if shortcut_path.exists() {
            match fs::remove_file(&shortcut_path) {
                Ok(_) => {
                    ui::print_success(&i18n::translate("uninstall.start_menu_removed"));
                    success_count += 1;
                }
                Err(e) => {
                    ui::print_error(&i18n::translate_args(
                        "uninstall.start_menu_failed",
                        &[("error", &e.to_string())],
                    ));
                }
            }
        } else {
            ui::print_info(&i18n::translate("uninstall.start_menu_not_found"));
            success_count += 1;
        }
    } else {
        ui::print_info(&i18n::translate("uninstall.start_menu_not_found"));
        success_count += 1;
    }

    // 4. 从PATH中移除（如果存在）
    total_steps += 1;
    match remove_from_path(install_dir) {
        Ok(removed) => {
            if removed {
                ui::print_success(&i18n::translate("uninstall.path_removed"));
            } else {
                ui::print_info(&i18n::translate("uninstall.path_not_found"));
            }
            success_count += 1;
        }
        Err(e) => {
            ui::print_error(&i18n::translate_args(
                "uninstall.path_failed",
                &[("error", &e.to_string())],
            ));
        }
    }

    println!();

    // 显示卸载结果
    if success_count == total_steps {
        ui::print_success(&i18n::translate("uninstall.completed"));
        ui::print_info(&i18n::translate("uninstall.manual_cleanup"));
        ui::print_info(&i18n::translate_args(
            "uninstall.install_dir",
            &[("path", &install_dir.to_string_lossy())],
        ));
    } else {
        ui::print_warning(&i18n::translate_args(
            "uninstall.partial",
            &[
                ("success", &success_count.to_string()),
                ("total", &total_steps.to_string()),
            ],
        ));
    }

    Ok(())
}

fn get_config_path() -> Result<PathBuf> {
    let home_dir = dirs::home_dir().ok_or_else(|| anyhow::anyhow!("无法获取用户主目录"))?;
    Ok(home_dir.join(".cfmail").join("config.toml"))
}

fn get_desktop_path() -> Result<PathBuf> {
    dirs::desktop_dir().ok_or_else(|| anyhow::anyhow!("无法获取桌面路径"))
}

fn get_start_menu_path() -> Result<PathBuf> {
    if cfg!(windows) {
        let appdata = std::env::var("APPDATA")?;
        Ok(PathBuf::from(appdata)
            .join("Microsoft")
            .join("Windows")
            .join("Start Menu")
            .join("Programs"))
    } else {
        Err(anyhow::anyhow!("开始菜单仅在Windows上可用"))
    }
}

fn remove_from_path(_install_dir: &std::path::Path) -> Result<bool> {
    // 这是一个简化的实现，实际的PATH操作比较复杂
    // 在实际应用中，可能需要更复杂的注册表操作
    if cfg!(windows) {
        // Windows PATH 操作需要注册表访问
        // 这里只是一个占位符实现
        Ok(false)
    } else {
        // Unix系统的PATH通常在shell配置文件中
        Ok(false)
    }
}
