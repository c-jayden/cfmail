use crate::cli::LocaleAction;
use crate::config;
use crate::ui;
use crate::util::i18n;
use anyhow::Result;
use std::io::{self, Write};

pub async fn execute(action: &Option<LocaleAction>) -> Result<()> {
    ui::print_module_header(&i18n::translate("modules.locale"));

    match action {
        Some(LocaleAction::List) => execute_list().await,
        Some(LocaleAction::Set { language }) => execute_set(language).await,
        None => execute_interactive().await,
    }
}

async fn execute_list() -> Result<()> {
    ui::print_gradient_text(
        &i18n::translate("locale.available_languages"),
        &[(100, 255, 200), (255, 100, 200)],
    );
    println!();

    let languages = get_supported_languages();
    for (i, (code, name)) in languages.iter().enumerate() {
        println!("  {}. {} ({})", i + 1, name, code);
    }

    println!();
    ui::print_info(&i18n::translate("locale.set_hint"));

    Ok(())
}

async fn execute_set(language: &str) -> Result<()> {
    // 验证语言代码
    if i18n::SupportedLocale::from_str(language).is_none() {
        ui::print_error(&i18n::translate_args(
            "locale.invalid_language",
            &[("language", language)],
        ));
        ui::print_info(&i18n::translate("locale.available_hint"));
        return Ok(());
    }

    // 设置语言到配置文件
    match config::Config::set_config_value("language", language) {
        Ok(_) => {
            ui::print_success(&i18n::translate_args(
                "locale.set_success",
                &[("language", language)],
            ));

            // 立即应用语言设置
            if let Some(locale) = i18n::SupportedLocale::from_str(language) {
                i18n::set_locale(locale);
                ui::print_info(&i18n::translate("locale.applied"));
            }
        }
        Err(e) => {
            ui::print_error(&i18n::translate_args(
                "locale.set_failed",
                &[("error", &e.to_string())],
            ));
            return Err(e);
        }
    }

    Ok(())
}

async fn execute_interactive() -> Result<()> {
    ui::print_gradient_text(
        &i18n::translate("locale.interactive_title"),
        &[(100, 255, 200), (255, 100, 200)],
    );
    println!();

    ui::print_info(&i18n::translate("locale.interactive_intro"));
    println!();

    let languages = get_supported_languages();

    // 显示当前语言
    let current_config = config::Config::load().ok();
    if let Some(config) = &current_config {
        let current_name = get_language_name(&config.language);
        ui::print_info(&i18n::translate_args(
            "locale.current_language",
            &[("language", current_name)],
        ));
        println!();
    }

    // 显示可选语言
    ui::print_info(&i18n::translate("locale.select_prompt"));
    for (i, (code, name)) in languages.iter().enumerate() {
        println!("  {}. {} ({})", i + 1, name, code);
    }

    println!();
    print!("{}", i18n::translate("locale.enter_number"));
    io::stdout().flush()?;

    let mut input = String::new();
    io::stdin().read_line(&mut input)?;

    let choice: usize = match input.trim().parse::<usize>() {
        Ok(n) if n > 0 && n <= languages.len() => n - 1,
        _ => {
            ui::print_error(&i18n::translate("locale.invalid_choice"));
            return Ok(());
        }
    };

    let (selected_code, selected_name) = &languages[choice];

    // 确认选择
    ui::print_info(&i18n::translate_args(
        "locale.confirm_selection",
        &[("language", selected_name)],
    ));
    print!("{}", i18n::translate("locale.confirm_prompt"));
    io::stdout().flush()?;

    let mut confirm = String::new();
    io::stdin().read_line(&mut confirm)?;

    if !confirm.trim().to_lowercase().starts_with('y') {
        ui::print_info(&i18n::translate("locale.cancelled"));
        return Ok(());
    }

    // 设置语言
    execute_set(selected_code).await?;

    Ok(())
}

fn get_supported_languages() -> Vec<(&'static str, &'static str)> {
    vec![("en", "English"), ("zh", "简体中文")]
}

fn get_language_name(code: &str) -> &'static str {
    match code {
        "en" => "English",
        "zh" => "简体中文",
        _ => "Unknown",
    }
}
