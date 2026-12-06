//! Distractor ladder: how often a stub overlap reader cites a planted distractor
//! as distractors are added to a gold passage, beside a uniform random-citation floor.

use rand::{Rng, SeedableRng};
use rand_pcg::Pcg64Mcg;
use serde_json::{json, Value};

pub const RUNGS: [usize; 4] = [0, 1, 2, 4];
pub const TOKENS: usize = 6;
pub const P_GOLD: f64 = 0.7;
pub const P_DISTRACTOR: f64 = 0.5;

fn overlap(rng: &mut Pcg64Mcg, p: f64) -> usize {
    (0..TOKENS).filter(|_| rng.gen_bool(p)).count()
}

/// Returns true when the reader cites a distractor.
fn cites_distractor(rng: &mut Pcg64Mcg, n_distractors: usize) -> bool {
    let gold = overlap(rng, P_GOLD);
    let mut best = gold;
    let mut top: Vec<usize> = vec![0]; // index 0 = gold
    for i in 1..=n_distractors {
        let s = overlap(rng, P_DISTRACTOR);
        if s > best {
            best = s;
            top = vec![i];
        } else if s == best {
            top.push(i);
        }
    }
    top[rng.gen_range(0..top.len())] != 0
}

pub fn run_distractor_ladder(seed: u64, n: usize) -> Value {
    let mut by_rung = serde_json::Map::new();
    let mut rates = Vec::new();
    for d in RUNGS {
        let mut rng = Pcg64Mcg::seed_from_u64(seed.wrapping_add(d as u64 * 1_000_003));
        let c = (0..n).filter(|_| cites_distractor(&mut rng, d)).count();
        let rate = c as f64 / n as f64;
        rates.push(rate);
        by_rung.insert(
            format!("d{d}"),
            json!({"distractors": d, "n": n, "n_distractor_cited": c,
                   "distractor_citation_rate": rate,
                   "random_floor": d as f64 / (d as f64 + 1.0)}),
        );
    }
    let max = *rates.last().unwrap();
    let floor = RUNGS[RUNGS.len() - 1] as f64 / (RUNGS[RUNGS.len() - 1] as f64 + 1.0);
    json!({
        "ladder": {
            "tokens": TOKENS,
            "p_gold": P_GOLD,
            "p_distractor": P_DISTRACTOR,
            "by_rung": by_rung,
            "strictly_increasing": rates.windows(2).all(|w| w[1] > w[0]),
            "distractor_citation_rate_at_max_rung": max,
            "random_floor_at_max_rung": floor,
            "below_random_floor": max < floor,
        }
    })
}
