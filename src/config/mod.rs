use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};
use std::fs::{self, File, OpenOptions};
use std::io::{self, Read, Write};
#[cfg(unix)]
use std::os::unix::fs::OpenOptionsExt;

#[derive(Debug, Deserialize, Serialize, Clone)]
pub struct Config {
    pub cloudflare: CloudflareConfig,
    pub email: EmailConfig,
    pub alias: AliasConfig,
    pub smtp: SmtpConfig,
    #[serde(default = "default_language")]
    pub language: String,
}

fn default_language() -> String {
    "en".to_string()
}

#[derive(Debug, Deserialize, Serialize, Clone)]
pub struct CloudflareConfig {
    #[serde(default = "default_auth_type")]
    pub auth_type: String,
    pub api_key: String,
    pub api_token: String,
    pub zone_id: String,
    pub email: String,
}

fn default_auth_type() -> String {
    "api_key".to_string()
}

#[derive(Debug, Deserialize, Serialize, Clone)]
pub struct EmailConfig {
    pub domain: String,
    pub target_email: String,
}

#[derive(Debug, Deserialize, Serialize, Clone)]
pub struct AliasConfig {
    pub prefix_mode: String,
    pub custom_prefixes: Vec<String>,
    pub random_length: usize,
    pub random_charset: String,
}

#[derive(Debug, Deserialize, Serialize, Clone)]
pub struct SmtpConfig {
    pub username: String,
    pub password: String,
    pub imap_server: String,
    pub imap_port: u16,
    #[allow(dead_code)]
    pub smtp_server: String,
    #[allow(dead_code)]
    pub smtp_port: u16,
}

impl Config {
    pub fn load() -> Result<Self> {
        let config_path = Self::find_config_file()?;
        let mut file = File::open(&config_path)
            .with_context(|| format!("无法打开配置文件: {}", config_path.display()))?;

        let mut contents = String::new();
        file.read_to_string(&mut contents)
            .with_context(|| "无法读取配置文件内容")?;

        toml::from_str(&contents).with_context(|| "解析配置文件失败")
    }

    /// 获取配置文件路径
    pub fn get_config_path() -> Result<std::path::PathBuf> {
        let mut config_dir = dirs::home_dir().context("无法获取用户主目录")?;
        config_dir.push(".config");
        config_dir.push("cfmail");
        Ok(config_dir.join("config.toml"))
    }

    /// 对话式配置初始化
    pub fn init_interactive(force: bool) -> Result<std::path::PathBuf> {
        use crate::ui;
        use crate::util::i18n;

        let mut config_dir = dirs::home_dir().context("无法获取用户主目录")?;
        config_dir.push(".config");
        config_dir.push("cfmail");

        let config_path = config_dir.join("config.toml");

        if !config_dir.exists() {
            fs::create_dir_all(&config_dir)
                .with_context(|| format!("无法创建配置目录: {}", config_dir.display()))?;
        }

        if config_path.exists() && !force {
            ui::print_warning(&i18n::translate("config.already_exists"));
            ui::print_info(&i18n::translate("config.view_hint"));
            println!();

            // 显示查看配置的命令
            ui::print_gradient_text(
                &i18n::translate("config.view_command_hint"),
                &[(100, 255, 150), (255, 150, 100)],
            );
            println!();

            print!("{}", i18n::translate("config.overwrite_prompt"));
            io::stdout().flush().unwrap();

            let stdin = io::stdin();
            let mut input = String::new();
            stdin.read_line(&mut input)?;

            if !input.trim().to_lowercase().starts_with('y') {
                ui::print_info(&i18n::translate("config.init_cancelled"));
                return Ok(config_path);
            }
        }

        // 开始对话式配置
        ui::print_gradient_text(
            &i18n::translate("config.interactive_title"),
            &[(100, 255, 200), (200, 100, 255)],
        );
        println!();
        ui::print_info(&i18n::translate("config.interactive_intro"));
        println!();

        // 收集配置信息
        let cloudflare_config = Self::collect_cloudflare_config()?;
        let email_config = Self::collect_email_config()?;
        let alias_config = Self::collect_alias_config()?;
        let smtp_config = Self::collect_smtp_config()?;

        // 生成配置文件内容
        let config_content = Self::generate_config_content(
            &cloudflare_config,
            &email_config,
            &alias_config,
            &smtp_config,
        );

        // 写入配置文件
        let mut file = {
            #[cfg(unix)]
            {
                OpenOptions::new()
                    .write(true)
                    .create(true)
                    .truncate(true)
                    .mode(0o600)
                    .open(&config_path)
            }
            #[cfg(not(unix))]
            {
                OpenOptions::new()
                    .write(true)
                    .create(true)
                    .truncate(true)
                    .open(&config_path)
            }
        }
        .with_context(|| format!("无法创建配置文件: {}", config_path.display()))?;

        file.write_all(config_content.as_bytes())
            .with_context(|| "无法写入配置文件")?;

        Ok(config_path)
    }

    fn find_config_file() -> Result<std::path::PathBuf> {
        let mut config_dir = dirs::home_dir().context("无法获取用户主目录")?;
        config_dir.push(".config");
        config_dir.push("cfmail");

        let config_path = config_dir.join("config.toml");

        if config_path.exists() {
            return Ok(config_path);
        }

        if !config_dir.exists() {
            std::fs::create_dir_all(&config_dir)
                .with_context(|| format!("无法创建配置目录: {}", config_dir.display()))?;
        }

        Err(anyhow::anyhow!(
            "找不到配置文件。请在 {} 目录下创建config.toml文件。",
            config_dir.display()
        ))
    }

    /// 收集用户输入的辅助函数
    fn prompt_input(prompt: &str, default: Option<&str>, required: bool) -> Result<String> {
        use crate::ui;

        loop {
            if let Some(def) = default {
                print!("{} [{}]: ", prompt, def);
            } else {
                print!("{}: ", prompt);
            }
            io::stdout().flush().unwrap();

            let stdin = io::stdin();
            let mut input = String::new();
            stdin.read_line(&mut input)?;
            let input = input.trim();

            if input.is_empty() {
                if let Some(def) = default {
                    return Ok(def.to_string());
                } else if !required {
                    return Ok(String::new());
                } else {
                    ui::print_error("此字段为必填项，请输入有效值");
                    continue;
                }
            }

            return Ok(input.to_string());
        }
    }

    /// 收集 Cloudflare 配置
    fn collect_cloudflare_config() -> Result<(String, String, String, String, String)> {
        use crate::ui;

        ui::print_gradient_text("📡 Cloudflare API 配置", &[(0, 200, 255), (100, 255, 150)]);
        println!();
        ui::print_info(
            "请输入您的 Cloudflare API 信息。您可以在 Cloudflare 控制台中获取这些信息。",
        );
        println!();

        let auth_type = loop {
            let input = Self::prompt_input("认证方式 (api_key/api_token)", Some("api_key"), true)?;
            if input == "api_key" || input == "api_token" {
                break input;
            }
            ui::print_error("请输入 'api_key' 或 'api_token'");
        };

        let api_key = if auth_type == "api_key" {
            Self::prompt_input("API 密钥", None, true)?
        } else {
            String::new()
        };

        let api_token = if auth_type == "api_token" {
            Self::prompt_input("API 令牌", None, true)?
        } else {
            String::new()
        };

        let zone_id = Self::prompt_input("区域 ID (Zone ID)", None, true)?;
        let email = Self::prompt_input("Cloudflare 账户邮箱", None, true)?;

        println!();
        Ok((auth_type, api_key, api_token, zone_id, email))
    }

    /// 收集邮箱配置
    fn collect_email_config() -> Result<(String, String)> {
        use crate::ui;

        ui::print_gradient_text("📧 邮箱域名配置", &[(255, 150, 100), (100, 255, 255)]);
        println!();
        ui::print_info("配置您的自定义域名和目标邮箱地址。");
        println!();

        let domain = Self::prompt_input("自定义域名 (例如: example.com)", None, true)?;
        let target_email = Self::prompt_input("目标邮箱地址 (别名邮件转发到此地址)", None, true)?;

        println!();
        Ok((domain, target_email))
    }

    /// 收集别名配置
    fn collect_alias_config() -> Result<(String, Vec<String>, usize, String)> {
        use crate::ui;

        ui::print_gradient_text("🏷️ 别名生成配置", &[(255, 100, 255), (100, 255, 100)]);
        println!();
        ui::print_info("配置邮箱别名的生成规则。");
        println!();

        let prefix_mode = loop {
            let input = Self::prompt_input("前缀模式 (random/custom)", Some("random"), true)?;
            if input == "random" || input == "custom" {
                break input;
            }
            ui::print_error("请输入 'random' 或 'custom'");
        };

        let custom_prefixes = if prefix_mode == "custom" {
            let input = Self::prompt_input(
                "自定义前缀列表 (用逗号分隔，例如: support,contact,info)",
                Some("support,contact,info"),
                false,
            )?;
            input.split(',').map(|s| s.trim().to_string()).collect()
        } else {
            vec![
                "support".to_string(),
                "contact".to_string(),
                "info".to_string(),
            ]
        };

        let random_length = loop {
            let input = Self::prompt_input("随机字符串长度", Some("8"), true)?;
            match input.parse::<usize>() {
                Ok(len) if len > 0 && len <= 32 => break len,
                _ => ui::print_error("请输入 1-32 之间的数字"),
            }
        };

        let random_charset = loop {
            let input = Self::prompt_input(
                "随机字符集 (alphabetic/alphanumeric/all)",
                Some("alphabetic"),
                true,
            )?;
            if ["alphabetic", "alphanumeric", "all"].contains(&input.as_str()) {
                break input;
            }
            ui::print_error("请输入 'alphabetic', 'alphanumeric' 或 'all'");
        };

        println!();
        Ok((prefix_mode, custom_prefixes, random_length, random_charset))
    }

    /// 收集 SMTP 配置
    fn collect_smtp_config() -> Result<(String, String, String, u16, String, u16)> {
        use crate::ui;

        ui::print_gradient_text("📬 SMTP/IMAP 配置", &[(255, 200, 100), (100, 150, 255)]);
        println!();
        ui::print_info("配置邮件服务器信息，用于监听验证码邮件。");
        println!();

        let username = Self::prompt_input("邮箱地址", None, true)?;
        let password = Self::prompt_input("邮箱密码或应用专用密码", None, true)?;

        let imap_server = Self::prompt_input("IMAP 服务器地址 (例如: imap.gmail.com)", None, true)?;

        let imap_port = loop {
            let input = Self::prompt_input("IMAP 端口", Some("993"), true)?;
            match input.parse::<u16>() {
                Ok(port) => break port,
                Err(_) => ui::print_error("请输入有效的端口号"),
            }
        };

        let smtp_server = Self::prompt_input("SMTP 服务器地址 (例如: smtp.gmail.com)", None, true)?;

        let smtp_port = loop {
            let input = Self::prompt_input("SMTP 端口", Some("587"), true)?;
            match input.parse::<u16>() {
                Ok(port) => break port,
                Err(_) => ui::print_error("请输入有效的端口号"),
            }
        };

        println!();
        Ok((
            username,
            password,
            imap_server,
            imap_port,
            smtp_server,
            smtp_port,
        ))
    }

    /// 生成配置文件内容
    fn generate_config_content(
        cloudflare: &(String, String, String, String, String),
        email: &(String, String),
        alias: &(String, Vec<String>, usize, String),
        smtp: &(String, String, String, u16, String, u16),
    ) -> String {
        let (auth_type, api_key, api_token, zone_id, cf_email) = cloudflare;
        let (domain, target_email) = email;
        let (prefix_mode, custom_prefixes, random_length, random_charset) = alias;
        let (username, password, imap_server, imap_port, smtp_server, smtp_port) = smtp;

        let prefixes_str = custom_prefixes
            .iter()
            .map(|p| format!("\"{}\"", p))
            .collect::<Vec<_>>()
            .join(", ");

        format!(
            r#"# 语言设置 (en: English, zh: 简体中文)
language = "zh"

# Cloudflare API配置
[cloudflare]
auth_type = "{}"
api_key = "{}"
api_token = "{}"
zone_id = "{}"
email = "{}"

# 邮箱配置
[email]
domain = "{}"
target_email = "{}"

# 别名生成配置
[alias]
prefix_mode = "{}"
custom_prefixes = [{}]
random_length = {}
random_charset = "{}"

# SMTP和IMAP配置
[smtp]
username = "{}"
password = "{}"
imap_server = "{}"
imap_port = {}
smtp_server = "{}"
smtp_port = {}
"#,
            auth_type,
            api_key,
            api_token,
            zone_id,
            cf_email,
            domain,
            target_email,
            prefix_mode,
            prefixes_str,
            random_length,
            random_charset,
            username,
            password,
            imap_server,
            imap_port,
            smtp_server,
            smtp_port
        )
    }

    /// 获取配置值
    pub fn get_config_value(key: &str) -> Result<String> {
        let config = Self::load()?;

        match key {
            // Cloudflare 配置
            "cloudflare.auth_type" => Ok(config.cloudflare.auth_type),
            "cloudflare.api_key" => Ok(config.cloudflare.api_key),
            "cloudflare.api_token" => Ok(config.cloudflare.api_token),
            "cloudflare.zone_id" => Ok(config.cloudflare.zone_id),
            "cloudflare.email" => Ok(config.cloudflare.email),

            // 邮箱配置
            "email.domain" => Ok(config.email.domain),
            "email.target_email" => Ok(config.email.target_email),

            // 别名配置
            "alias.prefix_mode" => Ok(config.alias.prefix_mode),
            "alias.custom_prefixes" => Ok(config.alias.custom_prefixes.join(", ")),
            "alias.random_length" => Ok(config.alias.random_length.to_string()),
            "alias.random_charset" => Ok(config.alias.random_charset),

            // SMTP 配置
            "smtp.username" => Ok(config.smtp.username),
            "smtp.password" => Ok(config.smtp.password),
            "smtp.imap_server" => Ok(config.smtp.imap_server),
            "smtp.imap_port" => Ok(config.smtp.imap_port.to_string()),
            "smtp.smtp_server" => Ok(config.smtp.smtp_server),
            "smtp.smtp_port" => Ok(config.smtp.smtp_port.to_string()),

            // 语言配置
            "language" => Ok(config.language),

            _ => Err(anyhow::anyhow!("未知的配置键: {}", key)),
        }
    }

    /// 设置配置值
    pub fn set_config_value(key: &str, value: &str) -> Result<()> {
        let mut config = Self::load()?;

        match key {
            // Cloudflare 配置
            "cloudflare.auth_type" => config.cloudflare.auth_type = value.to_string(),
            "cloudflare.api_key" => config.cloudflare.api_key = value.to_string(),
            "cloudflare.api_token" => config.cloudflare.api_token = value.to_string(),
            "cloudflare.zone_id" => config.cloudflare.zone_id = value.to_string(),
            "cloudflare.email" => config.cloudflare.email = value.to_string(),

            // 邮箱配置
            "email.domain" => config.email.domain = value.to_string(),
            "email.target_email" => config.email.target_email = value.to_string(),

            // 别名配置
            "alias.prefix_mode" => config.alias.prefix_mode = value.to_string(),
            "alias.custom_prefixes" => {
                config.alias.custom_prefixes =
                    value.split(',').map(|s| s.trim().to_string()).collect();
            }
            "alias.random_length" => {
                config.alias.random_length = value
                    .parse()
                    .map_err(|_| anyhow::anyhow!("无效的数字: {}", value))?;
            }
            "alias.random_charset" => config.alias.random_charset = value.to_string(),

            // SMTP 配置
            "smtp.username" => config.smtp.username = value.to_string(),
            "smtp.password" => config.smtp.password = value.to_string(),
            "smtp.imap_server" => config.smtp.imap_server = value.to_string(),
            "smtp.imap_port" => {
                config.smtp.imap_port = value
                    .parse()
                    .map_err(|_| anyhow::anyhow!("无效的端口号: {}", value))?;
            }
            "smtp.smtp_server" => config.smtp.smtp_server = value.to_string(),
            "smtp.smtp_port" => {
                config.smtp.smtp_port = value
                    .parse()
                    .map_err(|_| anyhow::anyhow!("无效的端口号: {}", value))?;
            }

            // 语言配置
            "language" => {
                // 验证语言代码是否有效
                if crate::util::i18n::SupportedLocale::from_str(value).is_some() {
                    config.language = value.to_string();
                } else {
                    return Err(anyhow::anyhow!(
                        "不支持的语言代码: {}。支持的语言: en, zh",
                        value
                    ));
                }
            }

            _ => return Err(anyhow::anyhow!("未知的配置键: {}", key)),
        }

        // 保存配置
        config.save()?;
        Ok(())
    }

    /// 保存配置到文件
    fn save(&self) -> Result<()> {
        let config_path = Self::get_config_path()?;
        let config_content = toml::to_string_pretty(self).context("无法序列化配置")?;

        let mut file = {
            #[cfg(unix)]
            {
                OpenOptions::new()
                    .write(true)
                    .create(true)
                    .truncate(true)
                    .mode(0o600)
                    .open(&config_path)
            }
            #[cfg(not(unix))]
            {
                OpenOptions::new()
                    .write(true)
                    .create(true)
                    .truncate(true)
                    .open(&config_path)
            }
        }
        .with_context(|| format!("无法打开配置文件: {}", config_path.display()))?;

        file.write_all(config_content.as_bytes())
            .with_context(|| "无法写入配置文件")?;

        Ok(())
    }

    /// 显示当前配置
    pub fn show_current_config() -> Result<()> {
        use crate::ui;
        use crate::util::i18n;

        let config_path = Self::get_config_path()?;

        if !config_path.exists() {
            ui::print_warning(&i18n::translate("config.not_found"));
            ui::print_info(&i18n::translate("config.init_hint"));
            return Ok(());
        }

        // 加载配置
        let config = Self::load()?;

        // 显示配置信息
        ui::print_gradient_text(
            &i18n::translate("config.current_title"),
            &[(100, 255, 255), (255, 100, 255)],
        );
        println!();

        ui::print_info(&i18n::translate_args(
            "config.location_info",
            &[("path", &config_path.to_string_lossy())],
        ));
        println!();

        // Cloudflare 配置
        Self::show_cloudflare_config(&config.cloudflare)?;

        // 邮箱配置
        Self::show_email_config(&config.email)?;

        // 别名配置
        Self::show_alias_config(&config.alias)?;

        // SMTP 配置
        Self::show_smtp_config(&config.smtp)?;

        // 语言配置
        Self::show_language_config(&config.language)?;

        Ok(())
    }

    /// 显示 Cloudflare 配置
    fn show_cloudflare_config(config: &CloudflareConfig) -> Result<()> {
        use crate::ui;

        ui::print_gradient_text("📡 Cloudflare API 配置", &[(0, 200, 255), (100, 255, 150)]);
        println!();

        ui::print_config_item_with_key("认证方式", &config.auth_type, "cloudflare.auth_type");

        if config.auth_type == "api_key" && !config.api_key.is_empty() {
            ui::print_config_item_with_key(
                "API 密钥",
                &Self::mask_sensitive(&config.api_key),
                "cloudflare.api_key",
            );
        }

        if config.auth_type == "api_token" && !config.api_token.is_empty() {
            ui::print_config_item_with_key(
                "API 令牌",
                &Self::mask_sensitive(&config.api_token),
                "cloudflare.api_token",
            );
        }

        ui::print_config_item_with_key("区域 ID", &config.zone_id, "cloudflare.zone_id");
        ui::print_config_item_with_key("Cloudflare 邮箱", &config.email, "cloudflare.email");

        println!();
        Ok(())
    }

    /// 显示邮箱配置
    fn show_email_config(config: &EmailConfig) -> Result<()> {
        use crate::ui;

        ui::print_gradient_text("📧 邮箱域名配置", &[(255, 150, 100), (100, 255, 255)]);
        println!();

        ui::print_config_item_with_key("自定义域名", &config.domain, "email.domain");
        ui::print_config_item_with_key("目标邮箱", &config.target_email, "email.target_email");

        println!();
        Ok(())
    }

    /// 显示别名配置
    fn show_alias_config(config: &AliasConfig) -> Result<()> {
        use crate::ui;

        ui::print_gradient_text("🏷️ 别名生成配置", &[(255, 100, 255), (100, 255, 100)]);
        println!();

        ui::print_config_item_with_key("前缀模式", &config.prefix_mode, "alias.prefix_mode");

        if !config.custom_prefixes.is_empty() {
            ui::print_config_item_with_key(
                "自定义前缀",
                &config.custom_prefixes.join(", "),
                "alias.custom_prefixes",
            );
        }

        ui::print_config_item_with_key(
            "随机长度",
            &config.random_length.to_string(),
            "alias.random_length",
        );
        ui::print_config_item_with_key("字符集", &config.random_charset, "alias.random_charset");

        println!();
        Ok(())
    }

    /// 显示 SMTP 配置
    fn show_smtp_config(config: &SmtpConfig) -> Result<()> {
        use crate::ui;

        ui::print_gradient_text("📬 SMTP/IMAP 配置", &[(255, 200, 100), (100, 150, 255)]);
        println!();

        ui::print_config_item_with_key("用户名", &config.username, "smtp.username");
        ui::print_config_item_with_key(
            "密码",
            &Self::mask_sensitive(&config.password),
            "smtp.password",
        );
        ui::print_config_item_with_key("IMAP 服务器", &config.imap_server, "smtp.imap_server");
        ui::print_config_item_with_key(
            "IMAP 端口",
            &config.imap_port.to_string(),
            "smtp.imap_port",
        );
        ui::print_config_item_with_key("SMTP 服务器", &config.smtp_server, "smtp.smtp_server");
        ui::print_config_item_with_key(
            "SMTP 端口",
            &config.smtp_port.to_string(),
            "smtp.smtp_port",
        );

        println!();
        Ok(())
    }

    /// 显示语言配置
    fn show_language_config(language: &str) -> Result<()> {
        use crate::ui;

        ui::print_gradient_text("🌐 语言配置", &[(100, 255, 200), (255, 100, 200)]);
        println!();

        let language_name = match language {
            "en" => "English (英文)",
            "zh" => "简体中文 (Chinese)",
            _ => "未知语言",
        };

        ui::print_config_item_with_key("当前语言", language_name, "language");

        println!();
        Ok(())
    }

    /// 遮蔽敏感信息
    fn mask_sensitive(value: &str) -> String {
        if value.len() <= 8 {
            "*".repeat(value.len())
        } else {
            format!("{}***{}", &value[..4], &value[value.len() - 4..])
        }
    }
}
