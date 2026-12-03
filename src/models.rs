use crate::config::Settings;
use anyhow::{Context, Result, bail};
use rig_core::{
    completion::{CompletionRequest, AssistantContent},
    providers::openai::OpenAIConfig,
};

/// 使用 Rig 将原始剧本整理为可执行的分镜计划。
pub async fn create_plan(settings: &Settings, script: &str) -> Result<String> {
    let config = OpenAIConfig::new(settings.api_key.clone());
    let mut config = config;
    config.base_url = settings.api_base.clone();
    let model = config.client().completion(settings.chat_model.clone());
    let prompt = format!(
        "你是梦幻西游手游短片编剧。请把剧本整理成严格 JSON，不要 Markdown。\
         JSON 包含 title、tone、characters 数组、shots 数组；每个 shot 包含 scene、prompt、dialogue、seconds、continuity。\
         镜头时长为 4 到 12 秒，中文对白按每秒约 5 个字估算并留出表演停顿。\
         continuity 只能是 continue 或 cut。所有画面应适合 4:3、960x720，并要求中文字幕。\n剧本：{script}"
    );
    let request = CompletionRequest::new(prompt);
    let response = model.call(request).await.context("Rig 剧本分析请求失败")?;
    let text = response
        .choice
        .into_iter()
        .filter_map(|content| match content {
            AssistantContent::Text(content) => Some(content.text),
            _ => None,
        })
        .collect::<String>();
    if text.trim().is_empty() {
        bail!("模型没有返回分镜计划");
    }
    Ok(text)
}
