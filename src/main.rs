mod api;
mod cli;
mod commands;
mod config;
mod service;
mod ui;
mod util;

use anyhow::Result;
use clap::Parser;
use cli::Cli;
use commands::execute_command;
use util::i18n;

#[tokio::main]
async fn main() -> Result<()> {
    // 初始化语言
    i18n::init_locale();

    // 解析命令行参数
    let cli = Cli::parse();

    // 如果指定了语言，设置语言
    if let Some(locale_str) = &cli.locale {
        if let Some(locale) = i18n::SupportedLocale::from_str(locale_str) {
            i18n::set_locale(locale);
        } else {
            eprintln!("Unsupported locale: {}. Using default.", locale_str);
        }
    }

    // 显示应用程序标题
    ui::print_app_header();

    // 显示当前语言（仅在调试模式下）
    if std::env::var("CFMAIL_DEBUG").is_ok() {
        println!("Current language: {}\n", i18n::get_current_locale_name());
    }

    // 执行命令
    execute_command(&cli.command).await
}
