//! 身份与责任主体（宪法 Art.8–9；律法 II Art.4–5）
//!
//! 硬约束：Owner 必须是可识别的人类；AI 账户与人类账户是不同类型；
//! Operator 与 Owner 分离，所有权不免除操作责任。

/// 可识别的人类账户持有人（律法 II Art.4.1）
#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct HumanId(String);

impl HumanId {
    pub fn new(raw: impl Into<String>) -> Self {
        let value = raw.into();
        assert!(!value.trim().is_empty(), "HumanId 不能为空");
        Self(value)
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// AI Agent 标识——类型上与人类账户区分（律法 II Art.4.2）
#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct AgentId(String);

impl AgentId {
    pub fn new(raw: impl Into<String>) -> Self {
        let value = raw.into();
        assert!(!value.trim().is_empty(), "AgentId 不能为空");
        Self(value)
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// 参与者：人类或 AI。类型系统保证二者不可混同（律法 II Art.4.2）。
#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Participant {
    Human(HumanId),
    Agent(AgentId),
}

impl From<HumanId> for Participant {
    fn from(id: HumanId) -> Self {
        Participant::Human(id)
    }
}

impl From<AgentId> for Participant {
    fn from(id: AgentId) -> Self {
        Participant::Agent(id)
    }
}

/// 人类 Owner：宪法 Art.9 要求责任链可追溯至人类，故 Owner 只能由 HumanId 构造。
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Owner {
    human: HumanId,
}

impl Owner {
    pub fn new(human: HumanId) -> Self {
        Self { human }
    }

    pub fn human(&self) -> &HumanId {
        &self.human
    }
}

/// Operator：发起、配置或控制操作者（律法 II Art.5.3）。
/// 可以是人类或 AI，但其责任独立于 Owner（Art.5.4）。
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Operator {
    participant: Participant,
}

impl Operator {
    pub fn new(participant: Participant) -> Self {
        Self { participant }
    }

    pub fn participant(&self) -> &Participant {
        &self.participant
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn human_and_agent_with_same_name_are_distinct() {
        assert_ne!(
            Participant::Human(HumanId::new("alpha")),
            Participant::Agent(AgentId::new("alpha"))
        );
    }

    #[test]
    fn owner_is_always_grounded_in_a_human() {
        let owner = Owner::new(HumanId::new("steve"));
        assert_eq!(owner.human().as_str(), "steve");
    }

    #[test]
    fn operator_may_be_an_agent_but_is_not_an_owner() {
        let operator = Operator::new(Participant::Agent(AgentId::new("runner")));
        assert_eq!(
            operator.participant(),
            &Participant::Agent(AgentId::new("runner"))
        );
    }

    #[test]
    #[should_panic(expected = "HumanId 不能为空")]
    fn empty_human_id_is_rejected() {
        HumanId::new("   ");
    }

    #[test]
    #[should_panic(expected = "AgentId 不能为空")]
    fn empty_agent_id_is_rejected() {
        AgentId::new("");
    }
}
