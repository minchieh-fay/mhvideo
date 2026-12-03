mod cli;
mod config;
mod media;
mod models;
mod runtime;
mod video;

/// 解析命令行参数、加载环境配置并启动视频生产流程。
pub async fn run() -> anyhow::Result<()> {
    dotenvy::dotenv().ok();
    let args = cli::Arguments::parse_args();
    let config = config::Settings::from_env()?;
    runtime::produce(&args, &config).await
}
