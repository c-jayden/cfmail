use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use std::process::Command;

// 获取卸载本地化消息
fn get_uninstall_localized_message(key: &str, language: &str) -> String {
    match language {
        "en" => match key {
            "preparing" => "Preparing uninstallation...".to_string(),
            "removing_files" => "Removing program files...".to_string(),
            "removing_shortcuts" => "Removing shortcuts...".to_string(),
            "removing_path" => "Removing from PATH...".to_string(),
            "removing_config" => "Removing configuration files...".to_string(),
            "removing_registry" => "Cleaning registry...".to_string(),
            "completed" => "Uninstallation completed!".to_string(),
            _ => key.to_string(),
        },
        _ => match key {
            "preparing" => "准备卸载...".to_string(),
            "removing_files" => "删除程序文件...".to_string(),
            "removing_shortcuts" => "删除快捷方式...".to_string(),
            "removing_path" => "从PATH中移除...".to_string(),
            "removing_config" => "删除配置文件...".to_string(),
            "removing_registry" => "清理注册表...".to_string(),
            "completed" => "卸载完成!".to_string(),
            _ => key.to_string(),
        },
    }
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct UninstallProgress {
    pub step: String,
    pub progress: u32,
    pub message: String,
}

// 执行卸载
#[tauri::command]
pub async fn uninstall_cfmail(window: tauri::Window) -> Result<(), String> {
    // 尝试从配置文件获取语言设置，默认为中文
    let language = get_config_language_for_uninstall().unwrap_or_else(|_| "zh".to_string());
    // 发送进度更新
    let send_progress = |step: &str, progress: u32, message: &str| {
        let _ = window.emit(
            "uninstall-progress",
            UninstallProgress {
                step: step.to_string(),
                progress,
                message: message.to_string(),
            },
        );
    };

    send_progress(
        "preparing",
        10,
        &get_uninstall_localized_message("preparing", &language),
    );

    // 获取安装路径（从注册表读取）
    let install_path = get_install_path_from_registry()?;
    let install_dir = PathBuf::from(&install_path);

    send_progress(
        "removing_files",
        30,
        &get_uninstall_localized_message("removing_files", &language),
    );

    // 删除主程序
    let main_exe = install_dir.join("cfmail.exe");
    if main_exe.exists() {
        if let Err(e) = std::fs::remove_file(&main_exe) {
            return Err(format!("删除主程序失败: {}", e));
        }
    }

    send_progress(
        "removing_shortcuts",
        50,
        &get_uninstall_localized_message("removing_shortcuts", &language),
    );

    // 删除桌面快捷方式
    if let Some(desktop_path) = dirs::desktop_dir() {
        let shortcut_path = desktop_path.join("CFMail.lnk");
        if shortcut_path.exists() {
            let _ = std::fs::remove_file(&shortcut_path);
        }
    }

    // 删除开始菜单快捷方式
    if let Ok(start_menu_path) = get_start_menu_path() {
        let shortcut_path = start_menu_path.join("CFMail.lnk");
        if shortcut_path.exists() {
            let _ = std::fs::remove_file(&shortcut_path);
        }
    }

    send_progress(
        "removing_path",
        70,
        &get_uninstall_localized_message("removing_path", &language),
    );

    // 从PATH中移除
    remove_from_path(&install_dir)?;

    send_progress(
        "removing_config",
        80,
        &get_uninstall_localized_message("removing_config", &language),
    );

    // 删除配置文件
    if let Some(home_dir) = dirs::home_dir() {
        let config_dir = home_dir.join(".cfmail");
        if config_dir.exists() {
            let _ = std::fs::remove_dir_all(&config_dir);
        }
    }

    send_progress(
        "removing_registry",
        90,
        &get_uninstall_localized_message("removing_registry", &language),
    );

    // 删除注册表项
    remove_registry_entries()?;

    send_progress(
        "completed",
        100,
        &get_uninstall_localized_message("completed", &language),
    );

    // 最后删除安装目录（如果为空）
    if install_dir.exists() {
        let _ = std::fs::remove_dir(&install_dir);
    }

    Ok(())
}

// 获取配置文件中的语言设置（用于卸载）
fn get_config_language_for_uninstall() -> Result<String, String> {
    let home_dir = dirs::home_dir().ok_or_else(|| "无法获取用户主目录".to_string())?;

    let config_path = home_dir.join(".config").join("cfmail").join("config.toml");

    if !config_path.exists() {
        return Ok("zh".to_string()); // 默认中文
    }

    match std::fs::read_to_string(&config_path) {
        Ok(content) => {
            // 简单解析TOML中的language字段
            for line in content.lines() {
                let line = line.trim();
                if line.starts_with("language") && line.contains("=") {
                    let parts: Vec<&str> = line.split('=').collect();
                    if parts.len() == 2 {
                        let lang = parts[1].trim().trim_matches('"').trim_matches('\'');
                        return Ok(lang.to_string());
                    }
                }
            }
            Ok("zh".to_string()) // 默认中文
        }
        Err(_) => Ok("zh".to_string()), // 默认中文
    }
}

// 从注册表获取安装路径
fn get_install_path_from_registry() -> Result<String, String> {
    #[cfg(windows)]
    {
        let ps_script = r#"
            $regPath = "HKCU:\Software\Microsoft\Windows\CurrentVersion\Uninstall\CFMail"
            if (Test-Path $regPath) {
                Get-ItemProperty -Path $regPath -Name "InstallLocation" | Select-Object -ExpandProperty InstallLocation
            } else {
                throw "Registry entry not found"
            }
        "#;

        let output = Command::new("powershell")
            .args(["-Command", ps_script])
            .output()
            .map_err(|e| format!("读取注册表失败: {}", e))?;

        if output.status.success() {
            let path = String::from_utf8_lossy(&output.stdout).trim().to_string();
            if !path.is_empty() {
                Ok(path)
            } else {
                Err("注册表中未找到安装路径".to_string())
            }
        } else {
            Err("读取注册表失败".to_string())
        }
    }

    #[cfg(not(windows))]
    {
        Err("非Windows系统不支持注册表操作".to_string())
    }
}

// 获取开始菜单路径
fn get_start_menu_path() -> Result<PathBuf, String> {
    if cfg!(windows) {
        let appdata =
            std::env::var("APPDATA").map_err(|_| "无法获取APPDATA环境变量".to_string())?;
        Ok(PathBuf::from(appdata)
            .join("Microsoft")
            .join("Windows")
            .join("Start Menu")
            .join("Programs"))
    } else {
        Err("开始菜单仅在Windows上可用".to_string())
    }
}

// 从PATH中移除
fn remove_from_path(install_dir: &PathBuf) -> Result<(), String> {
    #[cfg(windows)]
    {
        let ps_script = format!(
            r#"
            $currentPath = [Environment]::GetEnvironmentVariable("PATH", "User")
            $pathToRemove = "{}"
            if ($currentPath -like "*$pathToRemove*") {{
                $newPath = $currentPath -replace [regex]::Escape($pathToRemove + ";"), ""
                $newPath = $newPath -replace [regex]::Escape(";" + $pathToRemove), ""
                $newPath = $newPath -replace [regex]::Escape($pathToRemove), ""
                [Environment]::SetEnvironmentVariable("PATH", $newPath, "User")
            }}
            "#,
            install_dir.to_string_lossy()
        );

        let output = Command::new("powershell")
            .args(["-Command", &ps_script])
            .output()
            .map_err(|e| format!("从PATH移除失败: {}", e))?;

        if !output.status.success() {
            return Err("PowerShell 移除PATH失败".to_string());
        }
    }

    Ok(())
}

// 删除注册表项
fn remove_registry_entries() -> Result<(), String> {
    #[cfg(windows)]
    {
        let ps_script = r#"
            $regPath = "HKCU:\Software\Microsoft\Windows\CurrentVersion\Uninstall\CFMail"
            if (Test-Path $regPath) {
                Remove-Item -Path $regPath -Force
            }
        "#;

        let output = Command::new("powershell")
            .args(["-Command", ps_script])
            .output()
            .map_err(|e| format!("删除注册表失败: {}", e))?;

        if !output.status.success() {
            return Err("PowerShell 删除注册表失败".to_string());
        }
    }

    Ok(())
}
