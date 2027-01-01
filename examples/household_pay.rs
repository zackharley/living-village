//! Report kin together for analysis. This does not grant access to their purses.
use village::*;
fn main() {
    println!(
        "seed,case,head,members,opening_cash,closing_cash,net_primary,tools,closing_loaves_equivalent,changes,clear,gist,missing,cued_back,evicted,diary_bytes"
    );
    for seed in [53, 9, 7, 44, 0, 1, 2, 3, 4, 5] {
        let mut base = World::archived_opening(seed, true);
        base.advance(0);
        base.begin_survival("ordinary");
        base.enable_justice();
        base.inhabit("village");
        base.boundary = Some(Box::default());
        base.productive();
        base.livelihoods();
        for case in ["original", "combined", "price"] {
            let mut w = base.clone();
            let b = w.book_mut().unwrap();
            b.careers = case != "original";
            b.bakery = b.careers;
            b.premium = i64::from(case == "price");
            let mut counts = [[0u64; 4]; 50];
            for _ in 0..30 {
                w.advance(DAY);
                for (d, c) in w.living_book().unwrap().diaries.iter().zip(&mut counts) {
                    for e in &d.days {
                        let age = w.clock.now - e.at;
                        match recall(age, false) {
                            Recall::Clear => c[0] += 1,
                            Recall::Gist => c[1] += 1,
                            Recall::Missing => {
                                c[2] += 1;
                                c[3] += u64::from(recall(age, true) != Recall::Missing);
                            }
                        }
                    }
                }
            }
            let b = w.living_book().unwrap();
            let c = w.production.as_ref().unwrap();
            let families = &base.society.as_ref().unwrap().families;
            for h in 1..50 {
                let members: Vec<_> = (1..50)
                    .filter(|&i| match families[i] {
                        House::Kin(j) | House::Dependent(j) => j == h,
                        _ => i == h,
                    })
                    .collect();
                if members.is_empty() {
                    continue;
                }
                let sum = |f: &dyn Fn(usize) -> i64| members.iter().map(|&i| f(i)).sum::<i64>();
                let row = [
                    members.len() as i64,
                    sum(&|i| base.people[i].coins),
                    sum(&|i| w.people[i].coins),
                    sum(&|i| b.diaries[i].paid),
                    sum(&|i| c.workers[i].invested),
                    sum(&|i| w.people[i].coins / w.price(0)),
                    sum(&|i| c.workers[i].retrained as i64),
                    sum(&|i| counts[i][0] as i64),
                    sum(&|i| counts[i][1] as i64),
                    sum(&|i| counts[i][2] as i64),
                    sum(&|i| counts[i][3] as i64),
                    sum(&|i| b.diaries[i].omitted as i64),
                    sum(&|i| serde_json::to_vec(&b.diaries[i]).unwrap().len() as i64),
                ];
                println!(
                    "{seed},{case},{h},{}",
                    row.iter().map(i64::to_string).collect::<Vec<_>>().join(",")
                );
            }
        }
    }
}
