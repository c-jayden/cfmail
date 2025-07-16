use crate::service::mail_monitor::CodeType;
use clap::{Parser, Subcommand, ValueEnum};

#[derive(Clone, ValueEnum, Debug)]
pub enum CodeTypeArg {
    /// 数字验证码
    Numeric,
    /// 字母数字混合验证码
    Alphanumeric,
    /// 任意字符验证码
    Any,
}

impl From<CodeTypeArg> for CodeType {
    fn from(arg: CodeTypeArg) -> Self {
        match arg {
            CodeTypeArg::Numeric => CodeType::Numeric,
            CodeTypeArg::Alphanumeric => CodeType::Alphanumeric,
            CodeTypeArg::Any => CodeType::Any,
        }
    }
}

#[derive(Parser)]
#[command(author, version, about = "Cloudflare Email Alias Generator", long_about = None)]
pub struct Cli {
    /// 设置语言 (en, zh)
    #[arg(long, global = true)]
    pub locale: Option<String>,

    #[command(subcommand)]
    pub command: Commands,
}

#[derive(Subcommand)]
pub enum Commands {
    /// Generate a new email alias
    Generate {
        /// Custom prefix (optional)
        #[arg(short, long)]
        prefix: Option<String>,
    },
    /// List all configured email aliases
    List,
    /// Delete email aliases
    Delete,
    /// Monitor for verification code emails
    WatchCode {
        /// Verification code length
        #[arg(short, long)]
        length: Option<usize>,

        /// Verification code type
        #[arg(short, long, value_enum, default_value_t = CodeTypeArg::Numeric)]
        code_type: CodeTypeArg,

        /// Sender filter
        #[arg(short, long)]
        from: Option<String>,

        /// Timeout in seconds
        #[arg(short, long, default_value_t = 300)]
        timeout: u64,

        /// Polling interval in seconds
        #[arg(long, default_value_t = 3)]
        poll_interval: u64,
    },
    /// Initialize configuration file
    Init {
        /// Force overwrite existing configuration file
        #[arg(short, long)]
        force: bool,
    },
    /// Configuration management
    Config {
        #[command(subcommand)]
        action: ConfigAction,
    },
    /// Language management
    Locale {
        #[command(subcommand)]
        action: Option<LocaleAction>,
    },
    /// Uninstall CFMail
    Uninstall {
        /// Force uninstall without confirmation
        #[arg(short, long)]
        force: bool,
    },
}

#[derive(Debug, Clone, Subcommand)]
pub enum ConfigAction {
    /// List all configuration items with their keys
    #[command(alias = "ls")]
    List,
    /// Get a specific configuration value
    Get {
        /// Configuration key (e.g., cloudflare.zone_id, email.domain)
        key: String,
    },
    /// Set a specific configuration value
    Set {
        /// Configuration key (e.g., cloudflare.zone_id, email.domain)
        key: String,
        /// New value for the configuration key
        value: String,
    },
}

#[derive(Debug, Clone, Subcommand)]
pub enum LocaleAction {
    /// List all supported languages
    #[command(alias = "ls")]
    List,
    /// Set language
    Set {
        /// Language code (e.g., en, zh)
        language: String,
    },
}
