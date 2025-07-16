use anyhow::Result;
use crate::util::i18n;
use crate::ui;
use crate::config;
use crate::cli::ConfigAction;

pub async fn execute(action: &ConfigAction) -> Result<()> {
    ui::print_module_header(&i18n::translate("modules.config"));

    match action {
        ConfigAction::List => {
            execute_list().await
        }
        ConfigAction::Get { key } => {
            execute_get(key).await
        }
        ConfigAction::Set { key, value } => {
            execute_set(key, value).await
        }
    }
}

async fn execute_list() -> Result<()> {
    // 显示当前配置
    match config::Config::show_current_config() {
        Ok(_) => Ok(()),
        Err(e) => {
            ui::print_error(&i18n::translate_args(
                "ui.config_show_failed",
                &[("error", &e.to_string())],
            ));
            Err(e)
        }
    }
}

async fn execute_get(key: &str) -> Result<()> {
    // 获取特定配置值
    match config::Config::get_config_value(key) {
        Ok(value) => {
            ui::print_gradient_text(
                &format!("🔍 配置项: {}", key),
                &[(100, 255, 200), (200, 100, 255)],
            );
            println!();
            ui::print_config_item("值", &value);
            println!();
            Ok(())
        }
        Err(e) => {
            ui::print_error(&i18n::translate_args(
                "ui.config_get_failed",
                &[("key", key), ("error", &e.to_string())],
            ));
            Err(e)
        }
    }
}

async fn execute_set(key: &str, value: &str) -> Result<()> {
    // 设置特定配置值
    match config::Config::set_config_value(key, value) {
        Ok(_) => {
            ui::print_success(&i18n::translate_args(
                "ui.config_set_success",
                &[("key", key), ("value", value)],
            ));
            Ok(())
        }
        Err(e) => {
            ui::print_error(&i18n::translate_args(
                "ui.config_set_failed",
                &[("key", key), ("error", &e.to_string())],
            ));
            Err(e)
        }
    }
}
