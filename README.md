# snote

[![snote](https://img.shields.io/badge/snote-lightgray?style=for-the-badge&logo=rust&logoColor=white)](https://github.com/ingilying/snote)
[![Release](https://img.shields.io/github/v/release/ingilying/snote?style=for-the-badge&logo=github&logoColor=white)](https://github.com/ingilying/snote/releases)
[![License](https://img.shields.io/badge/License-GPLv3-276DC3?style=for-the-badge&logo=gnu&logoColor=white)](LICENSE)

[![Platform](https://img.shields.io/badge/platform-Linux%20•%20macOS%20•%20Windows-lightgrey?style=flat-square)](https://github.com/ingilying/snote)
[![Issues](https://img.shields.io/github/issues/ingilying/snote?style=flat-square&color=informational)](https://github.com/ingilying/snote/issues)
[![PRs](https://img.shields.io/github/issues-pr/ingilying/snote?style=flat-square&color=green)](https://github.com/ingilying/snote/pulls)
[![Stars](https://img.shields.io/github/stars/ingilying/snote?style=social)](https://github.com/ingilying/snote/stargazers)
[![Forks](https://img.shields.io/github/forks/ingilying/snote?style=social)](https://github.com/ingilying/snote/network)
[![Maintenance](https://img.shields.io/maintenance/yes/2025?style=flat-square)]()

轻量级开源笔记应用（使用 Rust 实现）。

## 项目简介
snote 是一个跨平台笔记软件 / 应用程序，侧重本地存储、标签管理和全文搜索，适合个人或嵌入到其他客户端中使用。可作为桌面、命令行工具或带可选网络同步功能的服务端组件使用。

## 特性
- 基本笔记管理：创建、读取、更新、删除
- 支持标签与全文搜索
- 本地优先存储，支持可选同步/导入导出
- 可作为 CLI、桌面或轻量级网络客户端运行
- 易于集成与二次开发

## 技术栈
- 后端：Rust（tokio / actix-web / axum 等可选）
- 存储：文件或嵌入式数据库（SQLite / sled 等，可配置）
- 可选：前端任意框架或本地客户端

## 先决条件
- Rust 工具链（rustc + cargo）
- 可选：SQLite（若使用 SQLite 存储）

## 快速开始（本地开发）
1. 克隆仓库
```
git clone https://github.com/ingilying/snote.git
cd snote
```
2. 运行（开发模式）
```
cargo run
```
3. 生产构建
```
cargo build --release
./target/release/snote
```

## 本地开发建议
- 使用 sqlite 或内存存储加速迭代
- 编写单元测试覆盖业务逻辑
- 使用 lint（clippy）与格式化工具（rustfmt）

## 参与贡献
欢迎提交 issue、PR 或讨论功能需求。贡献前请先阅读仓库的 CONTRIBUTING.md（如有）并遵守代码风格与测试要求。

## 许可证
GPL-3.0（如需选择 GPL-3.0-or-later 或其他许可证，请告知）