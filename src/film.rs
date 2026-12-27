//! Read-only presentation adapter. Locations stay abstract in the simulation.
use serde_json::json;
use village::{DAY, World};

pub fn render(seed: u64) {
    let mut w = World::new(seed, 50);
    w.advance(180 * DAY + 600);
    w.scenario("witness");
    let start = w.clock.now;
    let mut frames = Vec::new();
    for minute in 0..=75 {
        w.advance(start + minute - w.clock.now);
        let cast = w
            .people
            .iter()
            .map(|p| json!([p.site, p.destination, p.health, p.job]))
            .collect::<Vec<_>>();
        frames.push(cast);
    }
    w.check();
    let events = w
        .events
        .iter()
        .filter(|e| e.actor == 2 || e.target == Some(1))
        .collect::<Vec<_>>();
    println!(
        "{}",
        json!({"seed":seed,"start":start,"roads":w.roads,"places":w.places,"frames":frames,"events":events})
    );
}
