use anyhow::Result;
use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use std::process::Command;
use tauri::Manager;

// 获取本地化消息
fn get_localized_message(key: &str, language: &str) -> String {
    match language {
        "en" => match key {
            "preparing" => "Preparing installation...".to_string(),
            "copying" => "Copying program files...".to_string(),
            "environment" => "Configuring environment variables...".to_string(),
            "registry" => "Writing to registry...".to_string(),
            "config" => "Updating configuration file...".to_string(),
            "completed" => "Installation completed!".to_string(),
            _ => key.to_string(),
        },
        _ => match key {
            "preparing" => "准备安装...".to_string(),
            "copying" => "复制程序文件...".to_string(),
            "environment" => "配置环境变量...".to_string(),
            "registry" => "写入注册表...".to_string(),
            "config" => "更新配置文件...".to_string(),
            "completed" => "安装完成!".to_string(),
            _ => key.to_string(),
        },
    }
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct InstallProgress {
    pub step: String,
    pub progress: u32,
    pub message: String,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct InstallConfig {
    pub install_path: String,
    pub install_scope: String, // "user" or "system"
    pub language: String,      // "zh" or "en"
}

// 执行安装
#[tauri::command]
pub async fn install_cfmail(config: InstallConfig, window: tauri::Window) -> Result<(), String> {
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

    send_progress(
        "preparing",
        10,
        &get_localized_message("preparing", &config.language),
    );

    // 创建安装目录
    let install_path = PathBuf::from(&config.install_path);
    if let Err(e) = std::fs::create_dir_all(&install_path) {
        return Err(format!("创建安装目录失败: {}", e));
    }

    send_progress(
        "copying",
        30,
        &get_localized_message("copying", &config.language),
    );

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

    send_progress(
        "environment",
        80,
        &get_localized_message("environment", &config.language),
    );

    // 添加到 PATH
    add_to_path(&install_path)?;

    send_progress(
        "registry",
        90,
        &get_localized_message("registry", &config.language),
    );

    // 写入卸载信息到注册表
    write_uninstall_info(&config)?;

    send_progress(
        "config",
        95,
        &get_localized_message("config", &config.language),
    );

    // 更新配置文件中的语言设置
    if let Err(e) = update_config_language_setting(&config.language) {
        // 配置更新失败不应该阻止安装完成，只记录错误
        eprintln!("更新配置文件语言设置失败: {}", e);
    }

    send_progress(
        "completed",
        100,
        &get_localized_message("completed", &config.language),
    );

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
        // 获取当前安装器的路径
        let current_exe =
            std::env::current_exe().map_err(|e| format!("获取安装器路径失败: {}", e))?;

        // 将安装器复制到安装目录作为卸载程序
        let uninstaller_path = std::path::PathBuf::from(&config.install_path).join("uninstall.exe");
        std::fs::copy(&current_exe, &uninstaller_path)
            .map_err(|e| format!("复制卸载程序失败: {}", e))?;

        // 计算程序大小
        let main_exe_path = std::path::PathBuf::from(&config.install_path).join("cfmail.exe");
        let exe_size = if main_exe_path.exists() {
            std::fs::metadata(&main_exe_path)
                .map(|m| m.len() / 1024) // 转换为KB
                .unwrap_or(0)
        } else {
            0
        };

        // 获取当前日期 (YYYYMMDD格式)
        let install_date = chrono::Local::now().format("%Y%m%d").to_string();

        let ps_script = format!(
            r#"
            $regPath = "HKCU:\Software\Microsoft\Windows\CurrentVersion\Uninstall\CFMail"
            New-Item -Path $regPath -Force | Out-Null
            Set-ItemProperty -Path $regPath -Name "DisplayName" -Value "CFMail"
            Set-ItemProperty -Path $regPath -Name "DisplayVersion" -Value "1.0.0"
            Set-ItemProperty -Path $regPath -Name "Publisher" -Value "CFMail Team"
            Set-ItemProperty -Path $regPath -Name "InstallLocation" -Value "{}"
            Set-ItemProperty -Path $regPath -Name "UninstallString" -Value '"{}" --uninstall'
            Set-ItemProperty -Path $regPath -Name "QuietUninstallString" -Value '"{}" --uninstall --quiet'
            Set-ItemProperty -Path $regPath -Name "DisplayIcon" -Value '"{}"'
            Set-ItemProperty -Path $regPath -Name "EstimatedSize" -Value {} -Type DWord
            Set-ItemProperty -Path $regPath -Name "InstallDate" -Value "{}"
            Set-ItemProperty -Path $regPath -Name "NoModify" -Value 1 -Type DWord
            Set-ItemProperty -Path $regPath -Name "NoRepair" -Value 1 -Type DWord
            "#,
            config.install_path,
            uninstaller_path.to_string_lossy(),
            uninstaller_path.to_string_lossy(),
            main_exe_path.to_string_lossy(),
            exe_size,
            install_date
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

// 更新配置文件中的语言设置
fn update_config_language_setting(language: &str) -> Result<(), String> {
    use crate::commands::config::update_config_language;
    update_config_language(language.to_string())
}
