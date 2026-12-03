use clap::Parser;
use std::path::PathBuf;

/// 定义首期视频生产命令行参数。
#[derive(Debug, Parser)]
#[command(name = "mhvideo", about = "根据剧本自动制作视频")]
pub struct Arguments {
    /// 剧本文本文件路径。
    pub script: PathBuf,
    /// 输出视频文件路径。
    #[arg(short, long, default_value = "output.mp4")]
    pub output: PathBuf,
    /// 仅输出模型整理后的分镜计划，不提交视频生成任务。
    #[arg(long)]
    pub plan_only: bool,
}

impl Arguments {
    /// 解析进程命令行参数。
    pub fn parse_args() -> Self {
        Self::parse()
    }
}
