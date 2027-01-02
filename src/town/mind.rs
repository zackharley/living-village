//! Deliberation receives values, never a World, Town, or handle to a mutable record.
use super::{DAY, Deserialize, Id, Recall, Serialize, recall};
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub enum Source {
    Notice,
    Contract,
    Visit,
    Report(Id),
    Ledger,
}
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Evidence {
    pub at: u64,
    pub site: Id,
    pub generation: u64,
    pub source: Source,
    pub open: bool,
    pub wage: i64,
    pub start: u64,
    pub end: u64,
    pub duration: u64,
}
impl Evidence {
    pub fn confidence(self, now: u64) -> u8 {
        if matches!(self.source, Source::Contract) {
            return 100;
        }
        let base = match self.source {
            Source::Report(_) => 60,
            _ => 100,
        };
        match recall(now.saturating_sub(self.at), false) {
            Recall::Clear => base,
            Recall::Gist => base / 2,
            Recall::Missing => 0,
        }
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub enum Plan {
    Eat,
    Shop,
    Rest,
    Attend(Evidence),
    Read,
    Supply,
    Home,
}
#[derive(Clone, Copy, Serialize, Deserialize)]
pub struct Personal {
    pub now: u64,
    pub hungry: i32,
    pub fatigue: i32,
    pub food: u32,
    pub cash: i64,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub family: bool,
    pub duty: Option<Evidence>,
    pub notice: Option<Evidence>,
    pub public_job: bool,
    pub retry: u64,
    pub market_retry: u64,
    pub labour_retry: Option<u64>,
}
// Enumerate every applicable strategy in priority order. The first wins.
// Include the other candidates so the inspector can explain the trade-off.
pub fn options(p: Personal) -> impl Iterator<Item = (Plan, &'static str)> {
    let h = p.now % DAY;
    let job = p.duty.or(p.notice).filter(|e| {
        p.now >= p.retry
            && e.confidence(p.now) >= 50
            && e.open
            && e.wage > 0
            && h >= e.start
            && h + e.duration <= e.end
    });
    let seek =
        p.cash < 3 && p.now >= p.labour_retry.unwrap_or(p.market_retry.max(p.retry)) && h < 1020;
    [
        (p.hungry >= 69 && p.food > 0).then_some((Plan::Eat, "Hungry and carrying food")),
        (p.hungry >= 69 && p.food == 0 && (p.cash > 0 || p.family) && p.now >= p.market_retry)
            .then_some((Plan::Shop, "Hungry with money to try the market")),
        (p.fatigue >= 120).then_some((Plan::Rest, "Exhausted")),
        (!(300..1260).contains(&h) && p.fatigue < 120).then_some((Plan::Rest, "Night rest")),
        job.map(|e| {
            (
                Plan::Attend(e),
                if p.duty.is_some() {
                    "Signed shift fits before closing"
                } else {
                    "Remembered opening fits before closing"
                },
            )
        }),
        (seek && h >= 300).then_some((Plan::Read, "Fewer than three coins, try market work")),
        (p.duty.is_none() && p.public_job && (360..1020).contains(&h))
            .then_some((Plan::Supply, "Usual public occupation")),
        (!seek && p.duty.is_none() && p.now >= p.retry && (300..1020).contains(&h))
            .then_some((Plan::Read, "No contract, check notices")),
        Some((Plan::Home, "Return home")),
    ]
    .into_iter()
    .flatten()
}
pub fn decide(p: Personal) -> Plan {
    options(p).next().unwrap().0
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Records {
    pub at: u64,
    pub cash: i64,
    pub materials: [i64; 12],
    pub sold: i64,
    pub unsold: i64,
    pub profit: i64,
}
#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
pub struct Quote {
    pub at: u64,
    pub price: i64,
    pub input: i64,
    pub demand: i64,
    pub on_sale: i64,
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Budget {
    pub positions: usize,
    pub batches: i64,
    pub margin: i64,
}
#[derive(Clone, Copy, Debug)]
pub struct Terms {
    pub capacity: usize,
    pub wage: i64,
    pub units: i64,
    pub runs: i64,
    pub overhead: i64,
}
pub fn budget(now: u64, book: Records, q: Quote, t: Terms) -> Budget {
    let margin = t.units * q.price - q.input - t.wage;
    let wanted = match recall(now.saturating_sub(q.at), false) {
        Recall::Clear => q.demand.max(book.sold),
        Recall::Gist => q.demand / 2,
        Recall::Missing => 0,
    };
    let batches = ((wanted - book.unsold).max(0) + t.units - 1) / t.units;
    let funded = (book.cash - t.overhead).max(0) / (q.input + t.wage);
    let batches = if margin > 0 {
        batches.min(funded).min(t.capacity as i64 * t.runs)
    } else {
        0
    };
    Budget {
        positions: ((batches + t.runs - 1) / t.runs) as usize,
        batches,
        margin,
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Proposal {
    pub site: Id,
    pub generation: u64,
    pub kind: usize,
    pub at: u64,
    pub cost: i64,
    pub rent: i64,
    pub capital: i64,
    pub daily: i64,
}
pub fn invest(now: u64, coins: i64, prudence: i32, options: &[Proposal]) -> Option<Proposal> {
    options
        .iter()
        .filter(|p| {
            p.at <= now
                && now - p.at <= DAY
                && p.capital + p.cost + 3 <= coins
                && p.daily > 0
                && p.daily * (7 + i64::from(prudence) / 10) > p.cost
        })
        .max_by_key(|p| p.daily * 7 - p.cost)
        .copied()
}
