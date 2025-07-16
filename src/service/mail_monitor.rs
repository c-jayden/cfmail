use crate::config::Config;
use crate::util::i18n::{translate, translate_args};
use anyhow::{Context, Result, anyhow};
use chrono::{DateTime, Utc};
use imap::Session;
use mail_parser::Message;
use regex::Regex;

/// 验证码类型
#[derive(Debug, Clone, Copy)]
pub enum CodeType {
    /// 纯数字
    Numeric,
    /// 字母数字混合
    Alphanumeric,
    /// 任意字符
    Any,
}

impl CodeType {
    /// 获取对应的正则表达式模式
    fn pattern(&self, length: Option<usize>) -> String {
        match self {
            Self::Numeric => {
                if let Some(len) = length {
                    format!(r"\b\d{{{}}}\b", len)
                } else {
                    r"\b\d{4,8}\b".to_string()
                }
            }
            Self::Alphanumeric => {
                if let Some(len) = length {
                    format!(r"\b[A-Za-z0-9]{{{}}}\b", len)
                } else {
                    r"\b[A-Za-z0-9]{4,8}\b".to_string()
                }
            }
            Self::Any => {
                if let Some(len) = length {
                    format!(r"\b\S{{{}}}\b", len)
                } else {
                    r"\b\S{4,8}\b".to_string()
                }
            }
        }
    }
}

/// 邮箱监听配置选项
pub struct MonitorOptions {
    /// 验证码长度
    pub code_length: Option<usize>,
    /// 验证码类型
    pub code_type: CodeType,
    /// 发件人过滤
    pub from_filter: Option<String>,
    /// 超时时间（秒）
    pub timeout: u64,
    /// 轮询间隔（秒）
    pub poll_interval: u64,
}

impl Default for MonitorOptions {
    fn default() -> Self {
        Self {
            code_length: None,
            code_type: CodeType::Numeric,
            from_filter: None,
            timeout: 300,      // 5分钟超时
            poll_interval: 10, // 10秒轮询一次
        }
    }
}

/// 邮件验证码结果
pub struct CodeResult {
    /// 提取到的验证码
    pub code: String,
    /// 来源邮件标题
    #[allow(dead_code)]
    pub subject: String,
    /// 发件人
    #[allow(dead_code)]
    pub from: String,
}

/// 邮件监听器
pub struct MailMonitor<'a> {
    config: &'a Config,
    options: MonitorOptions,
}

impl<'a> MailMonitor<'a> {
    /// 创建新的邮件监听器
    pub fn new(config: &'a Config, options: MonitorOptions) -> Self {
        Self { config, options }
    }

    /// 连接到IMAP服务器
    fn connect_imap(&self) -> Result<Session<native_tls::TlsStream<std::net::TcpStream>>> {
        let tls = native_tls::TlsConnector::builder()
            .min_protocol_version(Some(native_tls::Protocol::Tlsv12)) // 强制使用TLS 1.2或更高版本
            .build()
            .context(translate("errors.create_tls_connector"))?;

        // 连接到服务器
        let client = imap::connect(
            (
                self.config.smtp.imap_server.as_str(),
                self.config.smtp.imap_port,
            ),
            self.config.smtp.imap_server.as_str(),
            &tls,
        )
        .context(translate("errors.connect_imap"))?;

        // 登录
        let mut imap_session = client
            .login(&self.config.smtp.username, &self.config.smtp.password)
            .map_err(|e| {
                anyhow!(translate_args(
                    "errors.imap_login_failed",
                    &[("error", &format!("{:?}", e.0))]
                ))
            })?;

        // 选择收件箱
        imap_session
            .select("INBOX")
            .context(translate("errors.select_inbox"))?;

        Ok(imap_session)
    }

    /// 创建验证码提取正则表达式
    fn create_regex(&self) -> Result<Regex> {
        let pattern = self.options.code_type.pattern(self.options.code_length);
        Regex::new(&pattern).context(translate("errors.create_regex"))
    }

    /// 获取消息的纯文本内容
    fn get_message_text(&self, message: &Message) -> Option<String> {
        message.text_bodies().next().and_then(|part| {
            std::str::from_utf8(part.contents())
                .ok()
                .map(|s| s.to_string())
        })
    }

    /// 获取消息的HTML内容
    fn get_message_html(&self, message: &Message) -> Option<String> {
        message.html_bodies().next().and_then(|part| {
            std::str::from_utf8(part.contents())
                .ok()
                .map(|s| s.to_string())
        })
    }

    /// 从文本中提取验证码 - 优化版本
    fn extract_code_from_text(&self, text: &str, regex: &Regex) -> Option<String> {
        // 智能验证码提取模式 - 按优先级排序
        let smart_patterns = [
            // 高优先级：明确的验证码标识
            r"(?i)(?:verification|verify|auth|confirm|security)\s*code[:\s]*([A-Za-z0-9]{4,8})\b",
            r"(?i)(?:enter|use|input)\s*(?:the\s*)?code[:\s]*([A-Za-z0-9]{4,8})\b",
            r"(?i)your\s*(?:verification\s*)?code[:\s]*([A-Za-z0-9]{4,8})\b",
            // 中优先级：常见格式
            r"(?i)code[:\s]*([A-Za-z0-9]{4,8})\b",
            r"(?i)(?:pin|otp|token)[:\s]*([A-Za-z0-9]{4,8})\b",
            // 低优先级：独立数字块（避免误匹配年份等）
            r"(?m)^[\s]*([0-9]{4,8})[\s]*$",
        ];

        // 按优先级尝试匹配
        for pattern in &smart_patterns {
            if let Ok(re) = Regex::new(pattern) {
                if let Some(caps) = re.captures(text) {
                    if let Some(m) = caps.get(1) {
                        let code = m.as_str();
                        // 过滤明显不是验证码的数字（如年份）
                        if !self.is_likely_year_or_date(code) {
                            return Some(code.to_string());
                        }
                    }
                }
            }
        }

        // 最后使用用户指定的正则表达式
        if let Some(caps) = regex.captures(text) {
            if let Some(m) = caps.get(0) {
                let code = m.as_str();
                if !self.is_likely_year_or_date(code) {
                    return Some(code.to_string());
                }
            }
        }

        None
    }

    /// 判断是否可能是年份或日期（避免误匹配）
    fn is_likely_year_or_date(&self, code: &str) -> bool {
        if let Ok(num) = code.parse::<u32>() {
            // 避免匹配年份 (1900-2100)
            if code.len() == 4 && (1900..=2100).contains(&num) {
                return true;
            }
            // 避免匹配日期格式的数字
            if code.len() == 8 && num > 19000000 && num < 21000000 {
                return true;
            }
        }
        false
    }

    /// 从邮件中提取验证码
    fn extract_code_from_message(&self, message: &Message, regex: &Regex) -> Option<String> {
        // 首先尝试从纯文本中提取
        if let Some(text) = self.get_message_text(message) {
            if let Some(code) = self.extract_code_from_text(&text, regex) {
                return Some(code);
            }
        }

        // 如果纯文本中没有找到，尝试从HTML中提取
        if let Some(html) = self.get_message_html(message) {
            let text = html2text::from_read(html.as_bytes(), 80);
            if let Some(code) = self.extract_code_from_text(&text, regex) {
                return Some(code);
            }
        }

        None
    }

    /// 检查邮件是否符合过滤条件
    #[allow(dead_code)]
    fn is_matching_filter(&self, message: &Message) -> bool {
        // 检查发件人过滤
        if let Some(filter) = &self.options.from_filter {
            // 获取发件人和检查匹配
            let from_matches = message
                .headers()
                .iter()
                .filter(|header| header.name().eq_ignore_ascii_case("from"))
                .any(|header| {
                    // value()直接返回HeaderValue而不是Option<T>
                    let value = header.value();
                    let value_str = value.as_text_ref().unwrap_or("");
                    value_str.to_lowercase().contains(&filter.to_lowercase())
                });

            if !from_matches {
                return false;
            }
        }

        true
    }

    /// 获取消息接收时间
    #[allow(dead_code)]
    fn get_message_date(&self, message: &Message) -> Option<DateTime<Utc>> {
        // 尝试获取日期头信息
        for header in message.headers() {
            if header.name().eq_ignore_ascii_case("date") {
                // value()直接返回HeaderValue而不是Option<T>
                let value = header.value();
                if let Some(date_str) = value.as_text_ref() {
                    // 尝试从字符串解析日期
                    if let Ok(date) = chrono::DateTime::parse_from_rfc2822(date_str) {
                        return Some(date.with_timezone(&Utc));
                    }
                }
            }
        }

        // 如果没有有效日期，使用当前时间
        Some(Utc::now())
    }

    /// 获取邮件标题
    fn get_message_subject(&self, message: &Message) -> String {
        for header in message.headers() {
            if header.name().eq_ignore_ascii_case("subject") {
                let value = header.value();
                if let Some(subject) = value.as_text_ref() {
                    return subject.to_string();
                }
            }
        }

        translate("errors.no_subject")
    }

    /// 获取发件人 - 优化版本，移除调试输出
    fn get_message_sender(&self, message: &Message) -> String {
        // 1. 尝试通过 mail_parser API 获取发件人
        if let Some(from_text) = message.from().as_text_ref() {
            return self.parse_sender_format(from_text);
        }

        // 2. 直接查找From头部
        for header in message.headers() {
            if header.name().eq_ignore_ascii_case("from") {
                if let Some(from_text) = header.value().as_text_ref() {
                    return self.parse_sender_format(from_text);
                }
            }
        }

        translate("errors.unknown_sender")
    }

    /// 解析发件人格式（支持 "Name <email>" 和 "email" 格式）
    fn parse_sender_format(&self, from_text: &str) -> String {
        // 处理 "Name <email>" 格式
        if let Some(email_start) = from_text.find('<') {
            if let Some(email_end) = from_text.find('>') {
                if email_start < email_end {
                    let name = from_text[0..email_start].trim();
                    let email = &from_text[email_start + 1..email_end];

                    if !name.is_empty() && !email.is_empty() {
                        return format!("{} <{}>", name, email);
                    } else if !email.is_empty() {
                        return email.to_string();
                    }
                }
            }
        }

        // 直接返回原始文本（可能是纯邮箱地址）
        from_text.trim().to_string()
    }

    /// 等待验证码邮件 - 优化版本
    pub fn wait_for_code(&self) -> Result<CodeResult> {
        let start_time = std::time::Instant::now();
        let timeout_duration = std::time::Duration::from_secs(self.options.timeout);
        let poll_interval = std::time::Duration::from_secs(self.options.poll_interval);

        // 创建正则表达式
        let regex = self.create_regex()?;

        // 构建搜索条件
        let search_criteria = if let Some(ref sender) = self.options.from_filter {
            format!("UNSEEN FROM \"{}\"", sender)
        } else {
            "UNSEEN".to_string()
        };

        // 重试计数器
        let mut retry_count = 0;
        const MAX_RETRIES: usize = 3;

        while start_time.elapsed() < timeout_duration {
            // 连接IMAP服务器
            let mut imap_session = match self.connect_imap() {
                Ok(session) => session,
                Err(e) => {
                    // 连接失败，增加重试计数
                    retry_count += 1;
                    if retry_count > MAX_RETRIES {
                        return Err(anyhow!(translate_args(
                            "errors.imap_connection_failed_max_retries",
                            &[("error", &e.to_string())]
                        )));
                    }

                    // 指数退避重试
                    let backoff = std::cmp::min(
                        poll_interval.saturating_mul(retry_count as u32),
                        std::time::Duration::from_secs(30),
                    );
                    std::thread::sleep(backoff);
                    continue;
                }
            };

            // 连接成功，重置重试计数
            retry_count = 0;

            // 搜索未读邮件
            let seq_nums = match imap_session.search(&search_criteria) {
                Ok(nums) => nums,
                Err(_) => {
                    let _ = imap_session.logout();
                    std::thread::sleep(poll_interval);
                    continue;
                }
            };

            if !seq_nums.is_empty() {
                // 从新到旧排序
                let mut seq_nums_vec: Vec<_> = seq_nums.iter().collect();
                seq_nums_vec.sort_by(|a, b| b.cmp(a));

                // 处理邮件
                for seq_num in seq_nums_vec {
                    let fetch_result = match imap_session.fetch(seq_num.to_string(), "RFC822") {
                        Ok(result) => result,
                        Err(_) => continue,
                    };

                    for message in fetch_result.iter() {
                        if let Some(body) = message.body() {
                            if let Some(mail) = mail_parser::Message::parse(body) {
                                // 尝试从邮件中提取验证码
                                if let Some(code) = self.extract_code_from_message(&mail, &regex) {
                                    // 从邮件头获取发件人信息
                                    let from = self.get_message_sender(&mail);
                                    // 从邮件头获取主题
                                    let subject = self.get_message_subject(&mail);

                                    // 安全地退出IMAP会话
                                    let _ = imap_session.logout();

                                    return Ok(CodeResult {
                                        code,
                                        from,
                                        subject,
                                    });
                                }
                            }
                        }
                    }
                }
            }

            // 安全地退出IMAP会话
            let _ = imap_session.logout();

            // 等待下一次轮询
            std::thread::sleep(poll_interval);
        }

        Err(anyhow!(translate("commands.watch.timeout")))
    }
}
