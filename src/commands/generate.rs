use anyhow::Result;
use crate::util::i18n;
use crate::ui;
use crate::api;
use crate::service;
use crate::util;
use super::load_config_with_spinner;

pub async fn execute(prefix: Option<String>) -> Result<()> {
    ui::print_module_header(&i18n::translate("modules.generate"));

    // 加载配置
    let cfg = load_config_with_spinner()?;

    // 生成邮箱别名
    let spinner = ui::create_spinner(&i18n::translate("ui.generating_alias"));
    let email_alias = match service::email::generate_alias(&cfg, prefix) {
        Ok(alias) => {
            ui::spinner_success(
                &spinner,
                &i18n::translate_args("ui.alias_generated", &[("alias", &alias)]),
            );
            alias
        }
        Err(e) => {
            ui::spinner_error(
                &spinner,
                &i18n::translate_args("ui.alias_failed", &[("error", &e.to_string())]),
            );
            return Err(e);
        }
    };

    // 创建Cloudflare邮件路由
    let spinner = ui::create_spinner(&i18n::translate("ui.configuring_route"));
    let cf_client = api::cloudflare::CloudflareClient::new(&cfg);
    match cf_client.create_email_route(&email_alias).await {
        Ok(_) => {
            ui::spinner_success(&spinner, &i18n::translate("ui.route_configured"));
        }
        Err(e) => {
            ui::spinner_error(
                &spinner,
                &i18n::translate_args("ui.route_failed", &[("error", &e.to_string())]),
            );
            return Err(e);
        }
    }

    // 复制到剪贴板
    if let Err(e) = util::clipboard::copy_to_clipboard(&email_alias) {
        ui::print_error(&i18n::translate_args(
            "ui.clipboard_failed",
            &[("error", &e.to_string())],
        ));
    } else {
        ui::print_success(&i18n::translate("ui.clipboard_success"));
    }

    // 显示结果
    ui::print_result_box(
        &i18n::translate("ui.generated_alias"),
        &email_alias,
    );

    ui::print_info(&i18n::translate("ui.alias_ready"));

    Ok(())
}
