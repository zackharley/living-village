use super::*;
fn village() -> World {
    let mut w = World::archived_opening(7, true);
    w.advance(0);
    w.begin_survival("ordinary");
    w.enable_justice();
    w
}
fn town() -> World {
    let mut w = village();
    w.start_archived_town(6);
    w
}
#[test]
fn hidden_closure_cannot_cancel_the_trip() {
    let mut a = town();
    let i = a.town.as_ref().unwrap().properties[1]
        .company
        .as_ref()
        .unwrap()
        .staff[0];
    a.place(i, 3);
    a.people[i].hunger = 0;
    a.people[i].fatigue = 0;
    let mut b = a.clone();
    b.stock[0] = 0;
    let t = b.town.as_mut().unwrap();
    assert!(t.transfer(1, Owner::Village, Owner::Individual(3)));
    t.properties[1].company = None;
    let plan = |w: &World| w.town.as_ref().unwrap().intention(w, i);
    let Plan::Attend(e) = plan(&a) else {
        panic!("expected work")
    };
    assert_eq!(plan(&a), plan(&b));
    b.place(i, 1);
    let mut t = b.town.take().unwrap();
    assert!(!t.attend(&mut b, i, e));
    assert_eq!(t.minds[i].notice.unwrap().source, Source::Visit);
    assert_ne!(t.intention(&b, i), plan(&a));
}
#[test]
fn hidden_stock_and_price_do_not_change_a_shopping_plan() {
    let mut w = town();
    w.people[3].coins = 3;
    w.people[3].inventory[0] = 0;
    w.people[3].hunger = 110;
    w.place(3, 3);
    let a = w.town.as_ref().unwrap().intention(&w, 3);
    w.stock[0] = 0;
    assert_eq!(a, Plan::Shop);
    assert_eq!(w.town.as_ref().unwrap().intention(&w, 3), a);
    w.place(3, 0);
    assert!(!w.buy(3, 0));
    assert_eq!(w.people[3].coins, 3);
}
#[test]
fn payroll_does_not_update_an_old_register() {
    let mut w = town();
    let f = w.town.as_mut().unwrap().properties[1]
        .company
        .as_mut()
        .unwrap();
    let i = f.manager;
    assert!(f.records(i + 1).is_none());
    let copy = f.records(i).unwrap();
    f.cash -= 17;
    assert_eq!(f.records(i).unwrap(), copy);
    assert!(!f.destroy_records(i + 1));
    assert!(f.destroy_records(i));
    assert!(f.records(i).is_none());
    assert_eq!(copy.cash, f.opening);
}
#[test]
fn dated_reports_lose_detail_and_bids_expire() {
    let w = town();
    let t = w.clock.now;
    let mut e = w
        .town
        .as_ref()
        .unwrap()
        .minds
        .iter()
        .find_map(|x| x.contract)
        .unwrap();
    e.source = Source::Report(1);
    assert_eq!(
        [t, t + 2 * DAY, t + 6 * DAY].map(|now| e.confidence(now)),
        [60, 30, 0]
    );
    let q = Quote {
        at: t,
        price: 3,
        input: 1,
        demand: 20,
        on_sale: 0,
    };
    let book = Records {
        cash: 200,
        ..Default::default()
    };
    let terms = Terms {
        capacity: 4,
        wage: 1,
        units: 2,
        runs: 5,
        overhead: 2,
    };
    assert_eq!(
        [t, t + 2 * DAY, t + 6 * DAY].map(|now| budget(now, book, q, terms).batches),
        [10, 5, 0]
    );
}
#[test]
fn conversion_checks_location_funds_and_generation() {
    let mut w = town();
    let mut a = w.town.take().unwrap();
    let p = &mut a.properties[1];
    p.company = None;
    let prop = Proposal {
        site: 1,
        kind: 0,
        generation: p.generation,
        at: w.clock.now,
        cost: 12,
        rent: 1,
        capital: 15,
        daily: 10,
    };
    a.listings.push(prop);
    w.people[3].coins = 40;
    w.place(3, 3);
    assert!(!a.sign(&mut w, 3, prop));
    w.place(3, 0);
    w.people[3].coins = 26;
    assert!(!a.sign(&mut w, 3, prop));
    w.people[3].coins = 40;
    assert!(a.sign(&mut w, 3, prop));
    assert_eq!(w.people[3].coins, 13);
    assert_eq!(a.visual(w.clock.now + 2 * DAY - 1, 1), "converting");
    assert_eq!(a.visual(w.clock.now + 2 * DAY, 1), "bakery");
    a.properties[1].company = None;
    w.people[3].coins = 40;
    assert!(!a.sign(&mut w, 3, prop));
}
#[test]
fn candle_definition_uses_normal_production_and_closes_when_buyer_leaves() {
    let mut w = village();
    w.inhabit("village");
    w.productive();
    w.boundary = Some(Box::default());
    let catalog = Catalog::parse_research(include_str!("../../data/test-chandler.json")).unwrap();
    w.stock[10] = 100;
    w.boundary.as_mut().unwrap().buyers[8] = Some(Offer::new(None, 5, DAY, 0, None));
    w.people[1].job = 8;
    w.install_town(catalog);
    let before = w.output[8];
    w.advance(2 * DAY);
    let f = w.town.as_ref().unwrap().properties[0]
        .company
        .as_ref()
        .unwrap();
    assert!(
        w.output[8] > before && f.total.wages > 0 && f.total.sales > 0 && f.total.materials > 0
    );
    assert!(f.max_attendance <= 2);
    w.boundary.as_mut().unwrap().buyers[8] = Some(Offer::new(Some(0), 0, DAY, 0, None));
    w.advance(4 * DAY);
    assert!(w.town.as_ref().unwrap().properties[0].company.is_none());
}
#[test]
fn one_payment_per_ticket_and_interruption_cancels() {
    let mut w = town();
    let mut a = w.town.take().unwrap();
    let i = a.properties[1].company.as_ref().unwrap().staff[0];
    let e = a.minds[i].contract.unwrap();
    w.place(i, 1);
    assert!(a.attend(&mut w, i, e));
    assert!(!a.attend(&mut w, i, e));
    w.clock.now += e.duration;
    w.people[i].activity = "sleep".into();
    a.finish(&mut w, i);
    assert_eq!(a.minds[i].wages, 0);
    assert!(a.attend(&mut w, i, e));
    w.clock.now += e.duration;
    a.finish(&mut w, i);
    a.finish(&mut w, i);
    assert_eq!(a.minds[i].wages, e.wage);
}
#[test]
fn weighted_cost_leaves_rounding_in_remaining_stock() {
    let mut l = Lot { count: 3, value: 7 };
    assert_eq!(l.take(1), 2);
    assert_eq!(l.take(2), 5);
    let a = Account {
        sales: 12,
        purchases: 7,
        materials: 2,
        wages: 3,
        overhead: 1,
        rent: 1,
        ..Default::default()
    };
    assert_eq!((a.profit(), a.flow()), (5, 0));
}
#[test]
fn save_mid_conversion_and_replay_with_bounded_history() {
    let mut w = village();
    w.start_archived_town(1);
    w.advance(4 * DAY);
    assert_eq!(
        w.town.as_ref().unwrap().visual(w.clock.now, 1),
        "converting"
    );
    let mut copy: World = serde_json::from_slice(&serde_json::to_vec(&w).unwrap()).unwrap();
    for x in [&mut w, &mut copy] {
        x.advance(35 * DAY);
        x.check();
    }
    assert_eq!(w.accounts(), copy.accounts());
    assert_eq!(
        serde_json::to_vec(&w.town).unwrap(),
        serde_json::to_vec(&copy.town).unwrap()
    );
    let a = w.town.unwrap();
    let f = a.properties[0].company.as_ref().unwrap();
    assert_eq!(f.history.len(), 30);
    assert!(f.dropped > 0);
    assert!(a.max_staff <= 4);
}

#[test]
fn a_refusal_does_not_reserve_or_block_market_work() {
    let mut w = village();
    w.start_archived_integrated_town(6);
    let mut a = w.town.take().unwrap();
    let i = a.properties[1].company.as_ref().unwrap().staff[0];
    let e = a.minds[i].contract.unwrap();
    a.properties[1].company = None;
    w.place(i, 1);
    w.people[i].coins = 0;
    w.people[i].fatigue = 0;
    w.people[i].hunger = 95;
    w.people[i].inventory[0] = 0;
    assert!(!a.attend(&mut w, i, e));
    assert_eq!(a.intention(&w, i), Plan::Read);
    w.planning.market.last_job = Some((w.clock.now, 2));
    assert_eq!(a.intention(&w, i), Plan::Read);
    w.place(i, 0);
    a.turn(&mut w, i);
    assert_eq!(w.people[i].coins, 0);
    assert!(a.minds[i].retry >= w.clock.now + DAY);
    assert_ne!(a.intention(&w, i), Plan::Read);
}

#[test]
fn family_can_cover_a_local_quote_and_the_tenant_gets_paid_once() {
    let mut w = village();
    w.start_archived_integrated_town(1);
    let s = w.society.as_mut().unwrap();
    s.families[1] = House::Head;
    s.families[2] = House::Dependent(1);
    for i in [1, 2] {
        w.place(i, 3);
        w.people[i].activity = "visit".into();
    }
    w.people[1].coins = 100;
    w.people[2].coins = 0;
    w.people[2].inventory[0] = 0;
    w.people[2].hunger = 100;
    w.family_help(2);
    assert_eq!(w.people[2].coins, 0);
    w.place(1, 0);
    w.place(2, 0);
    let price = w.price(0);
    let f = w.town.as_mut().unwrap().properties[0]
        .company
        .as_mut()
        .unwrap();
    f.offered = 1;
    let cash = f.cash;
    let total = w.accounts().0;
    w.family_help(2);
    w.family_help(2);
    assert_eq!(w.people[2].coins, price);
    assert!(w.buy(2, 0));
    let f = w.town.as_ref().unwrap().properties[0]
        .company
        .as_ref()
        .unwrap();
    assert_eq!((f.cash, f.offered), (cash + price, 0));
    assert_eq!(w.accounts().0, total);
}
#[test]
fn integrated_replay_shares_food_without_legacy_hiring() {
    let mut w = village();
    w.start_archived_integrated_town(1);
    w.advance(3 * DAY);
    let mut copy: World = serde_json::from_slice(&serde_json::to_vec(&w).unwrap()).unwrap();
    for world in [&mut w, &mut copy] {
        world.advance(5 * DAY);
        world.check();
    }
    let s = w.society.as_ref().unwrap();
    assert!(s.shared > 0);
    assert_eq!((s.shipments, s.hired), (0, 0));
    assert_eq!(w.accounts(), copy.accounts());
    assert_eq!(
        serde_json::to_vec(&w.town).unwrap(),
        serde_json::to_vec(&copy.town).unwrap()
    );
}

#[test]
fn sales_take_turns_skip_empty_stalls_and_survive_reload() {
    let mut a = town().town.unwrap();
    a.policy.rotate_sales = true;
    for (j, n) in [50, 1].into_iter().enumerate() {
        let f = a.properties[j].company.as_mut().unwrap();
        f.kind = 0;
        f.offered = n;
    }
    assert!(a.sale(0, 1));
    let mut a: Town = serde_json::from_slice(&serde_json::to_vec(&a).unwrap()).unwrap();
    assert!(!a.sale(1, 3));
    assert!(a.sale(0, 1));
    assert!(a.sale(0, 1));
    assert!(a.sale(0, 1));
    let remaining: Vec<_> = a
        .properties
        .iter()
        .map(|p| p.company.as_ref().unwrap().offered)
        .collect();
    assert_eq!(remaining, [47, 0]);
}

#[test]
fn meal_requires_stock_and_does_not_erase_time_owed() {
    for stock in [0, 100] {
        let mut w = town();
        let mut a = w.town.take().unwrap();
        a.policy.meal_break = true;
        let i = 3;
        a.notices.clear();
        a.minds[i] = Mind::default();
        w.place(i, 0);
        w.people[i].hunger = 130;
        w.people[i].coins = 0;
        w.people[i].inventory[0] = 0;
        w.people[i].fatigue = 0;
        w.stock[0] = stock;
        w.planning.market.last_job = None;
        w.clock.cancel(i);
        a.turn(&mut w, i);
        assert_eq!(w.people[i].activity, "market labour");
        let ate = u64::from(stock > 0);
        assert_eq!(a.breaks, ate);
        assert_eq!(w.stock[0], stock - ate as i64);
        assert_eq!(w.people[i].coins, 1 - ate as i64);
        assert_eq!(w.people[i].hunger == 0, stock > 0);
        assert!(
            w.clock
                .entries
                .iter()
                .any(|&(at, _, j)| j == i && at == w.clock.now + 60 + 15 * ate)
        );
    }
}

#[test]
fn teaching_requires_two_paid_tickets_and_completion() {
    for interrupted in [false, true] {
        let mut w = town();
        let mut a = w.town.take().unwrap();
        a.policy.apprentices = true;
        let f = a.properties[1].company.as_mut().unwrap();
        let teacher = f.staff[0];
        let learner = 3;
        f.staff = vec![teacher];
        f.positions = 2;
        f.left = 2;
        let e = a.minds[teacher].contract.unwrap();
        for i in [teacher, learner] {
            w.place(i, 1);
        }
        w.production.as_mut().unwrap().workers[teacher].practice[1] = 30;
        assert!(a.attend(&mut w, teacher, e));
        w.clock.now += 10;
        assert!(a.attend(&mut w, learner, e));
        assert!(a.minds[learner].mentor.is_none());
        w.place(4, 1);
        assert!(!a.attend(&mut w, 4, e));
        if interrupted {
            w.people[teacher].activity = "sleep".into();
        }
        w.clock.now += e.duration - 10;
        a.finish(&mut w, teacher);
        w.clock.now += 10;
        a.finish(&mut w, learner);
        a.finish(&mut w, learner);
        assert_eq!(a.minds[learner].mentor, (!interrupted).then_some(teacher));
        assert_eq!(a.minds[learner].wages, e.wage);
        assert_eq!(a.minds[learner].lessons, u64::from(!interrupted));
        assert_eq!(
            w.production.as_ref().unwrap().workers[learner].practice[1],
            if interrupted { 1 } else { 3 }
        );
    }
}

#[test]
fn combined_save_replays_and_reserves_have_to_be_funded() {
    let mut w = village();
    w.start_archived_integrated_town(1);
    w.town.as_mut().unwrap().policy = Policy::combined();
    w.advance(DAY * 6 + 45);
    let mut copy: World = serde_json::from_slice(&serde_json::to_vec(&w).unwrap()).unwrap();
    for world in [&mut w, &mut copy] {
        world.advance(DAY * 5);
        world.check();
    }
    assert_eq!(w.accounts(), copy.accounts());
    assert_eq!(
        serde_json::to_vec(&w.town).unwrap(),
        serde_json::to_vec(&copy.town).unwrap()
    );
    let mut a = w.town.take().unwrap();
    a.policy.extra_reserve = true;
    a.properties[1].company = None;
    a.review(&mut w, false);
    let proposal = *a
        .listings
        .iter()
        .find(|p| p.site == 1 && p.kind == 0)
        .unwrap();
    assert!(proposal.capital >= 29);
    w.place(3, 0);
    w.people[3].coins = proposal.cost + proposal.capital - 1;
    assert!(!a.sign(&mut w, 3, proposal));
    w.people[3].coins += 1;
    assert!(a.sign(&mut w, 3, proposal));
    assert_eq!(w.people[3].coins, 0);
    assert_eq!(
        a.properties[1].company.as_ref().unwrap().cash,
        proposal.capital
    );
}

// Zach deliberately excluded shift scheduling. Work takes time, but an idle
// workstation is not a vacancy. Rotating staff by hour or weekday requires
// an explicit change to that decision and to this test.
#[test]
fn no_shift_scheduling_even_when_every_employee_is_absent() {
    let mut w = World::playable(53, 6);
    let mut a = w.town.take().unwrap();
    let p = &a.properties[1];
    let f = p.company.as_ref().unwrap();
    let staff = f.staff.clone();
    let capacity = a.catalog.sizes[p.size].positions;
    assert_eq!(staff.len(), capacity);
    assert!(f.jobs.is_empty());
    let b = &a.catalog.businesses[f.kind];
    let hours = (b.open * 60, b.close * 60, b.minutes);
    for &i in &staff {
        w.place(i, 0);
        let c = a.minds[i].contract.unwrap();
        assert_eq!((c.start, c.end, c.duration), hours);
    }
    let visitor = (1..w.people.len())
        .find(|&i| w.people[i].job == 1 && a.minds[i].contract.is_none())
        .unwrap();
    w.place(visitor, 1);
    let stale = Evidence {
        source: Source::Notice,
        ..a.minds[staff[0]].contract.unwrap()
    };
    for day in 0..7 {
        for minute in [hours.0, hours.1 - hours.2] {
            w.clock.now = day * DAY + minute;
            a.post(w.clock.now);
            assert!(!a.notices.iter().any(|n| n.site == 1));
            assert!(!a.attend(&mut w, visitor, stale));
            assert!(a.minds[visitor].contract.is_none());
            assert_eq!(a.properties[1].company.as_ref().unwrap().staff, staff);
        }
    }
    // A genuine departure frees one position, with the same hours as peers.
    a.properties[1].company.as_mut().unwrap().staff.pop();
    a.minds[*staff.last().unwrap()].contract = None;
    a.post(w.clock.now);
    let notice = *a.notices.iter().find(|n| n.site == 1).unwrap();
    w.clock.now += DAY;
    assert!(a.attend(&mut w, visitor, notice));
    let c = a.minds[visitor].contract.unwrap();
    assert_eq!((c.start, c.end, c.duration), hours);
    assert_eq!(
        a.properties[1].company.as_ref().unwrap().staff.len(),
        capacity
    );
}

// Zach wants a complete production chain or an explicit outside supplier.
// Inventory present on day zero must never disguise a missing industry.
#[test]
fn industry_sources_must_be_defined_before_opening() {
    let live = include_str!("../../data/town.json");
    assert!(Catalog::parse(live).is_some());
    let mut c: serde_json::Value = serde_json::from_str(live).unwrap();
    c["imports"].as_object_mut().unwrap().remove("flour");
    assert!(Catalog::parse(&c.to_string()).is_none());
    let mut mill = c["businesses"][0].clone();
    mill["name"] = "Mill".into();
    mill["product"] = "flour".into();
    mill["inputs"] = serde_json::json!({"bread":1});
    c["businesses"].as_array_mut().unwrap().push(mill);
    assert!(Catalog::parse(&c.to_string()).is_none());
    c["businesses"][2]["inputs"] = serde_json::json!({"wood":1});
    assert!(Catalog::parse(&c.to_string()).is_some());
}

// An assigned trade describes a person's experience. It cannot create
// goods or pay wages without a business. Imports must consume real money.
#[test]
fn no_unregistered_production_and_imports_are_paid() {
    let mut w = World::playable(48, 1);
    for job in 0..JOBS.len() {
        w.people[1].job = job;
        w.place(1, SITES[job]);
        assert!(!w.town.as_ref().unwrap().personal(&w, 1).public_job);
        assert!(!w.work(1));
    }
    let flour = good("flour");
    w.stock[flour] = 0;
    let cash = w.treasury;
    assert_eq!(w.restock(flour, 10), 10);
    assert_eq!(w.treasury, cash - 10);
    assert_eq!(w.boundary.as_ref().unwrap().imports[flour], 10);
    let mut live = World::playable(48, 1);
    live.advance(30 * DAY);
    let trade = live.boundary.as_ref().unwrap();
    assert!(trade.imports[flour] > 0 && trade.imports[good("wood")] > 0);
    assert!(live.output[2..].iter().all(|&n| n == 0));
    assert!(live.output[0] > 0);
}

// Finite demand must not strand unsold output forever. A new buying
// window can clear old lots once, without selling other people's stock.
#[test]
fn renewed_order_buys_carried_boards_before_authorizing_production() {
    let mut w = World::playable(53, 6);
    w.boundary.as_mut().unwrap().buyers[1] = Some(Offer::new(Some(10), 6, DAY, 0, None));
    w.advance(DAY - 1);
    let mut a = w.town.take().unwrap();
    let f = a.properties[1].company.as_ref().unwrap();
    assert!(f.offered > 10);
    let old = f.offered;
    let stock = w.stock[1];
    let cash = w.export_income;
    w.clock.now = DAY;
    a.review(&mut w, false);
    let f = a.properties[1].company.as_ref().unwrap();
    assert_eq!(
        (f.offered, f.today.sold, f.today.sales, f.target),
        (old - 10, 10, 60, 0)
    );
    assert_eq!((w.stock[1], w.export_income), (stock - 10, cash + 60));
    assert_eq!(w.boundary.as_mut().unwrap().sell(1, DAY, 1), (0, 0));
    w.clock.now = DAY * 2;
    a.review(&mut w, false);
    w.clock.now = DAY * 3;
    a.review(&mut w, false);
    let f = a.properties[1].company.as_ref().unwrap();
    assert_eq!(w.stock[1], stock - old);
    assert_eq!(f.offered, 0);
    assert_eq!(f.target, 4);
}

// Unpaid work remains owed by the original firm, never by its replacement.
#[test]
fn wages_survive_a_cash_shortfall_without_charging_the_next_tenant() {
    let mut w = World::playable(53, 6);
    let mut a = w.town.take().unwrap();
    let p = &mut a.properties[1];
    let f = p.company.as_mut().unwrap();
    let firm = Business {
        site: p.site,
        generation: p.generation,
    };
    let next = Business {
        site: p.site,
        generation: p.generation + 1,
    };
    let id = w.ledger.assess(
        Contract {
            debtor: firm,
            creditor: Resident(2),
            established: 0,
            terms: Agreement::Work { wage: 10 },
        },
        0,
    );
    f.cash = 6;
    assert_eq!(f.pay_wage(&mut w, firm, id, &mut a.minds), 6);
    f.cash = 10;
    assert_eq!(f.pay_wage(&mut w, next, id, &mut a.minds), 0);
    assert_eq!(w.ledger.claim(id).unwrap().remaining, 4);
    assert_eq!(f.pay_wage(&mut w, firm, id, &mut a.minds), 4);
    assert_eq!(f.pay_wage(&mut w, firm, id, &mut a.minds), 0);
    assert_eq!(a.minds[2].wages, 10);
}

// Zach wants payouts to follow actual sales. Capital must survive, and a
// repeated review or reload cannot distribute the same earnings again.
#[test]
fn weekly_draw_respects_both_profit_and_operating_cash() {
    let mut w = World::playable(53, 6);
    let mut t = w.town.take().unwrap();
    let p = &mut t.properties[1];
    let firm = Business {
        site: p.site,
        generation: p.generation,
    };
    let f = p.company.as_mut().unwrap();
    let b = &t.catalog.businesses[f.kind];
    let tr = b.terms(&t.catalog.sizes[p.size]);
    let q = quote(&w, b);
    let o = t.ownership.as_mut().unwrap();
    w.clock.now = 7 * DAY;
    f.cash = 1200;
    f.opening = 1200;
    f.distribute(&mut w, firm, o, tr, q);
    assert_eq!(o.distributions, 0);
    w.clock.now += 7 * DAY;
    f.total.sales = 40;
    f.cash += 40;
    f.distribute(&mut w, firm, o, tr, q);
    assert_eq!((o.distributions, f.cash), (40, 1200));
    f.total.sales += 50;
    f.cash += 50;
    f.distribute(&mut w, firm, o, tr, q);
    assert_eq!(o.distributions, 40);
    let mut f: Company = serde_json::from_slice(&serde_json::to_vec(&f).unwrap()).unwrap();
    f.distribute(&mut w, firm, o, tr, q);
    assert_eq!(o.distributions, 40);
    w.clock.now += 7 * DAY;
    let reserve = f.distributions.unwrap().reserve;
    f.cash = reserve + 8;
    let _claim = w.ledger.assess(
        Contract {
            debtor: firm,
            creditor: Resident(2),
            established: w.clock.now,
            terms: Agreement::Work { wage: 5 },
        },
        w.clock.now,
    );
    f.distribute(&mut w, firm, o, tr, q);
    assert_eq!(f.cash, reserve + 5);
    assert_eq!(o.distributions, 43);
}

// Wages earned before dissolution take priority over the owner. A loss
// belongs to the closing firm and cannot reappear on a new tenant's books.
#[test]
fn closure_pays_workers_before_owners_and_records_insolvency() {
    for cash in [6, 12] {
        let mut w = World::playable(53, 6);
        let mut t = w.town.take().unwrap();
        let p = &mut t.properties[1];
        let firm = Business {
            site: p.site,
            generation: p.generation,
        };
        p.company.as_mut().unwrap().cash = cash;
        let id = w.ledger.assess(
            Contract {
                debtor: firm,
                creditor: Resident(2),
                established: 0,
                terms: Agreement::Work { wage: 10 },
            },
            0,
        );
        w.clock.now = DAY;
        t.review(&mut w, false);
        assert!(t.properties[1].company.is_none());
        assert_eq!(t.minds[2].wages, cash.min(10));
        assert!(w.ledger.claim(id).is_none());
        assert_eq!(
            t.ownership.as_ref().unwrap().written_off,
            (10 - cash).max(0)
        );
        let residual: i64 = w
            .ledger
            .recent()
            .iter()
            .filter(|tx| {
                tx.first.from == firm && tx.reason == Reason::Closure && tx.first.asset == Coin
            })
            .map(|tx| tx.first.amount)
            .sum();
        assert_eq!(residual, (cash - 10).max(0));
    }
}

// A deed, a tenant and its manager are independent. A former representative
// cannot keep a family's receipts. Changing the tenant invalidates its old deed.
#[test]
fn separate_titles_and_successors_follow_live_members() {
    let mut w = World::playable(53, 6);
    let p = &w.town.as_ref().unwrap().properties[1];
    let g = p.generation;
    let manager = p.company.as_ref().unwrap().manager;
    assert!(!w.convey(1, Some(g + 1), Owner::Village, Owner::Individual(2)));
    assert!(w.convey(1, None, Owner::Village, Owner::Family(2)));
    assert!(w.convey(1, Some(g), Owner::Village, Owner::Individual(32)));
    assert!(w.leave_household(2));
    let p = &w.town.as_ref().unwrap().properties[1];
    assert!(matches!(p.owner,Owner::Family(j) if j!=2));
    assert_eq!(p.company.as_ref().unwrap().manager, manager);
    assert!(!w.convey(1, Some(g), Owner::Individual(32), Owner::Family(2)));
    assert!(w.damage(None, 32, 1000));
    let p = &w.town.as_ref().unwrap().properties[1];
    assert_ne!(p.company.as_ref().unwrap().owner, Owner::Individual(32));
    assert!(!w.convey(
        1,
        Some(g),
        p.company.as_ref().unwrap().owner,
        Owner::Individual(32)
    ));
}

// Family income crosses its own account. A member receives a share in
// personal cash and a lodger cannot draw it by merely living at the address.
#[test]
fn family_proceeds_split_once_without_lodgers() {
    let mut w = World::playable(53, 6);
    let h = w.member_home(2).unwrap();
    assert!(w.leave_household(2));
    let mut t = w.town.take().unwrap();
    let o = t.ownership.as_mut().unwrap();
    let before = w.people[2].coins;
    let amount = 17;
    w.ledger.cash(
        0,
        Reason::Rent,
        Village,
        Entity::FamilyCapital(h),
        amount,
        &mut w.treasury,
        o.account(h),
    );
    o.share(&mut w);
    o.share(&mut w);
    assert_eq!(w.people[2].coins, before);
    assert_eq!(o.funds()[h], 0);
    assert_eq!(
        w.ledger
            .recent()
            .iter()
            .filter(|tx| tx.reason == Reason::FamilyShare)
            .map(|tx| tx.first.amount)
            .sum::<i64>(),
        amount
    );
}

// The village may fund a missing industry, never an unposted request,
// an unlimited series of rescues or a private windfall for the applicant.
#[test]
fn local_applicant_needs_a_funded_vacancy() {
    let mut w = World::playable(53, 6);
    let mut t = w.town.take().unwrap();
    t.properties[1].company = None;
    let i = (1..50)
        .find(|&i| {
            t.minds[i].contract.is_none() && i != t.properties[0].company.as_ref().unwrap().manager
        })
        .unwrap();
    w.people[i].coins = 0;
    w.people[i].hunger = 0;
    w.people[i].fatigue = 0;
    w.clock.now = DAY;
    t.review(&mut w, false);
    w.place(i, 1);
    assert!(t.public_offer(&w, i).is_none());
    w.place(i, 0);
    let x = t.public_offer(&w, i).unwrap();
    assert!(!t.sign(&mut w, i, x));
    let cash = w.treasury;
    w.treasury = 0;
    assert!(!t.open_offer(&mut w, i, x, true));
    w.treasury = cash;
    assert!(t.open_offer(&mut w, i, x, true));
    assert!(!t.open_offer(&mut w, i, x, true));
    let f = t.properties[1].company.as_ref().unwrap();
    assert_eq!((f.owner, f.manager, f.cash), (Owner::Village, i, x.capital));
    assert_eq!(cash - w.treasury, x.capital + x.cost);
    assert_eq!(w.people[i].coins, 0);
    t.properties[1].company = None;
    w.clock.now += DAY;
    t.review(&mut w, false);
    assert!(t.public_offer(&w, i).is_none());
}

// Without living kin, an ownerless firm and its claims must still have a
// beneficiary. A lodger's departure alone must never seize their private title.
#[test]
fn solitary_owner_succeeds_to_village_and_never_receives_later_draws() {
    let mut w = World::playable(53, 6);
    let i = (1..w.people.len())
        .find(|&i| (1..w.people.len()).all(|j| i == j || w.people[j].home != w.people[i].home));
    let i = i.unwrap_or(2);
    let h = w.people[i].home;
    for j in 1..w.people.len() {
        if j != i && w.people[j].home == h {
            assert!(w.damage(None, j, 1000));
        }
    }
    let g = w.town.as_ref().unwrap().properties[1].generation;
    assert!(w.convey(1, Some(g), Owner::Village, Owner::Individual(i)));
    if w.member_home(i).is_some() {
        assert!(w.leave_household(i));
    }
    assert_eq!(
        w.town.as_ref().unwrap().properties[1]
            .company
            .as_ref()
            .unwrap()
            .owner,
        Owner::Individual(i)
    );
    let claim = w.ledger.assess(
        Contract {
            debtor: Business {
                site: 1,
                generation: g,
            },
            creditor: Resident(i),
            established: 0,
            terms: Agreement::Work { wage: 2 },
        },
        0,
    );
    w.people[i].coins = 17;
    let before = w.treasury;
    assert!(w.damage(None, i, 1000));
    assert_eq!((w.treasury, w.people[i].coins), (before + 17, 0));
    assert_eq!(
        w.town.as_ref().unwrap().properties[1]
            .company
            .as_ref()
            .unwrap()
            .owner,
        Owner::Village
    );
    assert_eq!(w.ledger.claim(claim).unwrap().source.creditor, Village);
}

// Vacancy alone must not liquidate a solvent firm on the first inspection.
// A surviving employee can take over. An unattended firm still closes.
#[test]
fn manager_loss_leaves_a_limited_window_for_staff_to_take_over() {
    let mut w = World::playable(53, 6);
    let mut t = w.town.take().unwrap();
    let f = t.properties[1].company.as_mut().unwrap();
    let manager = f.manager;
    let next = *f.staff.iter().find(|&&i| i != manager).unwrap();
    f.staff.clear();
    assert!(w.damage(None, manager, 1000));
    w.clock.now = DAY;
    t.review(&mut w, false);
    let mut unattended = t.clone();
    let mut other = w.clone();
    t.properties[1].company.as_mut().unwrap().staff.push(next);
    for day in [2, 3] {
        w.clock.now = day * DAY;
        t.review(&mut w, false);
        other.clock.now = day * DAY;
        unattended.review(&mut other, false);
    }
    assert_eq!(t.properties[1].company.as_ref().unwrap().manager, next);
    assert!(unattended.properties[1].company.is_none());
}
