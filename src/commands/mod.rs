pub mod config;
pub mod delete;
pub mod generate;
pub mod init;
pub mod list;
pub mod locale;
pub mod uninstall;
pub mod watch_code;

use crate::cli::Commands;
use crate::ui;
use crate::util::i18n;
use anyhow::Result;

/// 执行命令的主入口
pub async fn execute_command(command: &Commands) -> Result<()> {
    match command {
        Commands::Generate { prefix } => generate::execute(prefix.clone()).await,
        Commands::List => list::execute().await,
        Commands::Delete => delete::execute().await,
        Commands::WatchCode {
            length,
            code_type,
            from,
            timeout,
            poll_interval,
        } => {
            watch_code::execute(
                *length,
                code_type.clone(),
                from.clone(),
                *timeout,
                *poll_interval,
            )
            .await
        }
        Commands::Init { force } => init::execute(*force).await,
        Commands::Config { action } => config::execute(action).await,
        Commands::Locale { action } => locale::execute(action).await,
        Commands::Uninstall { force } => uninstall::execute(*force).await,
    }
}

/// 公共的配置加载逻辑
pub fn load_config_with_spinner() -> Result<crate::config::Config> {
    let spinner = ui::create_spinner(&i18n::translate("ui.loading_config"));
    match crate::config::Config::load() {
        Ok(cfg) => {
            ui::spinner_success(&spinner, &i18n::translate("ui.config_loaded"));
            Ok(cfg)
        }
        Err(e) => {
            ui::spinner_error(
                &spinner,
                &i18n::translate_args("ui.config_failed", &[("error", &e.to_string())]),
            );
            ui::print_info(&i18n::translate("ui.config_hint"));
            Err(e)
        }
    }
}
