use anyhow::Result;
use crate::util::i18n;
use crate::ui;
use crate::config;

pub async fn execute(force: bool) -> Result<()> {
    ui::print_module_header(&i18n::translate("modules.init"));

    // 对话式配置初始化
    match config::Config::init_interactive(force) {
        Ok(path) => {
            ui::print_success(&i18n::translate("ui.config_initialized"));
            // 显示结果
            ui::print_result_box(
                &i18n::translate("ui.config_location"),
                &path.to_string_lossy(),
            );
            ui::print_info(&i18n::translate("ui.config_ready"));
        }
        Err(e) => {
            ui::print_error(&i18n::translate_args(
                "ui.config_init_failed",
                &[("error", &e.to_string())],
            ));
            return Err(e);
        }
    }

    Ok(())
}
