use crate::config::Settings;
use anyhow::{Context, Result, bail};
use base64::Engine;
use reqwest::Client;
use serde::{Deserialize, Serialize};
use std::{path::Path, time::Duration};

/// 表示模型整理后可供视频服务消费的影片分镜计划。
#[derive(Debug, Deserialize, Serialize)]
pub struct VideoPlan {
    pub title: String,
    pub tone: String,
    #[serde(default)]
    pub characters: Vec<Character>,
    pub shots: Vec<Shot>,
}

/// 保存剧本中的角色身份和视觉性格描述。
#[derive(Debug, Deserialize, Serialize)]
pub struct Character {
    pub name: String,
    #[serde(default)]
    pub description: String,
}

/// 保存一个场景的画面、台词、时长和转场信息。
#[derive(Debug, Deserialize, Serialize)]
pub struct Shot {
    pub scene: String,
    pub prompt: String,
    #[serde(default)]
    pub dialogue: String,
    pub seconds: u8,
    #[serde(default = "default_continuity")]
    pub continuity: String,
}

/// 记录视频生成服务创建异步任务后的任务编号。
#[derive(Debug, Deserialize)]
struct CreateTaskResponse {
    video_id: Option<String>,
    id: Option<String>,
    task_id: Option<String>,
}

/// 记录异步视频任务状态和生成文件地址。
#[derive(Debug, Deserialize)]
struct TaskStatus {
    status: String,
    url: Option<String>,
    error: Option<serde_json::Value>,
}

/// 生成分镜默认的连续镜头标记。
fn default_continuity() -> String {
    "cut".to_owned()
}

/// 将模型返回文本解析为强类型分镜计划并校验视频约束。
pub fn parse_plan(content: &str) -> Result<VideoPlan> {
    let json = content
        .trim()
        .trim_start_matches("```json")
        .trim_start_matches("```")
        .trim_end_matches("```")
        .trim();
    let plan: VideoPlan = serde_json::from_str(json).context("模型返回的分镜 JSON 无法解析")?;
    if plan.shots.is_empty() {
        bail!("分镜计划中没有镜头");
    }
    for (index, shot) in plan.shots.iter().enumerate() {
        if !(4..=12).contains(&shot.seconds) {
            bail!("第 {} 个镜头时长必须在 4 到 12 秒之间", index + 1);
        }
    }
    Ok(plan)
}

/// 串行创建视频生成任务、低频查询任务状态并下载完成的视频。
pub async fn generate_shot(
    settings: &Settings,
    shot: &Shot,
    reference_images: &[String],
    destination: &Path,
) -> Result<()> {
    if reference_images.is_empty() {
        bail!("reference 模式至少需要一张图片参考");
    }
    if reference_images.len() > 5 {
        bail!("视频参考图片不能超过 5 张");
    }
    let client = Client::new();
    let create_url = format!("{}/videos", settings.api_base.trim_end_matches('/'));
    let prompt = format!(
        "{}。氛围：{}。对白：{}。请生成中文字幕，画面比例 4:3，保持人物造型稳定。",
        shot.prompt, shot.scene, shot.dialogue
    );
    let response = client
        .post(create_url)
        .bearer_auth(&settings.api_key)
        .json(&serde_json::json!({
            "model": settings.video_model,
            "prompt": prompt,
            "seconds": shot.seconds.to_string(),
            "mode": "reference",
            "size": "720P",
            "aspect_ratio": "4:3",
            "images": reference_images,
        }))
        .send()
        .await?
        .error_for_status()
        .context("创建视频生成任务失败")?
        .json::<CreateTaskResponse>()
        .await?;
    let task_id = response
        .video_id
        .or(response.id)
        .or(response.task_id)
        .context("视频服务没有返回任务编号")?;
    let status_url = status_url(&settings.api_base, &task_id, &settings.video_model)?;

    // step.1 每隔 15 秒查询一次任务状态，避免频繁触发服务限流。
    let video_url = loop {
        tokio::time::sleep(Duration::from_secs(15)).await;
        let status = client
            .get(&status_url)
            .bearer_auth(&settings.api_key)
            .send()
            .await?
            .error_for_status()?
            .json::<TaskStatus>()
            .await?;
        match status.status.as_str() {
            "completed" => break status.url.context("视频任务完成但没有返回视频地址")?,
            "failed" => bail!("视频生成失败：{}", status.error.unwrap_or_default()),
            _ => eprintln!("视频任务 {task_id} 状态：{}", status.status),
        }
    };

    // step.2 下载已经完成的视频文件并保存到本次制作目录。
    let bytes = client.get(video_url).send().await?.error_for_status()?.bytes().await?;
    tokio::fs::write(destination, bytes)
        .await
        .with_context(|| format!("保存生成视频失败：{}", destination.display()))
}

/// 将本地参考图编码成视频服务识别的图片 Data URI。
pub fn image_data_uri(path: &Path) -> Result<String> {
    let bytes = std::fs::read(path).with_context(|| format!("读取图片失败：{}", path.display()))?;
    let encoded = base64::engine::general_purpose::STANDARD.encode(bytes);
    Ok(format!("data:image/png;base64,{encoded}"))
}

/// 根据任务编号构造 Agnes 视频任务状态查询地址。
fn status_url(api_base: &str, task_id: &str, model: &str) -> Result<String> {
    let mut url = url::Url::parse(api_base)?;
    url.set_path("/agnesapi");
    url.query_pairs_mut()
        .append_pair("video_id", task_id)
        .append_pair("model_name", model);
    Ok(url.to_string())
}
