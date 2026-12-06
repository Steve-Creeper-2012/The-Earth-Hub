//! Earth Hub 可执行入口：演示宪法约束在代码层的落地。

use the_earth_hub::authorization::{AuthorizationChain, Permission, Scope};
use the_earth_hub::disclosure::Disclosure;
use the_earth_hub::governance::{Authority, AuthorityKind, ExternalStopControl, Sponsorship};
use the_earth_hub::identity::{AgentId, HumanId, Owner, Participant};

fn main() {
    println!("EARTH HUB");
    println!("Constitution & Laws — Version 0.2 (December 2026)");
    println!("Progress, with Purpose and Propriety.\n");

    // 律法 II Art.5–6：人类 Owner 授权 Agent，授权链可追溯至人类。
    let human = HumanId::new("steve");
    let agent = AgentId::new("lead-agent");
    let read = Permission::new("data:read");
    let write = Permission::new("data:write");
    let mut chain = AuthorizationChain::from_owner(
        Owner::new(human.clone()),
        agent.clone(),
        Scope::new([read.clone(), write.clone()]),
        true,
    );
    println!("[授权] 根追溯人类: {}", chain.root().human().as_str());

    // 律法 II Art.6.3：委托不得越权，范围只能收敛。
    let sub = AgentId::new("sub-agent");
    match chain.delegate(
        Participant::Agent(agent.clone()),
        sub.clone(),
        Scope::new([read.clone()]),
        false,
    ) {
        Ok(()) => println!("[委托] 成功，范围收敛为 data:read"),
        Err(error) => println!("[委托] 被拒: {error:?}"),
    }
    println!("[校验] 授权链: {:?}", chain.verify());

    // 律法 III Art.7：七项强制披露。
    let disclosure = Disclosure {
        functions: "文献检索与摘要".into(),
        permissions: Scope::new([read.clone()]),
        data_categories: vec!["公开文献".into()],
        limitations: "不访问私人数据".into(),
        known_defects: vec![],
        risks: vec!["检索结果可能不完整".into()],
        owner: Owner::new(human.clone()),
    };
    println!("[披露] 校验: {:?}", disclosure.validate());

    // 律法 III Art.10：外部独立停止机制。
    let stop = ExternalStopControl::new(human.clone());
    let receipt = stop.stop(&agent);
    println!(
        "[停止] {} 由 {} 独立执行",
        receipt.agent.as_str(),
        receipt.stopped_by.as_str()
    );

    // 宪法 Art.5 / 律法 VII Art.21.4：有限权威，出资不转权威。
    let authority = Authority::new(
        AuthorityKind::Technical,
        Scope::new([Permission::new("infra:maintain")]),
    );
    let sponsorship = Sponsorship {
        sponsor: human,
        amount_minor_units: 50_000,
        purpose: "服务器电费".into(),
    };
    println!(
        "[权威] {:?}，范围 {} 项；赞助 {} 分，不产生权威",
        authority.kind,
        authority.scope.len(),
        sponsorship.amount_minor_units
    );
}
