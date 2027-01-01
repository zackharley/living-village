//! Stream changed balances for a replay. No permanent journal in the world.
use serde_json::json;
use village::*;
fn balances(w: &World) -> Vec<i64> {
    let mut a = vec![w.treasury, w.export_income];
    a.extend(w.stock);
    for (i, p) in w.people.iter().enumerate() {
        a.extend([p.coins, p.debt]);
        a.extend(p.inventory.map(i64::from));
        a.push(w.planning.plans.get(&i).map_or(0, |p| i64::from(p.kits)));
    }
    if let Some(s) = &w.society {
        a.extend([
            s.fund,
            i64::from(s.reserve),
            s.imports,
            s.flour_waiting,
            s.wood_waiting,
        ]);
        a.extend(s.pantries.iter().map(|&n| i64::from(n)));
        a.extend(s.provisions.iter().map(|&n| i64::from(n)));
    }
    a
}
fn main() {
    let args: Vec<_> = std::env::args().collect();
    let seed = args.get(1).map_or(53, |s| s.parse().unwrap());
    let days = args.get(2).map_or(1, |s| s.parse::<u64>().unwrap());
    let mut w = World::archived_opening(seed, true);
    w.advance(0);
    w.begin_survival("ordinary");
    w.enable_justice();
    w.inhabit("village");
    let mut b = Boundary::default();
    match args.get(3).map(String::as_str).unwrap_or("control") {
        "control" => (),
        "no_boards" => b.buyers[1] = Some(Offer::new(Some(0), 1, 0, w.clock.now, None)),
        _ => panic!("expected control or no_boards"),
    }
    w.boundary = Some(Box::new(b));
    let mut keys = vec!["treasury".to_string(), "export_income".into()];
    keys.extend(GOODS.map(|g| format!("market/{g}")));
    for i in 0..w.people.len() {
        keys.extend(
            ["coins", "debt"]
                .into_iter()
                .chain(GOODS)
                .chain(["kits"])
                .map(|g| format!("{i}/{g}")),
        );
    }
    keys.extend(
        [
            "dues",
            "relief",
            "imported_loaves",
            "bakery/flour",
            "bakery/wood",
        ]
        .map(String::from),
    );
    keys.extend((0..w.places.len()).map(|i| format!("pantry/{i}")));
    keys.extend((0..w.people.len()).map(|i| format!("packed/{i}")));
    let mut old = balances(&w);
    assert_eq!(keys.len(), old.len());
    println!(
        "{}",
        json!({"opening":keys.iter().zip(&old).collect::<std::collections::BTreeMap<_,_>>(),"seed":seed,"plane":w.plane,"people":w.people.iter().map(|p|&p.name).collect::<Vec<_>>(),"places":w.places})
    );
    let end = w.clock.now + days * DAY;
    while let Some(&(t, _, i)) = w.clock.entries.first().filter(|x| x.0 <= end) {
        let serial = w.serial;
        let output = w.output;
        let before = w.boundary.as_ref().unwrap().clone();
        w.step();
        let now = balances(&w);
        let changes: Vec<_> = keys
            .iter()
            .zip(old.iter().zip(&now))
            .filter(|(_, (a, b))| a != b)
            .map(|(k, (a, b))| (k, a, b))
            .collect();
        let b = w.boundary.as_ref().unwrap();
        let production:Vec<_>=(0..12).filter(|&g|w.output[g]!=output[g]).map(|g|json!({"good":GOODS[g],"made":w.output[g]-output[g],"sold":b.exports[g]-before.exports[g],"refused":b.rejected[g]-before.rejected[g],"revenue":b.receipts[g]-before.receipts[g]})).collect();
        if !changes.is_empty() || !production.is_empty() || serial != w.serial {
            let events: Vec<_> = w.events.iter().filter(|e| e.id > serial).collect();
            println!(
                "{}",
                json!({"minute":t,"turn":w.steps,"actor":i,"site":w.people[i].site,"activity":w.people[i].activity,"events":events,"events_missing":w.serial-serial-events.len()as u64,"production":production,"changes":changes})
            );
        }
        old = now;
    }
}
