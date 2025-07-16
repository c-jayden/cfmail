use super::load_config_with_spinner;
use crate::cli::CodeTypeArg;
use crate::service::mail_monitor::{MailMonitor, MonitorOptions};
use crate::ui;
use crate::util::i18n;
use anyhow::Result;

pub async fn execute(
    length: Option<usize>,
    code_type: CodeTypeArg,
    from: Option<String>,
    timeout: u64,
    poll_interval: u64,
) -> Result<()> {
    ui::print_module_header(&i18n::translate("modules.watch_code"));

    // 加载配置
    let cfg = load_config_with_spinner()?;

    // 创建监听选项
    let options = MonitorOptions {
        code_length: length,
        code_type: code_type.into(),
        from_filter: from,
        timeout,
        poll_interval,
    };

    // 显示监听参数
    ui::print_info(&i18n::translate("ui.monitor_starting"));
    println!();

    if let Some(len) = options.code_length {
        ui::print_info(&i18n::translate_args(
            "ui.monitor_length",
            &[("length", &len.to_string())],
        ));
    }

    ui::print_info(&i18n::translate_args(
        "ui.monitor_type",
        &[("type", &format!("{:?}", options.code_type))],
    ));

    if let Some(ref filter) = options.from_filter {
        ui::print_info(&i18n::translate_args(
            "ui.monitor_from",
            &[("from", filter)],
        ));
    }

    ui::print_info(&i18n::translate_args(
        "ui.monitor_timeout",
        &[("timeout", &options.timeout.to_string())],
    ));

    println!();
    ui::print_info(&i18n::translate("ui.monitor_waiting"));

    // 开始监听
    let monitor = MailMonitor::new(&cfg, options);
    match monitor.wait_for_code() {
        Ok(result) => {
            ui::print_success(&i18n::translate_args(
                "ui.code_found",
                &[("code", &result.code)],
            ));

            // 复制到剪贴板
            if let Err(e) = crate::util::clipboard::copy_to_clipboard(&result.code) {
                ui::print_error(&i18n::translate_args(
                    "ui.clipboard_failed",
                    &[("error", &e.to_string())],
                ));
            } else {
                ui::print_success(&i18n::translate("ui.clipboard_success"));
            }

            // 显示结果
            ui::print_result_box(&i18n::translate("ui.verification_code"), &result.code);
        }
        Err(e) => {
            ui::print_error(&i18n::translate_args(
                "ui.monitor_failed",
                &[("error", &e.to_string())],
            ));
            return Err(e);
        }
    }

    Ok(())
}
