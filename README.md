# mhvideo

根据中文剧本生成梦幻西游手游主题短片。核心逻辑位于 `mhvideo` Rust 库中，命令行程序只负责调用核心库；后续可在库之上增加 HTTP 或 MCP 入口。

## 配置

```sh
export AGENT_API_KEY="你的 Agnes API Key"
# 以下配置均可省略
export AGENT_API_BASE="https://api.agnes-ai.cn/v1"
export AGENT_MODEL="agnes-3.0-flash"
export AGENT_IMAGE_MODEL="agnes-image-2.5-flash"
export AGENT_VIDEO_MODEL="agnes-video-2.5-flash"
```

## 使用

```sh
cargo run -- ./剧本.txt --plan-only
cargo run -- ./剧本.txt --output ./成片.mp4
```

本地角色图片放在 `./img`，中间产物放在 `./tmp/mhvideo`。视频生成使用 reference 模式，固定 `720P`、`4:3`，并按每段 15 秒间隔查询任务。

## 当前实现范围

- Rig Chat Completions 将剧本整理为带角色和分镜的 JSON 计划。
- 角色参考图会缩放到 1280x720 以内，并传给视频模型。
- 视频任务逐段串行生成，完成后下载到中间目录。
- 纯 Rust MP4 末帧解码与 MP4 多片段合并尚未实现，因此跨片段首帧延续和最终成片封装目前会明确报错。
- `AGENT_IMAGE_MODEL` 已保留配置，角色服装二次创作尚未接入。

