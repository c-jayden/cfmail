// Prevents additional console window on Windows in release, DO NOT REMOVE!!
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use anyhow::Result;
use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use std::process::Command;
use tauri::Manager;

#[cfg(windows)]
use winapi;

#[derive(Debug, Serialize, Deserialize, Clone)]
struct InstallProgress {
    step: String,
    progress: u32,
    message: String,
}

#[derive(Debug, Serialize, Deserialize)]
struct InstallConfig {
    install_path: String,
    install_scope: String, // "user" or "system"
    language: String,      // "zh" or "en"
    create_desktop_shortcut: bool,
    create_start_menu_shortcut: bool,
    add_to_path: bool,
}

// 获取默认安装路径
#[tauri::command]
fn get_default_install_path(scope: String) -> String {
    match scope.as_str() {
        "system" => {
            // 系统级安装路径
            #[cfg(windows)]
            {
                if let Ok(program_files) = std::env::var("ProgramFiles") {
                    format!("{}\\CFMail", program_files)
                } else {
                    "C:\\Program Files\\CFMail".to_string()
                }
            }
            #[cfg(not(windows))]
            {
                "/usr/local/bin/cfmail".to_string()
            }
        }
        _ => {
            // 用户级安装路径（默认）
            if let Some(local_data) = dirs::data_local_dir() {
                local_data.join("CFMail").to_string_lossy().to_string()
            } else {
                #[cfg(windows)]
                {
                    "C:\\Users\\%USERNAME%\\AppData\\Local\\CFMail".to_string()
                }
                #[cfg(not(windows))]
                {
                    "~/.local/bin/cfmail".to_string()
                }
            }
        }
    }
}

// 检查是否有管理员权限
#[tauri::command]
fn check_admin_privileges() -> bool {
    #[cfg(windows)]
    {
        use std::ptr;

        unsafe {
            let mut token_handle: winapi::um::winnt::HANDLE = ptr::null_mut();

            // 获取当前进程的访问令牌
            if winapi::um::processthreadsapi::OpenProcessToken(
                winapi::um::processthreadsapi::GetCurrentProcess(),
                winapi::um::winnt::TOKEN_QUERY,
                &mut token_handle,
            ) == 0
            {
                return false;
            }

            // 检查是否为管理员
            let mut elevation: winapi::um::winnt::TOKEN_ELEVATION = std::mem::zeroed();
            let mut return_length = 0u32;

            let result = winapi::um::securitybaseapi::GetTokenInformation(
                token_handle,
                winapi::um::winnt::TokenElevation,
                &mut elevation as *mut _ as *mut winapi::ctypes::c_void,
                std::mem::size_of::<winapi::um::winnt::TOKEN_ELEVATION>() as u32,
                &mut return_length,
            );

            winapi::um::handleapi::CloseHandle(token_handle);

            result != 0 && elevation.TokenIsElevated != 0
        }
    }

    #[cfg(not(windows))]
    {
        // 对于非 Windows 系统，检查是否为 root 用户
        unsafe { libc::geteuid() == 0 }
    }
}

// 检查安装路径是否有效
#[tauri::command]
fn validate_install_path(path: String) -> bool {
    let path = PathBuf::from(&path);

    // 检查路径是否存在或可以创建
    if path.exists() {
        path.is_dir()
    } else {
        // 尝试创建父目录来验证权限
        if let Some(parent) = path.parent() {
            parent.exists() || std::fs::create_dir_all(parent).is_ok()
        } else {
            false
        }
    }
}

// 获取磁盘空间信息
#[tauri::command]
fn get_disk_space(path: String) -> Result<(u64, u64), String> {
    #[cfg(windows)]
    {
        use std::ffi::OsStr;
        use std::os::windows::ffi::OsStrExt;

        let path_wide: Vec<u16> = OsStr::new(&path)
            .encode_wide()
            .chain(std::iter::once(0))
            .collect();

        let mut free_bytes: u64 = 0;
        let mut total_bytes: u64 = 0;

        unsafe {
            if winapi::um::fileapi::GetDiskFreeSpaceExW(
                path_wide.as_ptr(),
                &mut free_bytes as *mut u64 as *mut winapi::um::winnt::ULARGE_INTEGER,
                &mut total_bytes as *mut u64 as *mut winapi::um::winnt::ULARGE_INTEGER,
                std::ptr::null_mut(),
            ) != 0
            {
                Ok((free_bytes, total_bytes))
            } else {
                Err("无法获取磁盘空间信息".to_string())
            }
        }
    }

    #[cfg(not(windows))]
    {
        // 对于非 Windows 系统，返回模拟数据
        Ok((1024 * 1024 * 1024 * 10, 1024 * 1024 * 1024 * 100)) // 10GB free, 100GB total
    }
}

// 执行安装
#[tauri::command]
async fn install_cfmail(config: InstallConfig, window: tauri::Window) -> Result<(), String> {
    let app_handle = window.app_handle();

    // 发送进度更新
    let send_progress = |step: &str, progress: u32, message: &str| {
        let _ = window.emit(
            "install-progress",
            InstallProgress {
                step: step.to_string(),
                progress,
                message: message.to_string(),
            },
        );
    };

    send_progress("preparing", 10, "准备安装...");

    // 创建安装目录
    let install_path = PathBuf::from(&config.install_path);
    if let Err(e) = std::fs::create_dir_all(&install_path) {
        return Err(format!("创建安装目录失败: {}", e));
    }

    send_progress("copying", 30, "复制程序文件...");

    // 获取资源路径
    let resource_path = app_handle
        .path_resolver()
        .resolve_resource("cfmail.exe")
        .ok_or("找不到 cfmail.exe 资源文件")?;

    // 复制主程序
    let target_exe = install_path.join("cfmail.exe");
    if let Err(e) = std::fs::copy(&resource_path, &target_exe) {
        return Err(format!("复制程序文件失败: {}", e));
    }

    send_progress("shortcuts", 60, "创建快捷方式...");

    // 创建桌面快捷方式
    if config.create_desktop_shortcut {
        create_desktop_shortcut(&target_exe)?;
    }

    // 创建开始菜单快捷方式
    if config.create_start_menu_shortcut {
        create_start_menu_shortcut(&target_exe)?;
    }

    send_progress("environment", 80, "配置环境变量...");

    // 添加到 PATH
    if config.add_to_path {
        add_to_path(&install_path)?;
    }

    send_progress("registry", 90, "写入注册表...");

    // 写入卸载信息到注册表
    write_uninstall_info(&config)?;

    send_progress("completed", 100, "安装完成!");

    Ok(())
}

// 创建桌面快捷方式
fn create_desktop_shortcut(exe_path: &PathBuf) -> Result<(), String> {
    #[cfg(windows)]
    {
        if let Some(desktop) = dirs::desktop_dir() {
            let shortcut_path = desktop.join("CFMail.lnk");

            // 使用 PowerShell 创建快捷方式
            let ps_script = format!(
                r#"
                $WshShell = New-Object -comObject WScript.Shell
                $Shortcut = $WshShell.CreateShortcut("{}")
                $Shortcut.TargetPath = "{}"
                $Shortcut.Description = "CFMail - Cloudflare 邮箱别名生成器"
                $Shortcut.Save()
                "#,
                shortcut_path.to_string_lossy(),
                exe_path.to_string_lossy()
            );

            let output = Command::new("powershell")
                .args(["-Command", &ps_script])
                .output()
                .map_err(|e| format!("创建桌面快捷方式失败: {}", e))?;

            if !output.status.success() {
                return Err("PowerShell 创建快捷方式失败".to_string());
            }
        }
    }

    Ok(())
}

// 创建开始菜单快捷方式
fn create_start_menu_shortcut(exe_path: &PathBuf) -> Result<(), String> {
    #[cfg(windows)]
    {
        if let Some(start_menu) = dirs::data_dir() {
            let programs_dir = start_menu.join("Microsoft\\Windows\\Start Menu\\Programs\\CFMail");
            std::fs::create_dir_all(&programs_dir)
                .map_err(|e| format!("创建开始菜单目录失败: {}", e))?;

            let shortcut_path = programs_dir.join("CFMail.lnk");

            let ps_script = format!(
                r#"
                $WshShell = New-Object -comObject WScript.Shell
                $Shortcut = $WshShell.CreateShortcut("{}")
                $Shortcut.TargetPath = "{}"
                $Shortcut.Description = "CFMail - Cloudflare 邮箱别名生成器"
                $Shortcut.Save()
                "#,
                shortcut_path.to_string_lossy(),
                exe_path.to_string_lossy()
            );

            let output = Command::new("powershell")
                .args(["-Command", &ps_script])
                .output()
                .map_err(|e| format!("创建开始菜单快捷方式失败: {}", e))?;

            if !output.status.success() {
                return Err("PowerShell 创建开始菜单快捷方式失败".to_string());
            }
        }
    }

    Ok(())
}

// 添加到 PATH 环境变量
fn add_to_path(install_path: &PathBuf) -> Result<(), String> {
    #[cfg(windows)]
    {
        let ps_script = format!(
            r#"
            $currentPath = [Environment]::GetEnvironmentVariable("PATH", "User")
            $newPath = "{}"
            if ($currentPath -notlike "*$newPath*") {{
                $updatedPath = $currentPath + ";" + $newPath
                [Environment]::SetEnvironmentVariable("PATH", $updatedPath, "User")
            }}
            "#,
            install_path.to_string_lossy()
        );

        let output = Command::new("powershell")
            .args(["-Command", &ps_script])
            .output()
            .map_err(|e| format!("添加到 PATH 失败: {}", e))?;

        if !output.status.success() {
            return Err("PowerShell 设置环境变量失败".to_string());
        }
    }

    Ok(())
}

// 写入卸载信息
fn write_uninstall_info(config: &InstallConfig) -> Result<(), String> {
    #[cfg(windows)]
    {
        let ps_script = format!(
            r#"
            $regPath = "HKCU:\Software\Microsoft\Windows\CurrentVersion\Uninstall\CFMail"
            New-Item -Path $regPath -Force | Out-Null
            Set-ItemProperty -Path $regPath -Name "DisplayName" -Value "CFMail"
            Set-ItemProperty -Path $regPath -Name "DisplayVersion" -Value "1.0.0"
            Set-ItemProperty -Path $regPath -Name "Publisher" -Value "CFMail Team"
            Set-ItemProperty -Path $regPath -Name "InstallLocation" -Value "{}"
            Set-ItemProperty -Path $regPath -Name "UninstallString" -Value '"{}\cfmail.exe" uninstall'
            "#,
            config.install_path, config.install_path
        );

        let output = Command::new("powershell")
            .args(["-Command", &ps_script])
            .output()
            .map_err(|e| format!("写入注册表失败: {}", e))?;

        if !output.status.success() {
            return Err("PowerShell 写入注册表失败".to_string());
        }
    }

    Ok(())
}

// 打开安装目录
#[tauri::command]
fn open_install_directory(path: String) -> Result<(), String> {
    #[cfg(windows)]
    {
        Command::new("explorer")
            .arg(&path)
            .spawn()
            .map_err(|e| format!("打开目录失败: {}", e))?;
    }

    #[cfg(target_os = "macos")]
    {
        Command::new("open")
            .arg(&path)
            .spawn()
            .map_err(|e| format!("打开目录失败: {}", e))?;
    }

    #[cfg(target_os = "linux")]
    {
        Command::new("xdg-open")
            .arg(&path)
            .spawn()
            .map_err(|e| format!("打开目录失败: {}", e))?;
    }

    Ok(())
}

// 启动命令行并显示 CFMail 帮助信息
#[tauri::command]
fn launch_cfmail_terminal(install_path: String) -> Result<(), String> {
    #[cfg(windows)]
    {
        let exe_path = PathBuf::from(&install_path).join("cfmail.exe");

        // 创建一个批处理脚本来启动命令行并显示帮助
        let script = format!(
            r#"@echo off
echo CFMail 已成功安装！
echo.
echo 安装位置: {}
echo.
echo 常用命令：
echo   cfmail --help     查看帮助信息
echo   cfmail init       初始化配置文件
echo   cfmail generate   生成邮箱别名
echo   cfmail list       查看别名列表
echo.
echo 输入 'cfmail --help' 查看完整帮助信息
echo.
cmd /k
"#,
            install_path
        );

        // 创建临时批处理文件
        let temp_dir = std::env::temp_dir();
        let script_path = temp_dir.join("cfmail_launch.bat");

        std::fs::write(&script_path, script).map_err(|e| format!("创建启动脚本失败: {}", e))?;

        // 启动命令提示符执行脚本
        Command::new("cmd")
            .args(["/c", "start", "cmd", "/k", &script_path.to_string_lossy()])
            .spawn()
            .map_err(|e| format!("启动命令行失败: {}", e))?;
    }

    #[cfg(target_os = "macos")]
    {
        let exe_path = PathBuf::from(&install_path).join("cfmail");

        let script = format!(
            r#"#!/bin/bash
echo "CFMail 已成功安装！"
echo ""
echo "安装位置: {}"
echo ""
echo "常用命令："
echo "  cfmail --help     查看帮助信息"
echo "  cfmail init       初始化配置文件"
echo "  cfmail generate   生成邮箱别名"
echo "  cfmail list       查看别名列表"
echo ""
echo "输入 'cfmail --help' 查看完整帮助信息"
echo ""
exec bash
"#,
            install_path
        );

        let temp_dir = std::env::temp_dir();
        let script_path = temp_dir.join("cfmail_launch.sh");

        std::fs::write(&script_path, script).map_err(|e| format!("创建启动脚本失败: {}", e))?;

        Command::new("chmod")
            .args(["+x", &script_path.to_string_lossy()])
            .output()
            .map_err(|e| format!("设置脚本权限失败: {}", e))?;

        Command::new("open")
            .args(["-a", "Terminal", &script_path.to_string_lossy()])
            .spawn()
            .map_err(|e| format!("启动终端失败: {}", e))?;
    }

    #[cfg(target_os = "linux")]
    {
        let exe_path = PathBuf::from(&install_path).join("cfmail");

        let script = format!(
            r#"#!/bin/bash
echo "CFMail 已成功安装！"
echo ""
echo "安装位置: {}"
echo ""
echo "常用命令："
echo "  cfmail --help     查看帮助信息"
echo "  cfmail init       初始化配置文件"
echo "  cfmail generate   生成邮箱别名"
echo "  cfmail list       查看别名列表"
echo ""
echo "输入 'cfmail --help' 查看完整帮助信息"
echo ""
exec bash
"#,
            install_path
        );

        let temp_dir = std::env::temp_dir();
        let script_path = temp_dir.join("cfmail_launch.sh");

        std::fs::write(&script_path, script).map_err(|e| format!("创建启动脚本失败: {}", e))?;

        Command::new("chmod")
            .args(["+x", &script_path.to_string_lossy()])
            .output()
            .map_err(|e| format!("设置脚本权限失败: {}", e))?;

        // 尝试不同的终端启动器
        let terminals = ["gnome-terminal", "konsole", "xterm", "x-terminal-emulator"];

        for terminal in &terminals {
            if Command::new("which")
                .arg(terminal)
                .output()
                .map(|output| output.status.success())
                .unwrap_or(false)
            {
                Command::new(terminal)
                    .args(["-e", &script_path.to_string_lossy()])
                    .spawn()
                    .map_err(|e| format!("启动终端失败: {}", e))?;
                break;
            }
        }
    }

    Ok(())
}

fn main() {
    tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![
            get_default_install_path,
            check_admin_privileges,
            validate_install_path,
            get_disk_space,
            install_cfmail,
            open_install_directory
        ])
        .on_window_event(|event| match event.event() {
            tauri::WindowEvent::CloseRequested { api, .. } => {
                // 检查是否正在安装，如果是则阻止关闭
                let window = event.window();
                if let Ok(is_installing) =
                    window.eval("window.installerApp?.isInstalling?.value || false")
                {
                    // 这里可以添加更复杂的逻辑来检查安装状态
                    // 暂时允许关闭，具体的阻止逻辑在前端处理
                }
            }
            _ => {}
        })
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
