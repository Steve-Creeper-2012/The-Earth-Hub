//! Earth Hub 核心领域模型。
//!
//! 本库把《EARTH HUB CONSTITUTION & LAWS — Version 0.2》中可执行的制度约束
//! 编码为 Rust 类型，使宪法原则在代码层可被编译器与测试验证。
//!
//! # 宪法映射
//! - [`identity`]       — 人类 / AI 身份区分、Owner 必须为人类（宪法 Art.8–9；律法 II Art.4–5）
//! - [`authorization`]  — 权限委托不得越权、授权链必须追溯人类（律法 II Art.6）
//! - [`disclosure`]     — 官方 AI 强制披露七项（律法 III Art.7–8）
//! - [`governance`]     — 有限权威、外部独立停止、赞助不转权威（宪法 Art.5；律法 III Art.10；律法 VII Art.21）

pub mod authorization;
pub mod disclosure;
pub mod governance;
pub mod identity;
