// Change one input at the same pre-intervention state. Outcomes are William's reports.
use village::*;
fn main() {
    let mut counts = [[0usize; 4]; 3];
    for seed in 0..1000 {
        let mut w = World::new(seed, 50);
        w.advance(DAY * 180 + 600);
        for (k, hist) in counts.iter_mut().enumerate() {
            let mut pair = 0;
            for high in [false, true] {
                let mut b = w.clone();
                let x = if high { 100 } else { 0 };
                match k {
                    0 => b.people[2].traits[1] = x,
                    1 => {
                        let t = b.people[2].tie(1);
                        t.affection = x;
                        t.obligation = x;
                    }
                    _ => {}
                }
                b.scenario("witness");
                if k == 2 {
                    for m in &mut b.people[2].beliefs {
                        m.confidence = x.max(5);
                    }
                }
                b.advance(7 * DAY);
                b.check();
                pair = pair * 2 + usize::from(b.reports.iter().any(|r| r.0 == 2));
            }
            hist[pair] += 1;
        }
    }
    for (label, v) in ["courage", "affection_and_obligation", "initial_confidence"]
        .iter()
        .zip(counts)
    {
        println!(
            "{}",
            serde_json::json!({"input":label,"neither":v[0],"high_only":v[1],"low_only":v[2],"both":v[3]})
        )
    }
}
