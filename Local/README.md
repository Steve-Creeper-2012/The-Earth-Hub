# Local

## 是什么

Earth Hub 的本地端。Cargo.toml 中版本标记为 `0.1.0-framework`，表示当前处于**框架搭建阶段**。

## 干什么

承载在本地设备上运行的 Earth Hub 核心框架。按纲领「Server Optional, P2P Preferred, Cloud Assisted」的暂定方向，本地端承担尽可能多的职责，不依赖每次交互都经过中心服务器。具体模块职责尚未定稿。

## 装什么

- `src/main.rs` — 启动入口
- `src/server/` — 服务端模块（占位，待实现）
- `src/service/` — 业务服务模块（占位，待实现）
- `src/frontend/` — 前端模块（占位，待实现）
- `resources/` — 非代码资源
- `test/` — 测试文件
- `Cargo.toml` / `Cargo.lock` — Rust 项目清单与依赖锁定

> 三个模块目录当前为空（以 `.gitkeep` 占位），等待框架阶段填充。
