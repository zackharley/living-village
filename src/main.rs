mod field;
mod film;
mod observer;
use serde_json::{Value, json};
use std::{
    io::{self, BufRead, Write},
    net::TcpListener,
    time::Instant,
};
use village::*;
fn main() {
    let a: Vec<_> = std::env::args().collect();
    let arg = |k, d| {
        a.get(k)
            .and_then(|s: &String| s.parse::<u64>().ok())
            .unwrap_or(d)
    };
    let seed = arg(2, 7);
    let cmd = a.get(1).map(String::as_str).unwrap_or("help");
    if cmd == "field" {
        field::run(
            seed,
            a.get(3).map(String::as_str).unwrap_or("village"),
            a.get(4).is_some_and(|s| s == "checkpoint"),
        );
        return;
    }
    if cmd == "archive-observer" {
        observer::run();
        return;
    }
    if cmd == "film" {
        film::render(seed);
        return;
    }
    if cmd == "study" {
        study(seed, arg(3, 1));
        return;
    }
    if cmd == "sweep" {
        sweep(seed, arg(3, 1000), arg(4, 7));
        return;
    }
    if cmd == "profile" {
        profile();
        return;
    }
    let mut w = World::new(seed, 50);
    w.advance(DAY * 180 + 600);
    match cmd {
        "archive-serve" => serve(w),
        "chronicle" => {
            let mut stories = vec![];
            for case in [
                "witness",
                "depart",
                "intimidate",
                "discover",
                "illness",
                "group",
                "rumour",
                "control",
                "alone",
                "hide",
                "natural",
                "alive",
            ] {
                let mut branch = w.clone();
                branch.scenario(case);
                branch.advance(arg(3, 7) * DAY);
                stories.push(story(&branch, case));
            }
            println!("{}", book(stories));
        }
        "archive-play" => {
            println!("{}", w.player("look"));
            for l in io::stdin().lock().lines().map_while(Result::ok) {
                println!("{}", w.player(&l))
            }
        }
        "replay" => {
            let mut b: World = serde_json::from_slice(&serde_json::to_vec(&w).unwrap()).unwrap();
            for x in [&mut b, &mut w] {
                x.scenario("witness");
                x.advance(7 * DAY);
                x.check()
            }
            assert_eq!(w.hash(), b.hash());
            println!("{}", json!([w.hash(), b.hash()]))
        }
        "compare" => {
            for case in CASES {
                let mut b = w.clone();
                b.scenario(case);
                b.advance(arg(3, 7) * DAY);
                b.check();
                println!("{}", summary(&b, case, true))
            }
        }
        "dump" => {
            w.scenario(a.get(3).map(String::as_str).unwrap_or("witness"));
            w.advance(arg(4, 7) * DAY);
            println!("{}", serde_json::to_string(&w).unwrap())
        }
        _ => println!(
            "village study [seed count] • chronicle [seed days] • field [seed opening] • replay [seed] • compare [seed days] • dump [seed case days] • sweep [first count days] • profile"
        ),
    }
}
fn serve(mut w: World) {
    let mut saves = std::collections::BTreeMap::from([(0, w.clone())]);
    let mut slot = 0;
    let server = TcpListener::bind("127.0.0.1:7878").unwrap();
    eprintln!("http://127.0.0.1:7878");
    for mut stream in server.incoming().flatten() {
        stream
            .set_read_timeout(Some(std::time::Duration::from_secs(2)))
            .unwrap();
        let mut lines = io::BufReader::new(&stream).lines().map_while(Result::ok);
        let Some(req) = lines.next() else { continue };
        let headers: Vec<_> = lines
            .take_while(|x| !x.is_empty())
            .map(|x| x.to_lowercase())
            .collect();
        if !headers
            .iter()
            .any(|x| x == "host: 127.0.0.1:7878" || x == "host: localhost:7878")
        {
            continue;
        }
        let (mime, data) = if req.starts_with("GET / ") {
            (
                "text/html; charset=utf-8",
                include_str!("index.html").to_owned(),
            )
        } else if req.starts_with("GET /chronicle ") {
            ("text/html; charset=utf-8", book(vec![story(&w, "current")]))
        } else if req.starts_with("POST /") && headers.iter().any(|x| x == "x-village: local") {
            let start = Instant::now();
            let path = req.split_whitespace().nth(1).unwrap_or("/");
            let mut parts = path[1..].split('/');
            let action = parts.next().unwrap_or("");
            let n = parts
                .next()
                .and_then(|x| x.parse::<usize>().ok())
                .unwrap_or(0);
            match action {
                "step" => {
                    w.step();
                }
                "run" => w.advance(n.min(43200) as u64),
                "save" if saves.len() < 32 => {
                    slot = saves.len();
                    saves.insert(slot, w.clone());
                }
                "load" if saves.contains_key(&n) => {
                    slot = n;
                    w = saves[&slot].clone()
                }
                "replay" => {
                    w = saves[&slot].clone();
                    w.advance(DAY)
                }
                "control" | "depart" | "intimidate" | "discover" | "illness" | "group"
                | "rumour" | "alive" | "witness" | "alone" | "natural" | "hide"
                    if w.people[1].health > 0 =>
                {
                    w.scenario(action)
                }
                _ => {}
            }
            let ms = start.elapsed().as_micros();
            ("application/json",json!({"w":w,"slot":slot,"slots":saves.len(),"us":ms,"hash":w.hash(),"jobs":JOBS,"goods":GOODS,"actions":ACTIONS,"responses":RESPONSES,"blocked":(0..w.people.len()).map(|i|w.work_block(i)).collect::<Vec<_>>()}).to_string())
        } else {
            continue;
        };
        let _ = write!(
            stream,
            "HTTP/1.1 200 OK\r\nContent-Type: {mime}\r\nContent-Length: {}\r\nCache-Control: no-store\r\nConnection: close\r\n\r\n{data}",
            data.len()
        );
    }
}
mod experiments;
use experiments::*;

fn story(w: &World, case: &str) -> Value {
    json!({
        "case":case,"seed":w.seed.to_string(),"now":w.clock.now,
        "names":w.people.iter().map(|p|&p.name).collect::<Vec<_>>(),
        "places":w.places,"events":w.events,
        "living":w.people.iter().filter(|p|p.health>0).count(),
        "boards":w.output[1],"reports":w.reports.len()
    })
}

fn book(stories: Vec<Value>) -> String {
    let data = serde_json::to_string(&stories)
        .unwrap()
        .replace('<', "\\u003c");
    include_str!("chronicle.html").replace("__STORIES__", &data)
}
