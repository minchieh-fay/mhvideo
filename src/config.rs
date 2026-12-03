use anyhow::{Context, Result, bail};

/// 保存模型服务地址、鉴权信息和模型名称。
pub struct Settings {
    pub api_key: String,
    pub api_base: String,
    pub chat_model: String,
    pub image_model: String,
    pub video_model: String,
}

impl Settings {
    /// 从环境变量读取模型配置并填充文档约定的默认值。
    pub fn from_env() -> Result<Self> {
        let api_key = std::env::var("AGENT_API_KEY")
            .context("缺少必需的环境变量 AGENT_API_KEY")?;
        if api_key.trim().is_empty() {
            bail!("环境变量 AGENT_API_KEY 不能为空");
        }
        Ok(Self {
            api_key,
            api_base: get_env("AGENT_API_BASE", "https://api.agnes-ai.cn/v1"),
            chat_model: get_env("AGENT_MODEL", "agnes-3.0-flash"),
            image_model: get_env("AGENT_IMAGE_MODEL", "agnes-image-2.5-flash"),
            video_model: get_env("AGENT_VIDEO_MODEL", "agnes-video-2.5-flash"),
        })
    }
}

/// 读取环境变量，变量缺失或为空时采用默认值。
fn get_env(name: &str, default: &str) -> String {
    std::env::var(name)
        .ok()
        .filter(|value| !value.trim().is_empty())
        .unwrap_or_else(|| default.to_owned())
}
