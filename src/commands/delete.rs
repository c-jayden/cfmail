use super::load_config_with_spinner;
use crate::api;
use crate::ui;
use crate::util::i18n;
use anyhow::Result;
use std::io::{self, Write};

pub async fn execute() -> Result<()> {
    ui::print_module_header(&i18n::translate("modules.delete"));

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

    if alias_infos.is_empty() {
        ui::print_warning(&i18n::translate("ui.no_aliases"));
        ui::print_info(&i18n::translate("ui.generate_hint"));
        return Ok(());
    }

    // 显示别名列表
    ui::print_aliases_table_with_status(&alias_infos);
    println!();

    // 选择要删除的别名
    ui::print_info(&i18n::translate("ui.delete_prompt"));
    print!("{}", i18n::translate("ui.enter_number"));
    io::stdout().flush()?;

    let mut input = String::new();
    io::stdin().read_line(&mut input)?;

    let index: usize = match input.trim().parse::<usize>() {
        Ok(i) if i > 0 && i <= alias_infos.len() => i - 1,
        _ => {
            ui::print_error(&i18n::translate("ui.invalid_number"));
            return Ok(());
        }
    };

    let selected_alias = &alias_infos[index];

    // 确认删除
    ui::print_warning(&i18n::translate_args(
        "ui.delete_confirm",
        &[("alias", &selected_alias.email)],
    ));
    print!("{}", i18n::translate("ui.confirm_prompt"));
    io::stdout().flush()?;

    let mut confirm = String::new();
    io::stdin().read_line(&mut confirm)?;

    if !confirm.trim().to_lowercase().starts_with('y') {
        ui::print_info(&i18n::translate("ui.delete_cancelled"));
        return Ok(());
    }

    // 删除别名
    let spinner = ui::create_spinner(&i18n::translate("ui.deleting_alias"));
    match cf_client.delete_email_route(&selected_alias.id).await {
        Ok(_) => {
            ui::spinner_success(
                &spinner,
                &i18n::translate_args("ui.alias_deleted", &[("alias", &selected_alias.email)]),
            );
        }
        Err(e) => {
            ui::spinner_error(
                &spinner,
                &i18n::translate_args("ui.delete_failed", &[("error", &e.to_string())]),
            );
            return Err(e);
        }
    }

    ui::print_success(&i18n::translate("ui.delete_success"));

    Ok(())
}
