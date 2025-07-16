use crate::util::i18n;
use colored::Colorize;
use indicatif::{ProgressBar, ProgressStyle};
use owo_colors::OwoColorize;
use prettytable::{Cell, Row, Table, format};
use std::time::Duration;

/// 主题颜色设置 - 使用 RGB 元组
pub struct Theme {
    pub primary: (u8, u8, u8),
    pub success: (u8, u8, u8),
    pub error: (u8, u8, u8),
    pub warning: (u8, u8, u8),
    pub info: (u8, u8, u8),
}

impl Default for Theme {
    fn default() -> Self {
        Self {
            primary: (255, 0, 255), // 洋红色
            success: (0, 255, 0),   // 绿色
            error: (255, 0, 0),     // 红色
            warning: (255, 255, 0), // 黄色
            info: (0, 0, 255),      // 蓝色
        }
    }
}

// 全局主题
static THEME: Theme = Theme {
    primary: (255, 0, 255), // 洋红色
    success: (0, 255, 0),   // 绿色
    error: (255, 0, 0),     // 红色
    warning: (255, 255, 0), // 黄色
    info: (0, 0, 255),      // 蓝色
};

/// 打印带有彩色的消息
pub fn print_message(prefix: &str, message: &str, color: (u8, u8, u8)) {
    println!(
        "{} {}",
        prefix.truecolor(color.0, color.1, color.2).bold(),
        message
    );
}

/// 打印配置项
pub fn print_config_item(key: &str, value: &str) {
    println!(
        "  {}: {}",
        key.truecolor(THEME.primary.0, THEME.primary.1, THEME.primary.2)
            .bold(),
        value.bright_white()
    );
}

/// 打印配置项（带配置键）
pub fn print_config_item_with_key(name: &str, value: &str, config_key: &str) {
    println!(
        "  {}: {} {}",
        name.truecolor(THEME.primary.0, THEME.primary.1, THEME.primary.2)
            .bold(),
        value.bright_white(),
        format!("({})", config_key).truecolor(100, 100, 100)
    );
}

/// 在两个 RGB 颜色之间进行线性插值
fn interpolate_rgb(color1: (u8, u8, u8), color2: (u8, u8, u8), t: f32) -> (u8, u8, u8) {
    let t = t.clamp(0.0, 1.0);
    let r = (color1.0 as f32 * (1.0 - t) + color2.0 as f32 * t) as u8;
    let g = (color1.1 as f32 * (1.0 - t) + color2.1 as f32 * t) as u8;
    let b = (color1.2 as f32 * (1.0 - t) + color2.2 as f32 * t) as u8;
    (r, g, b)
}

/// 打印渐变文本 - 使用 owo-colors 实现平滑渐变
pub fn print_gradient_text(text: &str, colors: &[(u8, u8, u8)]) {
    if colors.is_empty() {
        println!("{}", text.bright_white());
        return;
    }

    if colors.len() == 1 {
        let (r, g, b) = colors[0];
        println!("{}", text.truecolor(r, g, b).bold());
        return;
    }

    let chars: Vec<char> = text.chars().collect();
    let text_len = chars.len();

    if text_len == 0 {
        return;
    }

    for (i, &ch) in chars.iter().enumerate() {
        // 计算当前字符在整个文本中的位置比例
        let position_ratio = if text_len == 1 {
            0.0
        } else {
            i as f32 / (text_len - 1) as f32
        };

        // 计算在颜色数组中的精确位置
        let color_position = position_ratio * (colors.len() - 1) as f32;
        let color_index = color_position.floor() as usize;
        let color_fraction = color_position - color_index as f32;

        // 进行颜色插值
        let interpolated_rgb = if color_index >= colors.len() - 1 {
            colors[colors.len() - 1]
        } else {
            interpolate_rgb(colors[color_index], colors[color_index + 1], color_fraction)
        };

        // 使用 owo-colors 的 truecolor 方法显示插值后的颜色
        print!(
            "{}",
            ch.to_string()
                .truecolor(interpolated_rgb.0, interpolated_rgb.1, interpolated_rgb.2)
                .bold()
        );
    }
    println!();
}

/// 打印渐变线条 - 使用 owo-colors 实现平滑渐变
pub fn print_gradient_line(length: usize, colors: &[(u8, u8, u8)]) {
    if colors.is_empty() {
        println!("{}", "─".repeat(length).bright_white());
        return;
    }

    if colors.len() == 1 {
        let (r, g, b) = colors[0];
        println!("{}", "━".repeat(length).truecolor(r, g, b));
        return;
    }

    if length == 0 {
        return;
    }

    // 使用更现代的线条字符
    let line_char = "━"; // 更粗的线条字符

    for i in 0..length {
        // 计算当前位置比例
        let position_ratio = if length == 1 {
            0.0
        } else {
            i as f32 / (length - 1) as f32
        };

        // 计算在颜色数组中的精确位置
        let color_position = position_ratio * (colors.len() - 1) as f32;
        let color_index = color_position.floor() as usize;
        let color_fraction = color_position - color_index as f32;

        // 进行颜色插值
        let interpolated_rgb = if color_index >= colors.len() - 1 {
            colors[colors.len() - 1]
        } else {
            interpolate_rgb(colors[color_index], colors[color_index + 1], color_fraction)
        };

        // 使用 owo-colors 的 truecolor 方法显示插值后的颜色
        print!(
            "{}",
            line_char.truecolor(interpolated_rgb.0, interpolated_rgb.1, interpolated_rgb.2)
        );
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
    println!(
        "\n{}",
        divider.truecolor(THEME.primary.0, THEME.primary.1, THEME.primary.2)
    );
    println!(
        "  {}",
        title
            .truecolor(THEME.primary.0, THEME.primary.1, THEME.primary.2)
            .bold()
    );
    println!(
        "{}\n",
        divider.truecolor(THEME.primary.0, THEME.primary.1, THEME.primary.2)
    );
}

/// 打印带有标题的信息块 - 现代化版本
pub fn print_card(title: &str, content: &str) {
    // 更好的间距
    println!();

    // 现代化的卡片设计，使用更好的颜色组合
    print_gradient_text(
        &format!("📋 {}", title),
        &[(0, 255, 0), (0, 255, 255)], // 亮绿色到亮青色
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
    println!(
        "  {} {}",
        command
            .truecolor(THEME.primary.0, THEME.primary.1, THEME.primary.2)
            .bold(),
        description
    );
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

    // 主标题 - 使用更丰富的渐变，更多颜色过渡
    print_gradient_text(
        &format!("🚀 {} v{}", app_title, version),
        &[
            (255, 0, 150), // 粉红
            (150, 0, 255), // 紫色
            (0, 150, 255), // 蓝色
            (0, 255, 200), // 青绿色
        ],
    );

    // 副标题 - 稍微淡一些的颜色，添加缩进
    print_gradient_text(
        &format!("   {}", app_subtitle),
        &[
            (100, 200, 255), // 淡蓝色
            (150, 150, 255), // 淡紫色
        ],
    );

    // 简洁的分隔线，长度适中，使用更柔和的渐变
    println!();
    print_gradient_line(
        60,
        &[
            (255, 100, 200), // 粉色
            (100, 200, 255), // 蓝色
            (100, 255, 200), // 绿色
        ],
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
        &[
            (0, 255, 200),   // 青绿色
            (200, 100, 255), // 紫色
        ],
    );

    // 简洁的下划线，稍微短一些
    print_gradient_line(
        title.chars().count() + 2,
        &[
            (0, 200, 255),   // 蓝色
            (100, 255, 150), // 绿色
        ],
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
        &[
            (100, 255, 255), // 亮青色
            (150, 150, 255), // 淡紫色
            (255, 150, 200), // 粉色
        ],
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
