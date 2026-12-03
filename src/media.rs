use anyhow::{Context, Result};
use std::path::Path;

/// 将角色参考图缩放到不超过 1280x720 并保存到制作目录。
pub fn prepare_reference(source: &Path, destination: &Path) -> Result<()> {
    let image = image::open(source)
        .with_context(|| format!("无法读取角色图片 {}", source.display()))?;
    let resized = image.thumbnail(1280, 720);
    resized
        .save(destination)
        .with_context(|| format!("无法保存角色图片 {}", destination.display()))
}

/// 从视频提取最后一帧，供连续镜头作为下一段的画面参考。
pub fn extract_last_frame(_video: &Path, _destination: &Path) -> Result<()> {
    anyhow::bail!("纯 Rust MP4 解码和末帧提取尚未接入")
}

/// 按生成顺序合并视频片段并写入最终交付文件。
pub fn concatenate_videos(_videos: &[std::path::PathBuf], _output: &Path) -> Result<()> {
    anyhow::bail!("纯 Rust MP4 解复用、合并和封装尚未接入")
}
