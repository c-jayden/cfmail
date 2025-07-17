use std::path::PathBuf;

// 检查配置文件是否存在
#[tauri::command]
pub fn check_config_exists() -> Result<bool, String> {
    let config_path = get_config_path()?;
    Ok(config_path.exists())
}

// 获取配置文件路径
#[tauri::command]
pub fn get_config_file_path() -> Result<String, String> {
    let config_path = get_config_path()?;
    Ok(config_path.to_string_lossy().to_string())
}

// 读取配置文件中的语言设置
#[tauri::command]
pub fn get_config_language() -> Result<String, String> {
    let config_path = get_config_path()?;
    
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

// 更新配置文件中的语言设置
#[tauri::command]
pub fn update_config_language(language: String) -> Result<(), String> {
    let config_path = get_config_path()?;
    
    if !config_path.exists() {
        // 如果配置文件不存在，创建一个基本的配置文件
        create_basic_config(&config_path, &language)?;
        return Ok(());
    }

    // 读取现有配置
    let content = std::fs::read_to_string(&config_path)
        .map_err(|e| format!("读取配置文件失败: {}", e))?;

    let mut lines: Vec<String> = content.lines().map(|s| s.to_string()).collect();
    let mut language_updated = false;

    // 查找并更新language行
    for line in &mut lines {
        let trimmed = line.trim();
        if trimmed.starts_with("language") && trimmed.contains("=") {
            *line = format!("language = \"{}\"", language);
            language_updated = true;
            break;
        }
    }

    // 如果没有找到language行，在文件开头添加
    if !language_updated {
        lines.insert(0, format!("language = \"{}\"", language));
        lines.insert(1, "".to_string()); // 添加空行
    }

    // 写回文件
    let updated_content = lines.join("\n");
    std::fs::write(&config_path, updated_content)
        .map_err(|e| format!("写入配置文件失败: {}", e))?;

    Ok(())
}

// 获取配置文件路径
fn get_config_path() -> Result<PathBuf, String> {
    let home_dir = dirs::home_dir()
        .ok_or_else(|| "无法获取用户主目录".to_string())?;
    
    let config_dir = home_dir.join(".config").join("cfmail");
    
    // 确保配置目录存在
    if !config_dir.exists() {
        std::fs::create_dir_all(&config_dir)
            .map_err(|e| format!("创建配置目录失败: {}", e))?;
    }
    
    Ok(config_dir.join("config.toml"))
}

// 创建基本配置文件
fn create_basic_config(config_path: &PathBuf, language: &str) -> Result<(), String> {
    let basic_config = format!(
        r#"# 语言设置 (en: English, zh: 简体中文)
language = "{}"

# Cloudflare API配置
[cloudflare]
auth_type = "api_token"
api_key = ""
api_token = ""
zone_id = ""
email = ""

# 邮箱配置
[email]
domain = ""
target_email = ""

# 别名生成配置
[alias]
prefix_mode = "random"
custom_prefixes = []
random_length = 8
random_charset = "alphabetic"

# SMTP和IMAP配置
[smtp]
username = ""
password = ""
imap_server = ""
imap_port = 993
smtp_server = ""
smtp_port = 587
"#,
        language
    );

    std::fs::write(config_path, basic_config)
        .map_err(|e| format!("创建配置文件失败: {}", e))?;

    Ok(())
}
