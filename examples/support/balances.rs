use Entity::*;
use std::collections::HashMap;
use village::{economy::Entity, *};

pub fn balances(w: &World) -> HashMap<Entity, i64> {
    let mut result: HashMap<_, _> = w
        .people
        .iter()
        .enumerate()
        .map(|(i, p)| (Resident(i), p.coins))
        .collect();
    if let Some(f) = &w.finances {
        for (h, &n) in f.balances().iter().enumerate() {
            result.insert(Household(h), n);
        }
    }
    if let Some(o) = w.town.as_ref().and_then(|t| t.ownership.as_ref()) {
        for (h, &v) in o.funds().iter().enumerate() {
            result.insert(FamilyCapital(h), v);
        }
    }
    if let Some(s) = &w.services {
        result.insert(Services, s.balance());
    }
    result.insert(Village, w.treasury);
    result.insert(Relief, w.society.as_ref().unwrap().fund);
    for p in &w.town.as_ref().unwrap().properties {
        if let Some(f) = &p.company {
            result.insert(
                Business {
                    site: p.site,
                    generation: p.generation,
                },
                f.cash,
            );
        }
    }
    result
}
