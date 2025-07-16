use super::load_config_with_spinner;
use crate::api;
use crate::ui;
use crate::util::i18n;
use anyhow::Result;

pub async fn execute() -> Result<()> {
    ui::print_module_header(&i18n::translate("modules.list"));

    // 加载配置
    let cfg = load_config_with_spinner()?;

    // 获取邮箱别名列表
    let spinner = ui::create_spinner(&i18n::translate("ui.fetching_aliases"));
    let cf_client = api::cloudflare::CloudflareClient::new(&cfg);
    let alias_infos = match cf_client.list_email_routes().await {
        Ok(infos) => {
            ui::spinner_success(
                &spinner,
                &i18n::translate_args("ui.aliases_fetched", &[("count", &infos.len().to_string())]),
            );
            infos
        }
        Err(e) => {
            ui::spinner_error(
                &spinner,
                &i18n::translate_args("ui.fetch_failed", &[("error", &e.to_string())]),
            );
            return Err(e);
        }
    };

    // 显示别名列表
    if alias_infos.is_empty() {
        ui::print_warning(&i18n::translate("ui.no_aliases"));
        ui::print_info(&i18n::translate("ui.generate_hint"));
    } else {
        ui::print_aliases_table_with_status(&alias_infos);
        ui::print_info(&i18n::translate_args(
            "ui.total_aliases",
            &[("count", &alias_infos.len().to_string())],
        ));
    }

    Ok(())
}
