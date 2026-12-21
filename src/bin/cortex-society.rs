// Four counterfactual histories share one schedule and one draw per agent per round.
use clap::Parser;
use cortex::{Config, Error, Result, activation::propagate, http::Forum};
use serde::Serialize;
use serde_json::{Value, json};
use std::collections::BTreeMap;
use uuid::Uuid;

const N: usize = 12;
const MODES: [&str; 4] = ["None", "Individual", "Shared", "Cortex"];

#[derive(Parser)]
struct Args {
    #[arg(long, default_value_t = 42)]
    seed: u32,
    #[arg(long,default_value_t=24,value_parser=clap::value_parser!(u32).range(2..=40))]
    rounds: u32,
    #[arg(long,default_value_t=200,value_parser=clap::value_parser!(u32).range(2..=1000))]
    runs: u32,
    /// Persist the first seed only and read back every round before advancing.
    #[arg(long, conflicts_with = "verify")]
    publish: bool,
    /// Emit each first-seed round as a JSON line before the final report.
    #[arg(long)]
    stream: bool,
    /// Recheck a saved published run against the visible Discourse topics.
    #[arg(long)]
    verify: Option<std::path::PathBuf>,
}

// SplitMix64 for reproducible simulation draws. Never used for credentials.
struct Draws(u64);
impl Draws {
    fn uniform(&mut self) -> f64 {
        self.0 = self.0.wrapping_add(0x9e3779b97f4a7c15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58476d1ce4e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d049bb133111eb);
        ((z ^ (z >> 31)) >> 11) as f64 / (1u64 << 53) as f64
    }
    fn pairs(&mut self) -> [usize; N] {
        let mut ids: [usize; N] = std::array::from_fn(|i| i);
        for i in (1..N).rev() {
            ids.swap(i, (self.uniform() * (i + 1) as f64) as usize)
        }
        let mut partner = [0; N];
        for pair in ids.chunks_exact(2) {
            partner[pair[0]] = pair[1];
            partner[pair[1]] = pair[0]
        }
        partner
    }
}

#[derive(Default, Copy, Clone)]
struct Observation {
    cooperation: u32,
    meetings: u32,
}
#[derive(Default)]
struct World {
    seen: [[Observation; N]; N],
    points: [u32; N],
    history: Vec<f64>,
}
#[derive(Serialize)]
struct Frame {
    chance: [f64; N],
    actions: [bool; N],
    points: [u32; N],
    cooperation: f64,
}
#[derive(Serialize)]
struct Round {
    partner: [usize; N],
    draw: [f64; N],
    worlds: [Frame; 4],
    topic: Option<u64>,
}

fn payoff(own: bool, other: bool) -> u32 {
    match (own, other) {
        (true, true) => 3,
        (true, false) => 0,
        (false, true) => 5,
        (false, false) => 1,
    }
}

impl World {
    fn chances(&self, mode: usize, partner: &[usize; N]) -> [f64; N] {
        let mut edges = vec![];
        if mode == 3 {
            for (i, row) in self.seen.iter().enumerate() {
                for (j, obs) in row.iter().enumerate() {
                    if obs.cooperation > 0 {
                        edges.push((i as u64, j as u64, obs.cooperation as f64))
                    }
                }
            }
        }
        std::array::from_fn(|i| {
            if i < 2 {
                return 1.0;
            }
            if i < 4 {
                return 0.0;
            }
            let j = partner[i];
            let mut successes = 1.0;
            let mut trials = 2.0;
            let mut add = |observer: usize, weight: f64| {
                let o = self.seen[observer][j];
                successes += weight * o.cooperation as f64;
                trials += weight * o.meetings as f64;
            };
            match mode {
                0 => (),
                1 => add(i, 1.0),
                2 => {
                    for observer in 0..N {
                        add(observer, 1.0)
                    }
                }
                3 => {
                    let seeds: BTreeMap<_, _> =
                        (0..N).map(|id| (id as u64, usize::from(id == i))).collect();
                    for (id, a) in propagate(&seeds, &edges) {
                        add(id as usize, a.total())
                    }
                }
                _ => unreachable!(),
            }
            successes / trials
        })
    }
    fn apply(&mut self, partner: &[usize; N], actions: [bool; N], chance: [f64; N]) -> Frame {
        for i in 0..N {
            let j = partner[i];
            self.points[i] += payoff(actions[i], actions[j]);
            let obs = &mut self.seen[i][j];
            obs.meetings += 1;
            obs.cooperation += u32::from(actions[j]);
        }
        let cooperation = actions.iter().filter(|&&x| x).count() as f64 / N as f64;
        self.history.push(cooperation);
        Frame {
            chance,
            actions,
            points: self.points,
            cooperation,
        }
    }
    fn metrics(&self) -> [f64; 5] {
        let total = self.points.iter().sum::<u32>() as f64;
        let gaps: u32 = self
            .points
            .iter()
            .flat_map(|x| self.points.map(|y| x.abs_diff(y)))
            .sum();
        let pairs = (0..N)
            .map(|i| {
                ((i + 1)..N)
                    .filter(|&j| {
                        let a = self.seen[i][j];
                        let b = self.seen[j][i];
                        a.meetings >= 2
                            && a.cooperation == a.meetings
                            && b.cooperation == b.meetings
                    })
                    .count()
            })
            .sum::<usize>();
        let changes = self
            .history
            .windows(2)
            .map(|v| (v[1] - v[0]).abs())
            .sum::<f64>();
        let rounds = self.history.len() as f64;
        [
            self.history.iter().sum::<f64>() / rounds,
            total / (N as f64 * rounds),
            gaps as f64 / (2.0 * N as f64 * total),
            pairs as f64,
            changes / (rounds - 1.0),
        ]
    }
}

type Choices = [[bool; N]; 4];
fn ledger(seed: u32, round: u32, partner: &[usize; N], choices: &Choices) -> String {
    let pairs = (0..N)
        .filter(|&i| i < partner[i])
        .map(|i| format!("{}-{}", i + 1, partner[i] + 1))
        .collect::<Vec<_>>()
        .join(" ");
    let mut text = format!(
        "Seed {seed} round {round}. Pairs {pairs}. Moves in agent order (C cooperate, D defect)"
    );
    for (mode, row) in MODES.iter().zip(choices) {
        let moves: String = row.iter().map(|&c| if c { 'C' } else { 'D' }).collect();
        text.push_str(&format!(" | {mode} {moves}"));
    }
    text
}

fn read_round(topic: u64, expected: &str) -> Result<Choices> {
    let v = Forum::connect(Config::env()?)?.resolve(topic)?;
    let text = v["text"].as_str().ok_or(Error::Incomplete)?;
    if text != expected {
        return Err(Error::Conflict);
    }
    let mut choices = [[false; N]; 4];
    for (row, part) in choices.iter_mut().zip(text.split(" | ").skip(1)) {
        let moves = part.split_once(' ').ok_or(Error::Incomplete)?.1;
        for (choice, c) in row.iter_mut().zip(moves.bytes()) {
            *choice = c == b'C'
        }
    }
    Ok(choices)
}

fn execute(args: Args) -> Result<Value> {
    let saved: Option<Value> = args
        .verify
        .as_ref()
        .map(|path| {
            let bytes = std::fs::read(path).map_err(|_| Error::Invalid)?;
            serde_json::from_slice(&bytes).map_err(|_| Error::Invalid)
        })
        .transpose()?;
    if let Some(v) = &saved {
        if v["seed"] != args.seed
            || v["runs"] != args.runs
            || v["rounds"].as_array().map(Vec::len) != Some(args.rounds as usize)
        {
            return Err(Error::Invalid);
        }
    }
    let run_id = Uuid::new_v4().simple().to_string();
    let mut rounds = vec![];
    let mut samples = vec![];
    let mut curves = vec![[0.0; 4]; args.rounds as usize];
    for k in 0..args.runs {
        let seed = args.seed.wrapping_add(k);
        let mut rng = Draws(u64::from(seed));
        let mut worlds: [World; 4] = Default::default();
        for (r, curve) in curves.iter_mut().enumerate() {
            let partner = rng.pairs();
            let draw: [f64; N] = std::array::from_fn(|_| rng.uniform());
            let chances: [[f64; N]; 4] = std::array::from_fn(|m| worlds[m].chances(m, &partner));
            let mut choices: Choices =
                std::array::from_fn(|m| std::array::from_fn(|i| draw[i] < chances[m][i]));
            let mut topic = None;
            if k == 0 && (args.publish || saved.is_some()) {
                let line = ledger(seed, r as u32 + 1, &partner, &choices);
                let id = if let Some(v) = &saved {
                    v["rounds"][r]["topic"].as_u64().ok_or(Error::Invalid)?
                } else {
                    let title = format!("Society {} round {:02}", &run_id[..10], r + 1);
                    let receipt = Forum::connect(Config::env()?)?.remember(
                        &title,
                        &line,
                        "Synthetic prisoner dilemma experiment",
                        &Uuid::new_v4().to_string(),
                    )?;
                    receipt["topicId"].as_u64().ok_or(Error::Incomplete)?
                };
                choices = read_round(id, &line)?;
                topic = Some(id);
                eprintln!("Verified round {} in topic {id}", r + 1);
            }
            let frames = std::array::from_fn(|m| {
                let frame = worlds[m].apply(&partner, choices[m], chances[m]);
                curve[m] += frame.cooperation / args.runs as f64;
                frame
            });
            if k == 0 {
                rounds.push(Round {
                    partner,
                    draw,
                    worlds: frames,
                    topic,
                });
                if args.stream {
                    println!("{}", json!({"round":rounds[r]}));
                }
            }
        }
        samples.push(worlds.map(|w| w.metrics()));
    }
    let summary: Vec<_> = MODES
        .iter()
        .enumerate()
        .map(|(m, name)| {
            let n = args.runs as f64;
            let means: [f64; 5] =
                std::array::from_fn(|i| samples.iter().map(|s| s[m][i]).sum::<f64>() / n);
            let differences: Vec<_> = samples.iter().map(|s| s[m][0] - s[0][0]).collect();
            let delta = differences.iter().sum::<f64>() / n;
            let squares = differences.iter().map(|d| (d - delta).powi(2)).sum::<f64>();
            let se = (squares / (n * (n - 1.0))).sqrt();
            json!({
                "name":name, "cooperation":means[0], "payoff":means[1],
                "gini":means[2], "bonds":means[3], "swing":means[4],
                "delta":delta, "margin":1.96*se
            })
        })
        .collect();
    let result = json!({"seed":args.seed,"runs":args.runs,"rounds":rounds,"curves":curves,"summary":summary});
    if let Some(input) = saved {
        // Check discrete outcomes exactly, independent of float formatting in the export.
        for r in 0..rounds.len() {
            let (old, new) = (&input["rounds"][r], &result["rounds"][r]);
            if old["partner"] != new["partner"] {
                return Err(Error::Conflict);
            }
            for m in 0..MODES.len() {
                for field in ["actions", "points"] {
                    if old["worlds"][m][field] != new["worlds"][m][field] {
                        return Err(Error::Conflict);
                    }
                }
            }
        }
    }
    Ok(result)
}
fn main() -> Result<()> {
    println!("{}", execute(Args::parse())?);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn matched_rounds_are_reproducible() {
        let run = || {
            execute(Args {
                seed: 42,
                rounds: 24,
                runs: 3,
                publish: false,
                stream: false,
                verify: None,
            })
            .unwrap()
        };
        let data = run();
        assert_eq!(data, run());
        let first = &data["rounds"][0]["worlds"];
        for m in 1..4 {
            assert_eq!(first[0], first[m]);
        }
        for r in data["rounds"].as_array().unwrap() {
            for i in 0..N {
                let p = r["partner"][i].as_u64().unwrap() as usize;
                assert_ne!(p, i);
                assert_eq!(r["partner"][p], i);
                for m in 0..4 {
                    let w = &r["worlds"][m];
                    let draw = r["draw"][i].as_f64().unwrap();
                    assert_eq!(w["actions"][i], draw < w["chance"][i].as_f64().unwrap());
                }
            }
        }
    }

    #[test]
    fn graph_only_uses_reachable_observers() {
        let mut w = World::default();
        let pairs = Draws(17).pairs();
        let j = pairs[4];
        let witness = (0..N).find(|&x| x != 4 && x != j).unwrap();
        w.seen[witness][j] = Observation {
            cooperation: 1,
            meetings: 1,
        };
        assert_eq!(w.chances(0, &pairs)[4], 0.5);
        assert_eq!(w.chances(1, &pairs)[4], 0.5);
        assert_eq!(w.chances(2, &pairs)[4], 2.0 / 3.0);
        assert_eq!(w.chances(3, &pairs)[4], 0.5);
        w.seen[4][witness] = Observation {
            cooperation: 1,
            meetings: 1,
        };
        assert_eq!(w.chances(3, &pairs)[4], 1.4 / 2.4);
        w.seen[4][j] = Observation {
            cooperation: 0,
            meetings: 1,
        };
        assert_eq!(w.chances(1, &pairs)[4], 1.0 / 3.0);
        assert_eq!(w.chances(0, &pairs)[4], 0.5);
    }

    #[test]
    fn repeated_pair_disappears_on_defection() {
        let mut w = World::default();
        let pairs = Draws(3).pairs();
        w.apply(&pairs, [true; N], [1.; N]);
        w.apply(&pairs, [true; N], [1.; N]);
        assert_eq!(w.metrics(), [1., 3., 0., 6., 0.]);
        let mut actions = [true; N];
        actions[0] = false;
        w.apply(&pairs, actions, [0.; N]);
        assert_eq!(w.points[0], 11);
        assert_eq!(w.points[pairs[0]], 6);
        assert_eq!(w.metrics()[3], 5.);
        assert_eq!(payoff(false, false), 1);
    }
}
