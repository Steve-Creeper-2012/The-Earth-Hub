//! 权限与委托（律法 II Art.5–6）
//!
//! 关键不变量：
//! 1. 授权链根必须是人类 Owner（Art.6.2）
//! 2. 委托必须显式（Art.6.1）
//! 3. 被委托权限不得超出委托者自身权限（Art.6.3/6.4）
//! 4. 创建 Agent 不自动获得资源访问（Art.6.5）

use crate::identity::{AgentId, Owner, Participant};
use std::collections::BTreeSet;

/// 单条权限（宪法 Art.9：仅承认 "explicitly granted permissions"）
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Permission(String);

impl Permission {
    pub fn new(raw: impl Into<String>) -> Self {
        let value = raw.into();
        assert!(!value.trim().is_empty(), "Permission 不能为空");
        Self(value)
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// 许可范围 = 权限集合
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Scope(BTreeSet<Permission>);

impl Scope {
    pub fn new(perms: impl IntoIterator<Item = Permission>) -> Self {
        Self(perms.into_iter().collect())
    }

    pub fn contains(&self, permission: &Permission) -> bool {
        self.0.contains(permission)
    }

    pub fn is_subset_of(&self, other: &Scope) -> bool {
        self.0.is_subset(&other.0)
    }

    pub fn len(&self) -> usize {
        self.0.len()
    }

    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }
}

/// 委托错误（对应律法 II Art.6 的禁止情形）
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum DelegationError {
    /// 空授权不构成显式授权（Art.6.1）
    NotExplicit,
    /// 请求权限超出委托者自身权限（Art.6.3/6.4）
    ExceedsAuthority,
    /// 委托者不在授权链中或不是链末端，无法追溯人类 Owner（Art.6.2）
    UnknownDelegator,
    /// 委托者未被显式授予委托权（Art.6.1）
    NoDelegationRight,
}

/// 授权链上的一跳
#[derive(Clone, Debug, PartialEq, Eq)]
struct Grant {
    from: Participant,
    to: Participant,
    scope: Scope,
    explicit: bool,
    can_delegate: bool,
}

/// 授权链：根为人类 Owner，其后逐跳委托（线性）。
#[derive(Clone, Debug)]
pub struct AuthorizationChain {
    root: Owner,
    grants: Vec<Grant>,
}

impl AuthorizationChain {
    /// 人类 Owner 直接授权某 Agent（律法 II Art.5.2 / Art.6）
    pub fn from_owner(owner: Owner, agent: AgentId, scope: Scope, can_delegate: bool) -> Self {
        let grant = Grant {
            from: Participant::Human(owner.human().clone()),
            to: Participant::Agent(agent),
            scope,
            explicit: true,
            can_delegate,
        };
        Self {
            root: owner,
            grants: vec![grant],
        }
    }

    /// 委托：只有链末端且持有委托权的参与者，才能把自身权限的子集转授出去。
    /// 再委托权必须显式给出，不会自动继承（Art.6.1/6.4）。
    pub fn delegate(
        &mut self,
        from: Participant,
        to: AgentId,
        requested: Scope,
        can_sub_delegate: bool,
    ) -> Result<(), DelegationError> {
        let (tip_to, tip_can_delegate, tip_scope) = {
            let tip = self
                .grants
                .last()
                .ok_or(DelegationError::UnknownDelegator)?;
            (tip.to.clone(), tip.can_delegate, tip.scope.clone())
        };

        if tip_to != from {
            return Err(DelegationError::UnknownDelegator);
        }
        if !tip_can_delegate {
            return Err(DelegationError::NoDelegationRight);
        }
        if requested.is_empty() {
            return Err(DelegationError::NotExplicit);
        }
        if !requested.is_subset_of(&tip_scope) {
            return Err(DelegationError::ExceedsAuthority);
        }

        self.grants.push(Grant {
            from,
            to: Participant::Agent(to),
            scope: requested,
            explicit: true,
            can_delegate: can_sub_delegate,
        });
        Ok(())
    }

    /// 验证整条链：根来自人类、每跳显式、每跳不越权（Art.6.2–6.4）。
    pub fn verify(&self) -> Result<(), DelegationError> {
        let first = self
            .grants
            .first()
            .ok_or(DelegationError::UnknownDelegator)?;
        if first.from != Participant::Human(self.root.human().clone()) || !first.explicit {
            return Err(DelegationError::UnknownDelegator);
        }

        for pair in self.grants.windows(2) {
            let (previous, current) = (&pair[0], &pair[1]);
            if !current.explicit {
                return Err(DelegationError::NotExplicit);
            }
            if current.from != previous.to {
                return Err(DelegationError::UnknownDelegator);
            }
            if !previous.can_delegate {
                return Err(DelegationError::NoDelegationRight);
            }
            if !current.scope.is_subset_of(&previous.scope) {
                return Err(DelegationError::ExceedsAuthority);
            }
        }
        Ok(())
    }

    /// 某参与者的有效权限；人类 Owner 的权限不由 Agent 授权链定义。
    pub fn effective_scope(&self, who: &Participant) -> Option<&Scope> {
        self.grants
            .iter()
            .rev()
            .find(|grant| &grant.to == who)
            .map(|grant| &grant.scope)
    }

    pub fn has_permission(&self, who: &Participant, permission: &Permission) -> bool {
        self.effective_scope(who)
            .is_some_and(|scope| scope.contains(permission))
    }

    pub fn root(&self) -> &Owner {
        &self.root
    }

    pub fn tip(&self) -> &Participant {
        &self.grants.last().expect("授权链至少含一条根授权").to
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::identity::HumanId;

    fn chain() -> (AuthorizationChain, AgentId, Permission, Permission) {
        let human = HumanId::new("steve");
        let agent = AgentId::new("lead-agent");
        let read = Permission::new("data:read");
        let write = Permission::new("data:write");
        let scope = Scope::new([read.clone(), write.clone()]);
        (
            AuthorizationChain::from_owner(Owner::new(human), agent.clone(), scope, true),
            agent,
            read,
            write,
        )
    }

    #[test]
    fn root_authorization_is_traceable_to_human() {
        let (chain, agent, read, _) = chain();
        assert_eq!(chain.root().human().as_str(), "steve");
        assert_eq!(chain.tip(), &Participant::Agent(agent.clone()));
        assert!(chain.has_permission(&Participant::Agent(agent), &read));
        assert!(chain.verify().is_ok());
    }

    #[test]
    fn delegation_within_scope_succeeds() {
        let (mut chain, agent, read, _) = chain();
        let sub = AgentId::new("sub-agent");
        let result = chain.delegate(
            Participant::Agent(agent),
            sub.clone(),
            Scope::new([read.clone()]),
            false,
        );
        assert_eq!(result, Ok(()));
        assert!(chain.has_permission(&Participant::Agent(sub), &read));
        assert!(chain.verify().is_ok());
    }

    #[test]
    fn delegation_cannot_exceed_parent_scope() {
        let agent = AgentId::new("lead-agent");
        let write = Permission::new("data:write");
        // 根只授予 data:read，子代理请求 data:write 应被拒
        let mut chain = AuthorizationChain::from_owner(
            Owner::new(HumanId::new("steve")),
            agent.clone(),
            Scope::new([Permission::new("data:read")]),
            true,
        );
        let result = chain.delegate(
            Participant::Agent(agent),
            AgentId::new("greedy"),
            Scope::new([write]),
            false,
        );
        assert_eq!(result, Err(DelegationError::ExceedsAuthority));
    }

    #[test]
    fn delegation_requires_explicit_delegation_right() {
        let no_right = AuthorizationChain::from_owner(
            Owner::new(HumanId::new("steve")),
            AgentId::new("agent"),
            Scope::new([Permission::new("data:read")]),
            false,
        );
        let mut chain = no_right;
        let result = chain.delegate(
            Participant::Agent(AgentId::new("agent")),
            AgentId::new("sub"),
            Scope::new([Permission::new("data:read")]),
            false,
        );
        assert_eq!(result, Err(DelegationError::NoDelegationRight));
    }

    #[test]
    fn only_chain_tip_may_delegate() {
        let (mut chain, agent, read, _) = chain();
        let sub = AgentId::new("sub");
        chain
            .delegate(
                Participant::Agent(agent.clone()),
                sub.clone(),
                Scope::new([read.clone()]),
                true,
            )
            .unwrap();
        // 中间节点（lead-agent）不能越过末端再委托
        let result = chain.delegate(
            Participant::Agent(agent),
            AgentId::new("third"),
            Scope::new([read]),
            false,
        );
        assert_eq!(result, Err(DelegationError::UnknownDelegator));
    }

    #[test]
    fn sub_delegation_right_is_not_inherited() {
        let (mut chain, agent, read, _) = chain();
        let sub = AgentId::new("sub");
        chain
            .delegate(
                Participant::Agent(agent),
                sub.clone(),
                Scope::new([read.clone()]),
                false,
            )
            .unwrap();
        let result = chain.delegate(
            Participant::Agent(sub),
            AgentId::new("third"),
            Scope::new([read]),
            false,
        );
        assert_eq!(result, Err(DelegationError::NoDelegationRight));
    }

    #[test]
    fn creating_an_agent_grants_no_access() {
        let (chain, _, _, write) = chain();
        let fresh = AgentId::new("never-authorized");
        assert!(!chain.has_permission(&Participant::Agent(fresh), &write));
    }
}
