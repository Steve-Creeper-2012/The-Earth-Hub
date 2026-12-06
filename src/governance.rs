//! 有限权威、外部停止与赞助边界
//!
//! 宪法 Art.5：任何个人、机构或 AI 均不得拥有不受限制的权力。
//! 律法 III Art.10：云端 AI 必须可独立、及时停止，机制不得完全依赖 AI 自身。
//! 律法 VII Art.21.4：经济贡献不自动赋予额外基本权利或不受限制的权力。

use crate::authorization::{Permission, Scope};
use crate::identity::{AgentId, HumanId};

/// 宪法语境下的权威分类，彼此有别、不可混同（参考此前讨论的提案）。
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum AuthorityKind {
    Constitutional,
    Administrative,
    Community,
    Technical,
    ResourceManagement,
    PersonalAutonomy,
}

/// 有限权威：构造必须给出明确 scope，代码里不存在“无限权威”的构造器。
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Authority {
    pub kind: AuthorityKind,
    pub scope: Scope,
}

impl Authority {
    pub fn new(kind: AuthorityKind, scope: Scope) -> Self {
        Self { kind, scope }
    }

    pub fn permits(&self, permission: &Permission) -> bool {
        self.scope.contains(permission)
    }
}

/// 外部独立停止控制（律法 III Art.10.1–10.2）。
/// 持有者是人类，停止动作不经过 AI 自身。
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ExternalStopControl {
    held_by: HumanId,
}

impl ExternalStopControl {
    pub fn new(held_by: HumanId) -> Self {
        Self { held_by }
    }

    pub fn held_by(&self) -> &HumanId {
        &self.held_by
    }

    /// 由人类侧直接执行停止，返回可审计凭证。
    pub fn stop(&self, agent: &AgentId) -> StopReceipt {
        StopReceipt {
            agent: agent.clone(),
            stopped_by: self.held_by.clone(),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StopReceipt {
    pub agent: AgentId,
    pub stopped_by: HumanId,
}

/// 赞助记录（律法 VII Art.21）。
///
/// 刻意不提供 `From<Sponsorship> for Authority` 或任何转换方法：
/// 出资不自动赋予制度权威，这一约束由类型系统保证。
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Sponsorship {
    pub sponsor: HumanId,
    pub amount_minor_units: u64,
    pub purpose: String,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn authority_is_limited_to_its_scope() {
        let authority = Authority::new(
            AuthorityKind::Technical,
            Scope::new([Permission::new("infra:maintain")]),
        );
        assert!(authority.permits(&Permission::new("infra:maintain")));
        assert!(!authority.permits(&Permission::new("community:rule")));
    }

    #[test]
    fn stop_is_external_and_auditable() {
        let stop = ExternalStopControl::new(HumanId::new("steve"));
        let receipt = stop.stop(&AgentId::new("cloud-agent"));
        assert_eq!(receipt.agent.as_str(), "cloud-agent");
        assert_eq!(receipt.stopped_by.as_str(), "steve");
        assert_eq!(stop.held_by().as_str(), "steve");
    }

    #[test]
    fn sponsorship_carries_no_authority_field() {
        let sponsorship = Sponsorship {
            sponsor: HumanId::new("donor"),
            amount_minor_units: 50_000,
            purpose: "服务器电费".into(),
        };
        assert_eq!(sponsorship.sponsor.as_str(), "donor");
        assert!(!sponsorship.purpose.is_empty());
        // 该结构体没有 Authority 字段，也没有转换入口——编译期保证。
    }
}
