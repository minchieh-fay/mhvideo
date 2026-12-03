use crate::{cli::Arguments, config::Settings, media, models, video};
use anyhow::{Context, Result, bail};
use std::{fs, path::PathBuf};

/// 编排剧本理解、素材准备、视频生成和最终交付。
pub async fn produce(args: &Arguments, settings: &Settings) -> Result<()> {
    // step.1 读取用户提供的剧本并通过对话模型整理分镜计划。
    let script = fs::read_to_string(&args.script)
        .with_context(|| format!("无法读取剧本文件 {}", args.script.display()))?;
    if script.trim().is_empty() {
        bail!("剧本内容不能为空");
    }
    let plan = models::create_plan(settings, &script).await?;
    let plan = video::parse_plan(&plan)?;
    let plan_json = serde_json::to_string_pretty(&plan)?;
    println!("分镜计划：\n{plan_json}");
    if args.plan_only {
        return Ok(());
    }

    // step.2 建立本次制作目录并确认所需的媒体处理能力可用。
    let work_dir = PathBuf::from("tmp").join("mhvideo");
    fs::create_dir_all(&work_dir)?;
    let character_images = find_character_images(PathBuf::from("img").as_path());
    if character_images.is_empty() {
        bail!("img 目录中没有可用的角色参考图片");
    }
    let prepared_images = character_images
        .iter()
        .take(5)
        .enumerate()
        .map(|(index, image)| {
            let destination = work_dir.join(format!("character-{index}.png"));
            media::prepare_reference(image, &destination)?;
            video::image_data_uri(&destination)
        })
        .collect::<Result<Vec<_>>>()?;

    // step.3 按剧本角色匹配参考图片，逐段生成视频并保存中间产物。
    let mut clips = Vec::with_capacity(plan.shots.len());
    for (index, shot) in plan.shots.iter().enumerate() {
        let refs = select_reference_images(shot, &character_images, &prepared_images);
        let clip = work_dir.join(format!("shot-{:03}.mp4", index + 1));
        video::generate_shot(settings, shot, &refs, &clip).await?;
        clips.push(clip);
    }

    // step.4 将所有镜头合并为最终视频文件。
    media::concatenate_videos(&clips, &args.output)?;
    Ok(())
}

/// 搜索素材目录中的常见角色图片文件。
fn find_character_images(directory: &std::path::Path) -> Vec<PathBuf> {
    fs::read_dir(directory)
        .ok()
        .into_iter()
        .flatten()
        .filter_map(Result::ok)
        .map(|entry| entry.path())
        .filter(|path| {
            path.extension()
                .and_then(|extension| extension.to_str())
                .is_some_and(|extension| matches!(extension.to_ascii_lowercase().as_str(), "png" | "jpg" | "jpeg"))
        })
        .collect()
}

/// 根据镜头文本挑选角色参考图片，未匹配时使用默认素材组。
fn select_reference_images(
    shot: &video::Shot,
    character_images: &[PathBuf],
    prepared_images: &[String],
) -> Vec<String> {
    let shot_text = format!("{} {}", shot.scene, shot.prompt);
    let selected = character_images
        .iter()
        .enumerate()
        .filter(|(_, path)| {
            path.file_stem()
                .and_then(|name| name.to_str())
                .and_then(|name| name.split('_').next())
                .is_some_and(|name| shot_text.contains(name))
        })
        .map(|(index, _)| index)
        .take(5)
        .collect::<Vec<_>>();
    let indexes = if selected.is_empty() {
        (0..prepared_images.len().min(5)).collect()
    } else {
        selected
    };
    indexes
        .into_iter()
        .filter_map(|index| prepared_images.get(index).cloned())
        .collect()
}
