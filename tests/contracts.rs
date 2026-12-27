use proptest::prelude::*;
use village::*;
proptest! {
 #[test] fn trace(ops in prop::collection::vec((0u64..10,0usize..8,0..5),1..150)){
 let mut q=Calendar::default();let mut reference=vec![];let mut t=0;
 for (n,(delay,i,op)) in ops.into_iter().enumerate(){
 match op{
 0=>{q.cancel(i);reference.retain(|&(_,_,j)|j!=i)},
 1=>{reference.sort();let next=if reference.is_empty(){None}else{let(a,_,b)=reference.remove(0);t=a;Some(b)}; prop_assert_eq!(q.pop(),next);prop_assert_eq!(q.now,t)},
 _=>{q.add(t+delay,i);reference.push((t+delay,n,i))}
 }
 }
 }
}
#[test]
fn initial() {
    let mut w = World::new(4, 50);
    w.check();
    assert_eq!(w.owners.len(), 15);
    assert_eq!(w.places.len(), 30);
    assert!(w.travel(1, 1) > 0);
    assert!(!w.local(1, 1));
    w.place(1, 1);
    w.check();
    assert_eq!(w.people[1].name, "Thomas");
}
#[test]
fn testimony() {
    let mut w = World::new(1, 50);
    w.place(2, 1);
    w.place(3, 1);
    w.people[3].tie(2).trust = 70;
    let e = w.record(2, None, "fixture", &[]);
    w.learn(2, 1, Some(0), "sight", 2, 90, e);
    assert!(!w.tell(2, 4, None));
    assert!(w.tell(2, 3, Some(5)));
    assert_eq!(w.people[3].beliefs[0].suspect, Some(5));
    assert!(w.people[4].beliefs.is_empty());
    w.check()
}
#[test]
fn routine() {
    let mut w = World::new(17, 50);
    w.advance(180 * DAY);
    w.check();
    assert!(w.people[1..].iter().all(|p| p.decisions > 1000));
    let mut b: World = serde_json::from_slice(&serde_json::to_vec(&w).unwrap()).unwrap();
    b.advance(DAY);
    w.advance(DAY);
    assert_eq!(
        serde_json::to_vec(&w).unwrap(),
        serde_json::to_vec(&b).unwrap()
    )
}
#[test]
fn trade() {
    let mut w = World::new(5, 50);
    w.place(1, 0);
    w.stock[0] = 0;
    let before = serde_json::to_vec(&w).unwrap();
    assert!(!w.buy(1, 0));
    assert_eq!(serde_json::to_vec(&w).unwrap(), before);
    w.stock[0] = 1;
    w.place(2, 0);
    assert!(w.buy(2, 0));
    assert!(!w.buy(1, 0));
    w.advance(4 * DAY);
    assert!(w.output[1] > 0)
}
#[test]
fn mortality() {
    let mut w = World::new(7, 50);
    w.scenario("witness");
    w.check();
    assert!(w.people[3].beliefs.is_empty());
    assert!(!w.people[2].beliefs.is_empty());
    assert!(!w.damage(Some(0), 1, 100));
    assert!(!w.work(1));
    w.advance(DAY * 3);
    w.check();
    assert_eq!(
        w.events
            .iter()
            .filter(|x| x.kind.starts_with("estate"))
            .count(),
        1
    );
}
#[test]
fn private() {
    let mut w = World::new(9, 50);
    w.stage(true);
    let out = w.player("kill 1");
    assert_eq!(out["ok"], true);
    for key in [
        "traits",
        "goals",
        "trust",
        "evidence",
        "confidence",
        "scores",
    ] {
        assert!(!out.to_string().contains(key))
    }
    w.check()
}
#[test]
fn solvent() {
    let mut w = World::new(7, 50);
    let total =
        |w: &World| w.treasury + w.people.iter().map(|p| p.coins).sum::<i64>() - w.export_income;
    let initial = total(&w);
    for _ in 0..10 {
        w.advance(365 * DAY);
        w.check();
        assert_eq!(initial, total(&w))
    }
}
#[test]
fn no_automatic_confession() {
    let mut w = World::new(5, 50);
    w.scenario("hide");
    w.place(0, 0);
    w.bodies.clear();
    w.advance(10 * DAY);
    assert!(w.people[2..].iter().all(|p| p.beliefs.is_empty()));
}
#[test]
fn hidden_inputs() {
    let mut a = World::new(1, 50);
    a.stage(false);
    let mut b = a.clone();
    b.damage(Some(0), 1, 100);
    assert_eq!(
        a.people[3].evaluate(8, false, 4),
        b.people[3].evaluate(8, false, 4)
    );
}
