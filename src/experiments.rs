use super::*;
pub(super) const CASES: [&str; 5] = ["alive", "alone", "witness", "natural", "hide"];
pub(super) fn summary(w: &World, case: &str, detail: bool) -> Value {
    let mut wealth = vec![0; w.owners.len()];
    for p in &w.people {
        wealth[p.home - 15] += p.coins
    }
    let mut v = json!({"seed":w.seed,"case":case,"alive":w.people.iter().filter(|x|x.health>0).count(),"informed":w.people[1..].iter().filter(|p|!p.beliefs.is_empty()).count(),"reports":w.reports.len(),"named_player":w.reports.iter().any(|r|r.2==Some(0)),"other_suspect":w.reports.iter().any(|r|r.2.is_some_and(|i|i!=0)),"household_coins":wealth,"boards":w.output[1],"longest_run":w.people.iter().map(|x|x.longest).max(),"apprentice_job":JOBS[w.people[2].job],"apprentice_courage":w.people[2].traits[1],"apprentice_trust":w.people[2].trust(0),"apprentice_report":w.reports.iter().any(|r|r.0==2),"settled":w.bodies.iter().any(|x|x.heir.is_some())});
    if detail {
        v["people"]=json!(w.people.iter().enumerate().map(|(i,p)|json!({"id":i,"site":p.site,"job":p.job,"employer":p.employer,"emotions":p.emotions,"ties":p.ties,"beliefs":p.beliefs,"coins":p.coins})).collect::<Vec<_>>());
        v["hash"] = json!(w.hash());
        v["output"] = json!(w.output);
    }
    v
}
pub(super) fn sweep(first: u64, count: u64, days: u64) {
    for seed in first..first + count {
        let mut w = World::new(seed, 50);
        w.advance(DAY * 180 + 600);
        w.check();
        for case in CASES {
            let mut b = w.clone();
            b.scenario(case);
            assert!(b.people[3..].iter().all(|p| p.beliefs.is_empty()));
            let before = b.people.iter().map(|p| p.decisions).collect::<Vec<_>>();
            b.advance(days * DAY);
            b.check();
            if days > 0 {
                assert!(
                    b.people
                        .iter()
                        .enumerate()
                        .skip(1)
                        .all(|(i, p)| p.health == 0 || p.decisions > before[i])
                )
            }
            println!("{}", summary(&b, case, false));
        }
    }
}
pub(super) fn profile() {
    for (n, days) in [(50, 3650), (100, 180), (1000, 30), (10000, 3)] {
        let mut w = World::new(7, n);
        let start = Instant::now();
        w.advance(days * DAY);
        let elapsed = start.elapsed().as_secs_f64();
        w.check();
        let t = Instant::now();
        let bytes = serde_json::to_vec(&w).unwrap().len();
        let ser = t.elapsed().as_secs_f64();
        let sz = |x: Value| x.to_string().len();
        println!(
            "{}",
            json!({"n":n,"days":days,"seconds":elapsed,"days_s":days as f64/elapsed,"steps_s":w.steps as f64/elapsed,"steps":w.steps,"person_inline":std::mem::size_of::<Person>(),"json_bytes":bytes,"ties_json":sz(json!(w.people.iter().map(|p|&p.ties).collect::<Vec<_>>())),"beliefs_json":sz(json!(w.people.iter().map(|p|&p.beliefs).collect::<Vec<_>>())),"events_json":sz(json!(w.events)),"index_json":sz(json!([w.clock,w.present])),"serialize_MB_s":bytes as f64/ser/1e6,"treasury":w.treasury})
        );
    }
}

pub(super) fn study(first: u64, count: u64) {
    for seed in first..first + count {
        let mut base = World::new(seed, 50);
        base.advance(180 * DAY + 600);
        let start = base.clock.now;
        for case in STUDY {
            let mut w = base.clone();
            w.scenario(case);
            let mut snapshots = vec![];
            let mut first_response = None;
            let mut filed = None;
            for elapsed in [1, 60, DAY, 7 * DAY, 30 * DAY] {
                w.advance(start + elapsed - w.clock.now);
                w.check();
                let p = &w.people[2];
                let state = w.situations.get(&2);
                if first_response.is_none() {
                    first_response = state.and_then(|s| s.response.clone())
                }
                if filed.is_none() {
                    filed = w
                        .events
                        .iter()
                        .find(|e| e.actor == 2 && e.kind == "report" && e.scores.is_none())
                        .map(|e| e.at - start)
                }
                snapshots.push(json!({
                    "minutes":elapsed,"activity":p.activity,"place":w.places[p.site],
                    "heading_to":p.destination.map(|s|&w.places[s]),"fear":p.emotions[0],
                    "work_block":w.work_block(2),"reports":w.reports.len(),
                    "informed":w.people[1..].iter().filter(|p|!p.beliefs.is_empty()).count(),
                    "boards":w.output[1]-base.output[1],"coins":p.coins,"job":JOBS[p.job],
                    "player_named":w.reports.iter().any(|r|r.2==Some(0)),
                    "first_source":p.beliefs.front().map(|m|&m.via)
                }));
            }
            println!(
                "{}",
                json!({"case":case,"seed":seed,"william":snapshots,"response":first_response,"report_minute":filed})
            );
        }
    }
}
