/// 启动核心库提供的视频生产命令行程序。
#[tokio::main]
async fn main() -> anyhow::Result<()> {
    mhvideo::run().await
}
