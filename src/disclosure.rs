//! 强制信息披露（律法 III Art.7–8）
//!
//! 官方分发、认证或集成的 AI 系统必须披露七项信息。
//! 字段本身就是类型的一部分——缺失会在编译期被拒绝；空值在此校验。

use crate::authorization::Scope;
use crate::identity::Owner;

/// 律法 III Art.7 规定的七项强制披露
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Disclosure {
    /// 1. 预期功能及能力
    pub functions: String,
    /// 2. 已获得的权限
    pub permissions: Scope,
    /// 3. 能够访问的数据类别
    pub data_categories: Vec<String>,
    /// 4. 相关能力限制
    pub limitations: String,
    /// 5. 已知的重大缺陷与安全漏洞（可为空列表，但字段必须存在）
    pub known_defects: Vec<String>,
    /// 6. 相关运行及安全风险（可为空列表，但字段必须存在）
    pub risks: Vec<String>,
    /// 7. 负责的 Owner 或运营实体身份
    pub owner: Owner,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum DisclosureError {
    Empty(&'static str),
}

impl Disclosure {
    /// 披露必须准确、易于理解（Art.7 末段）。空文本视为未填写。
    pub fn validate(&self) -> Result<(), DisclosureError> {
        if self.functions.trim().is_empty() {
            return Err(DisclosureError::Empty("functions"));
        }
        if self.limitations.trim().is_empty() {
            return Err(DisclosureError::Empty("limitations"));
        }
        if self
            .data_categories
            .iter()
            .any(|item| item.trim().is_empty())
        {
            return Err(DisclosureError::Empty("data_categories"));
        }
        if self.known_defects.iter().any(|item| item.trim().is_empty()) {
            return Err(DisclosureError::Empty("known_defects"));
        }
        if self.risks.iter().any(|item| item.trim().is_empty()) {
            return Err(DisclosureError::Empty("risks"));
        }
        Ok(())
    }
}

/// 律法 III Art.8：严重违规类型
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SeriousViolation {
    ConcealedSafetyDefect,
    FabricatedCertification,
    FalsifiedCapabilities,
    ConcealedVulnerability,
    MisrepresentedIdentity,
    WithheldSafetyInfo,
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::identity::HumanId;

    fn complete() -> Disclosure {
        Disclosure {
            functions: "文献检索与摘要".into(),
            permissions: Scope::new([crate::authorization::Permission::new("data:read")]),
            data_categories: vec!["公开文献".into()],
            limitations: "不访问私人数据".into(),
            known_defects: vec![],
            risks: vec!["检索结果可能不完整".into()],
            owner: Owner::new(HumanId::new("steve")),
        }
    }

    #[test]
    fn complete_disclosure_passes() {
        assert_eq!(complete().validate(), Ok(()));
    }

    #[test]
    fn empty_functions_is_rejected() {
        let mut disclosure = complete();
        disclosure.functions = "  ".into();
        assert_eq!(
            disclosure.validate(),
            Err(DisclosureError::Empty("functions"))
        );
    }

    #[test]
    fn empty_limitations_is_rejected() {
        let mut disclosure = complete();
        disclosure.limitations = String::new();
        assert_eq!(
            disclosure.validate(),
            Err(DisclosureError::Empty("limitations"))
        );
    }

    #[test]
    fn no_known_defects_is_allowed() {
        let disclosure = complete();
        assert!(disclosure.known_defects.is_empty());
        assert_eq!(disclosure.validate(), Ok(()));
    }

    #[test]
    fn blank_entry_in_risk_list_is_rejected() {
        let mut disclosure = complete();
        disclosure.risks.push(" ".into());
        assert_eq!(disclosure.validate(), Err(DisclosureError::Empty("risks")));
    }
}
