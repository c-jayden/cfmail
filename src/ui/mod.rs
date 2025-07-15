use crate::api::cloudflare::models::EmailAliasInfo;
use crate::util::i18n;
use colored::*;
use indicatif::{ProgressBar, ProgressStyle};
use prettytable::{Cell, Row, Table, format};
use std::time::Duration;

/// 主题颜色设置
pub struct Theme {
    pub primary: colored::Color,
    pub secondary: colored::Color,
    pub success: colored::Color,
    pub error: colored::Color,
    pub warning: colored::Color,
    pub info: colored::Color,
}

impl Default for Theme {
    fn default() -> Self {
        Self {
            primary: colored::Color::Magenta, // 主色调
            secondary: colored::Color::Cyan,  // 次要色调
            success: colored::Color::Green,   // 成功
            error: colored::Color::Red,       // 错误
            warning: colored::Color::Yellow,  // 警告
            info: colored::Color::Blue,       // 信息
        }
    }
}

// 全局主题
static THEME: Theme = Theme {
    primary: colored::Color::Magenta,
    secondary: colored::Color::Cyan,
    success: colored::Color::Green,
    error: colored::Color::Red,
    warning: colored::Color::Yellow,
    info: colored::Color::Blue,
};

/// 打印带有彩色的消息
pub fn print_message(prefix: &str, message: &str, color: colored::Color) {
    println!("{} {}", prefix.color(color).bold(), message);
}

/// 打印渐变文本 - 改进的平滑渐变效果
pub fn print_gradient_text(text: &str, colors: &[colored::Color]) {
    if colors.is_empty() {
        println!("{}", text.bright_white());
        return;
    }

    if colors.len() == 1 {
        println!("{}", text.color(colors[0]).bold());
        return;
    }

    let chars: Vec<char> = text.chars().collect();
    let text_len = chars.len();

    if text_len == 0 {
        return;
    }

    // 为更平滑的渐变效果，使用更精细的颜色分布
    let total_segments = colors.len() - 1;

    for (i, &ch) in chars.iter().enumerate() {
        // 计算当前字符在整个文本中的位置比例
        let position_ratio = if text_len == 1 {
            0.0
        } else {
            i as f32 / (text_len - 1) as f32
        };

        // 计算在颜色数组中的位置
        let color_position = position_ratio * total_segments as f32;
        let color_index = color_position.floor() as usize;

        // 选择颜色，确保不越界
        let color = if color_index >= colors.len() - 1 {
            colors[colors.len() - 1]
        } else {
            // 可以在这里实现更复杂的颜色插值，但现在使用简单的选择
            colors[color_index]
        };

        print!("{}", ch.to_string().color(color).bold());
    }
    println!();
}

/// 打印渐变线条 - 改进版本
pub fn print_gradient_line(length: usize, colors: &[colored::Color]) {
    if colors.is_empty() {
        println!("{}", "─".repeat(length).bright_white());
        return;
    }

    if colors.len() == 1 {
        println!("{}", "─".repeat(length).color(colors[0]));
        return;
    }

    // 使用更现代的线条字符
    let line_char = "━"; // 更粗的线条字符

    // 为更平滑的渐变效果
    let total_segments = colors.len() - 1;

    for i in 0..length {
        // 计算当前位置比例
        let position_ratio = if length == 1 {
            0.0
        } else {
            i as f32 / (length - 1) as f32
        };

        // 计算在颜色数组中的位置
        let color_position = position_ratio * total_segments as f32;
        let color_index = color_position.floor() as usize;

        // 选择颜色，确保不越界
        let color = if color_index >= colors.len() - 1 {
            colors[colors.len() - 1]
        } else {
            colors[color_index]
        };

        print!("{}", line_char.color(color));
    }
    println!();
}

/// 打印成功消息
pub fn print_success(message: &str) {
    print_message("✓", message, THEME.success);
}

/// 打印错误消息
pub fn print_error(message: &str) {
    print_message("✗", message, THEME.error);
}

/// 打印信息
pub fn print_info(message: &str) {
    print_message("ℹ", message, THEME.info);
}

/// 打印警告
pub fn print_warning(message: &str) {
    print_message("⚠", message, THEME.warning);
}

/// 打印高亮标题
#[allow(dead_code)]
pub fn print_title(title: &str) {
    let divider = "─".repeat(title.len() + 4);
    println!("\n{}", divider.color(THEME.primary));
    println!("  {}", title.color(THEME.primary).bold());
    println!("{}\n", divider.color(THEME.primary));
}

/// 打印带有标题的信息块 - 现代化版本
pub fn print_card(title: &str, content: &str) {
    // 更好的间距
    println!();

    // 现代化的卡片设计，使用更好的颜色组合
    print_gradient_text(
        &format!("📋 {}", title),
        &[colored::Color::BrightGreen, colored::Color::BrightCyan],
    );

    // 内容区域，更好的缩进和颜色
    println!();
    for line in content.lines() {
        if line.trim().is_empty() {
            println!();
        } else {
            println!("    {}", line.bright_white().bold());
        }
    }

    println!();
}

/// 打印命令帮助
#[allow(dead_code)]
pub fn print_command_help(command: &str, description: &str) {
    println!("  {} {}", command.color(THEME.primary).bold(), description);
}

/// 创建加载中动画
pub fn create_spinner(message: &str) -> ProgressBar {
    let pb = ProgressBar::new_spinner();
    pb.set_style(
        ProgressStyle::default_spinner()
            .tick_chars("⠁⠂⠄⡀⢀⠠⠐⠈ ")
            .template("{spinner:.magenta} {msg}")
            .unwrap(),
    );
    pb.set_message(message.to_string());
    pb.enable_steady_tick(Duration::from_millis(80));
    pb
}

/// 展示完成消息并停止加载动画
pub fn spinner_success(spinner: &ProgressBar, message: &str) {
    spinner.finish_and_clear();
    println!("{} {}", "✓".green().bold(), message);
}

/// 展示错误消息并停止加载动画
pub fn spinner_error(spinner: &ProgressBar, message: &str) {
    spinner.finish_and_clear();
    println!("{} {}", "✗".red().bold(), message);
}

/// 打印应用程序标题 - 现代化版本
pub fn print_app_header() {
    let version = env!("CARGO_PKG_VERSION");
    let app_title = i18n::translate("ui.app_title");
    let app_subtitle = i18n::translate("ui.app_subtitle");

    // 现代化的标题设计，更好的间距
    println!("\n");

    // 主标题 - 使用更丰富的渐变
    print_gradient_text(
        &format!("🚀 {} v{}", app_title, version),
        &[
            colored::Color::BrightMagenta,
            colored::Color::BrightBlue,
            colored::Color::BrightCyan,
        ],
    );

    // 副标题 - 稍微淡一些的颜色，添加缩进
    print_gradient_text(
        &format!("   {}", app_subtitle),
        &[colored::Color::Cyan, colored::Color::Blue],
    );

    // 简洁的分隔线，长度适中
    println!();
    print_gradient_line(
        60,
        &[colored::Color::BrightMagenta, colored::Color::BrightCyan],
    );
    println!();
}

/// 打印功能模块标题 - 现代化版本
pub fn print_module_header(title: &str) {
    // 更好的间距
    println!();

    // 使用简洁的现代设计，更好的图标和颜色
    print_gradient_text(
        &format!("▶ {}", title),
        &[colored::Color::BrightCyan, colored::Color::BrightMagenta],
    );

    // 简洁的下划线，稍微短一些
    print_gradient_line(
        title.chars().count() + 2,
        &[colored::Color::Cyan, colored::Color::Blue],
    );

    println!();
}

/// 打印带有进度和状态的列表项
#[allow(dead_code)]
pub fn print_list_item(index: usize, text: &str, status: Option<&str>) {
    let index_str = format!("{}.", index + 1);
    print!(
        "{} {}",
        index_str.bright_cyan().bold(),
        text.bright_yellow()
    );

    if let Some(status_text) = status {
        let lower_status = status_text.to_lowercase();
        // 检查状态文本是否包含关键词，支持多语言
        let is_success = lower_status.contains("success")
            || lower_status.contains("active")
            || lower_status.contains("成功")
            || lower_status.contains("活跃");

        let is_error = lower_status.contains("fail")
            || lower_status.contains("error")
            || lower_status.contains("失败")
            || lower_status.contains("错误");

        if is_success {
            println!(" [{}]", status_text.green());
        } else if is_error {
            println!(" [{}]", status_text.red());
        } else {
            println!(" [{}]", status_text.yellow());
        }
    } else {
        println!();
    }
}

/// 打印章节标题（简化版）
fn print_section_title(title: &str) {
    println!("\n{}", title.color(THEME.primary).bold());
    println!("{}", "─".repeat(title.len()).color(THEME.secondary));
}

/// 打印结果框（简化版）
pub fn print_result_box(title: &str, value: &str) {
    print_card(title, value);
}

/// 打印表格
#[allow(dead_code)]
pub fn print_table<T: ToString>(headers: &[&str], rows: &[Vec<T>]) {
    // 创建表格
    let mut table = Table::new();

    // 设置表格格式 - 使用带圆角的边框样式
    table.set_format(*format::consts::FORMAT_BOX_CHARS);

    // 添加标题行
    let header_row = Row::new(
        headers
            .iter()
            .map(|h| Cell::new(h).style_spec("bFc"))
            .collect(),
    );
    table.add_row(header_row);

    // 添加数据行
    for row in rows {
        let cells: Vec<Cell> = row
            .iter()
            .map(|cell| Cell::new(&cell.to_string()))
            .collect();
        table.add_row(Row::new(cells));
    }

    // 打印表格
    table.printstd();
    println!();
}

/// 打印别名表格 - 现代化版本（兼容旧接口）
pub fn print_aliases_table(aliases: &[String]) {
    if aliases.is_empty() {
        print_warning(&i18n::translate("ui.no_aliases"));
        return;
    }

    // 创建表格标题
    print_gradient_text(
        &i18n::translate_args(
            "ui.active_aliases",
            &[("count", &aliases.len().to_string())],
        ),
        &[colored::Color::Cyan, colored::Color::Blue],
    );

    println!();

    // 创建现代化表格
    let mut table = Table::new();
    // 使用更简洁的边框样式
    table.set_format(*format::consts::FORMAT_CLEAN);

    // 添加标题行
    table.set_titles(Row::new(vec![
        Cell::new(&i18n::translate("ui.table.number")).style_spec("bFc"),
        Cell::new(&i18n::translate("ui.table.email_alias")).style_spec("bFc"),
        Cell::new(&i18n::translate("ui.table.status")).style_spec("bFc"),
    ]));

    // 添加数据行
    for (i, alias) in aliases.iter().enumerate() {
        table.add_row(Row::new(vec![
            Cell::new(&format!("{}.", i + 1)).style_spec("Fc"),
            Cell::new(alias).style_spec("Fy"),
            Cell::new(&i18n::translate("ui.table.active")).style_spec("Fg"),
        ]));
    }

    // 打印表格
    table.printstd();
    println!();
}

/// 打印包含状态的别名表格 - 现代化版本
pub fn print_aliases_table_with_status(
    alias_infos: &[crate::api::cloudflare::models::EmailAliasInfo],
) {
    if alias_infos.is_empty() {
        print_warning(&i18n::translate("ui.no_aliases"));
        return;
    }

    // 创建表格标题，更好的间距
    println!();
    print_gradient_text(
        &i18n::translate_args(
            "ui.active_aliases",
            &[("count", &alias_infos.len().to_string())],
        ),
        &[colored::Color::BrightCyan, colored::Color::BrightBlue],
    );

    println!();

    // 创建现代化表格
    let mut table = Table::new();
    // 使用更简洁的样式
    table.set_format(*format::consts::FORMAT_CLEAN);

    // 添加标题行，使用更好的样式
    table.set_titles(Row::new(vec![
        Cell::new(&i18n::translate("ui.table.number")).style_spec("bFc"),
        Cell::new(&i18n::translate("ui.table.email_alias")).style_spec("bFc"),
        Cell::new(&i18n::translate("ui.table.status")).style_spec("bFc"),
    ]));

    // 添加数据行
    for (i, alias_info) in alias_infos.iter().enumerate() {
        let status_text = if alias_info.enabled {
            "✓ Active"
        } else {
            "✗ Disabled"
        };

        let status_style = if alias_info.enabled { "Fg" } else { "Fr" };

        table.add_row(Row::new(vec![
            Cell::new(&format!("{}.", i + 1)).style_spec("Fc"),
            Cell::new(&alias_info.email).style_spec("Fy"),
            Cell::new(status_text).style_spec(status_style),
        ]));
    }

    // 打印表格
    table.printstd();
    println!();
}
