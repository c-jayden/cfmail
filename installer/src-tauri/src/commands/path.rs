use std::path::PathBuf;

// 获取默认安装路径
#[tauri::command]
pub fn get_default_install_path(scope: String) -> String {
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

// 检查目录是否为空
#[tauri::command]
pub fn is_directory_empty(path: String) -> Result<bool, String> {
    let path = PathBuf::from(&path);

    if !path.exists() {
        // 目录不存在，视为空
        return Ok(true);
    }

    if !path.is_dir() {
        return Err("Path is not a directory".to_string());
    }

    match std::fs::read_dir(&path) {
        Ok(mut entries) => Ok(entries.next().is_none()),
        Err(e) => Err(format!("Failed to read directory: {}", e)),
    }
}

// 检查安装路径是否有效
#[tauri::command]
pub fn validate_install_path(path: String) -> bool {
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

// 检查路径是否有写入权限
#[tauri::command]
pub fn check_write_permission(path: String) -> Result<bool, String> {
    let path = PathBuf::from(&path);

    // 如果路径存在，检查是否可写
    if path.exists() {
        if !path.is_dir() {
            return Ok(false);
        }

        // 尝试在目录中创建一个临时文件来测试写入权限
        let test_file = path.join(".cfmail_write_test");
        match std::fs::File::create(&test_file) {
            Ok(_) => {
                // 删除测试文件
                let _ = std::fs::remove_file(&test_file);
                Ok(true)
            }
            Err(_) => Ok(false),
        }
    } else {
        // 路径不存在，检查最近的存在的父目录的写入权限
        let mut current_path = path.as_path();
        while let Some(parent) = current_path.parent() {
            if parent.exists() {
                let test_file = parent.join(".cfmail_write_test");
                match std::fs::File::create(&test_file) {
                    Ok(_) => {
                        let _ = std::fs::remove_file(&test_file);
                        return Ok(true);
                    }
                    Err(_) => return Ok(false),
                }
            }
            current_path = parent;
        }
        Ok(false)
    }
}
