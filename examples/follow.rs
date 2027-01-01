use village::*;
fn main() {
    for seed in [7, 44, 243, 637] {
        let mut w = World::archived_opening(seed, true);
        w.advance(0);
        let start = w.clock.now;
        assert!(w.damage(Some(0), 1, 100));
        let mut rows = vec![];
        while let Some(&(t, _, i)) = w.clock.entries.first().filter(|x| x.0 <= start + DAY) {
            let before = w.reports.len();
            w.step();
            if i == 2 {
                let p = &w.people[i];
                rows.push(serde_json::json!({"time":t-start,"task":p.activity,"job":JOBS[p.job],"place":w.places[p.site],"coins":p.coins,"bread":p.inventory[0],"hunger":p.hunger,"blocked":w.work_block(i),"plan":w.intents[&i].strategy,"reported":w.reports.len()>before}));
            }
        }
        println!("{}", serde_json::json!({"seed":seed,"turns":rows}));
    }
}
