//! retrievalaudit CLI.
//!
//! `canon <manifest>` — print canonical manifest SHA.
//! `audit --manifest m.json --retrievals r.jsonl --truths t.jsonl --generations g.jsonl`
//!   — compute precision/recall@k, faithfulness, with 95% bootstrap CIs.
//!   Exit 0 Scored, 1 EmptyRetrieval, 2 Unverified.

use clap::{Parser, Subcommand};
use retrievalaudit::{
    audit, is_degenerate, manifest_sha256_hex, GenerationResult, GroundTruth, RagManifest,
    RetrievalResult, Verdict,
};
use std::path::PathBuf;

#[derive(Parser)]
#[command(name = "retrievalaudit", version, about = "Pre-registered RAG reproducibility audit")]
struct Cli {
    #[command(subcommand)]
    command: Cmd,
}

#[derive(Subcommand)]
enum Cmd {
    /// Canonical SHA-256 of a manifest.
    Canon {
        manifest: PathBuf,
    },
    /// Audit a full fixture. Exit code 0/1/2 for Scored/EmptyRetrieval/Unverified.
    Audit {
        #[arg(long)]
        manifest: PathBuf,
        /// JSONL file: one RetrievalResult per line.
        #[arg(long)]
        retrievals: PathBuf,
        /// JSONL file: one GroundTruth per line, paired by query_id.
        #[arg(long)]
        truths: PathBuf,
        /// JSONL file: one GenerationResult per line.
        #[arg(long)]
        generations: PathBuf,
        #[arg(long, default_value_t = 5)]
        min_token_len: usize,
        #[arg(long, default_value_t = 2000)]
        boot: usize,
        #[arg(long, default_value_t = 42)]
        seed: u64,
    },
    /// Model-free lexical strictness ladder on a seeded synthetic fixture.
    Ladder {
        #[arg(long, default_value_t = 7)]
        seed: u64,
        #[arg(long, default_value_t = 400)]
        n_claims: usize,
        #[arg(long, default_value_t = 2000)]
        boot: usize,
        #[arg(long)]
        out: PathBuf,
    },
    /// Model-free citation-faithfulness fixture: overlap check vs entailing distractors.
    Citefaith {
        #[arg(long, default_value_t = 7)]
        seed: u64,
        #[arg(long, default_value_t = 2000)]
        n: usize,
        #[arg(long)]
        out: PathBuf,
    },
    /// SIMULATED distractor ladder: stub overlap reader vs planted distractors.
    DistractorLadder {
        #[arg(long, default_value_t = 7)]
        seed: u64,
        #[arg(long, default_value_t = 20000)]
        n: usize,
        #[arg(long)]
        out: PathBuf,
    },
    /// Model-free pinpoint-corruption fixture: window verifiers vs shifted sentence indices.
    Pinpoint {
        #[arg(long, default_value_t = 7)]
        seed: u64,
        #[arg(long, default_value_t = 2000)]
        n: usize,
        #[arg(long)]
        out: PathBuf,
    },
    /// Model-free split-conformal withhold simulation on a seeded synthetic fixture.
    Withhold {
        #[arg(long, default_value_t = 7)]
        seed: u64,
        #[arg(long, default_value_t = 3000)]
        n_questions: usize,
        #[arg(long)]
        out: PathBuf,
    },
    /// Model-free withhold-cause simulation: retrieval miss vs verifier false reject vs true unsupported.
    WithholdCause {
        #[arg(long, default_value_t = 7)]
        seed: u64,
        #[arg(long, default_value_t = 3000)]
        n_questions: usize,
        #[arg(long)]
        out: PathBuf,
    },
    /// Model-free verifier threshold sweep beside always-answer and always-withhold rows.
    ThresholdSweep {
        #[arg(long, default_value_t = 7)]
        seed: u64,
        #[arg(long, default_value_t = 3000)]
        n_questions: usize,
        #[arg(long)]
        out: PathBuf,
    },
    /// Model-free abstention-flip sweep over the unlabeled share of relevant items.
    AbstentionFlip {
        #[arg(long, default_value_t = 7)]
        seed: u64,
        #[arg(long, default_value_t = 3000)]
        n_questions: usize,
        #[arg(long)]
        out: PathBuf,
    },
    /// Model-free abstention-layer simulation in front of the shared-wrong verifier.
    Abstain {
        #[arg(long, default_value_t = 7)]
        seed: u64,
        #[arg(long, default_value_t = 3000)]
        n_questions: usize,
        #[arg(long)]
        out: PathBuf,
    },
    /// Model-free coverage-cost simulation of a memory-conflict check on the shared-wrong verifier.
    Coverage {
        #[arg(long, default_value_t = 7)]
        seed: u64,
        #[arg(long, default_value_t = 3000)]
        n_questions: usize,
        #[arg(long)]
        out: PathBuf,
    },
    /// Model-free shared-wrong verifier simulation on a seeded synthetic fixture.
    Sharedwrong {
        #[arg(long, default_value_t = 7)]
        seed: u64,
        #[arg(long, default_value_t = 3000)]
        n_questions: usize,
        #[arg(long)]
        out: PathBuf,
    },
    /// Model-free verifier-strictness sweep on a seeded synthetic fixture.
    Strictness {
        #[arg(long, default_value_t = 7)]
        seed: u64,
        #[arg(long, default_value_t = 3000)]
        n_claims: usize,
        #[arg(long)]
        out: PathBuf,
    },
    /// Model-free support-form fixture: per-form false-withhold and false-accept rates of the overlap verifier.
    Supportforms {
        #[arg(long, default_value_t = 7)]
        seed: u64,
        #[arg(long, default_value_t = 400)]
        n: usize,
        #[arg(long)]
        out: PathBuf,
    },
    /// Model-free system ranking: do verifier families reorder two synthetic RAG systems?
    SystemRank {
        #[arg(long, default_value_t = 7)]
        seed: u64,
        #[arg(long, default_value_t = 3000)]
        n: usize,
        #[arg(long)]
        out: PathBuf,
    },
    /// Model-free verifier-family spread on one fixed support-form claim set.
    VerifierSpread {
        #[arg(long, default_value_t = 7)]
        seed: u64,
        #[arg(long, default_value_t = 3000)]
        n: usize,
        #[arg(long)]
        out: PathBuf,
    },
    /// Model-free paraphrase sweep: false-withhold rate of the overlap verifier as synonym replacement grows.
    ParaphraseSweep {
        #[arg(long, default_value_t = 7)]
        seed: u64,
        #[arg(long, default_value_t = 2000)]
        n: usize,
        #[arg(long)]
        out: PathBuf,
    },
    /// Model-free split-evidence simulation: per-passage vs joint-passage overlap verifier false-withhold rate.
    SplitEvidence {
        #[arg(long, default_value_t = 7)]
        seed: u64,
        #[arg(long, default_value_t = 2000)]
        n: usize,
        #[arg(long)]
        out: PathBuf,
    },
    /// Model-free claim-length sweep: overlap-verifier false-withhold rate at fixed per-token paraphrase probability.
    ClaimLength {
        #[arg(long, default_value_t = 7)]
        seed: u64,
        #[arg(long, default_value_t = 2000)]
        n: usize,
        #[arg(long)]
        out: PathBuf,
    },
    /// Model-free surface-form sweep: raw versus normalised overlap verifier false-withhold rate per surface class.
    SurfaceForms {
        #[arg(long, default_value_t = 7)]
        seed: u64,
        #[arg(long, default_value_t = 2000)]
        n: usize,
        #[arg(long)]
        out: PathBuf,
    },
    /// Model-free withhold-rule comparison: binary threshold versus three-way flag rule.
    WithholdRules {
        #[arg(long, default_value_t = 7)]
        seed: u64,
        #[arg(long, default_value_t = 2000)]
        n: usize,
        #[arg(long)]
        out: PathBuf,
    },
    /// Model-free sweep of the unanswerable share under a fixed binary withhold rule.
    UnanswerableSweep {
        #[arg(long, default_value_t = 7)]
        seed: u64,
        #[arg(long, default_value_t = 4000)]
        n: usize,
        #[arg(long)]
        out: PathBuf,
    },
    /// SIMULATED: false-withhold share when the threshold fixes the unanswerable accept rate, per d'.
    TargetWithholdSim {
        #[arg(long, default_value_t = 7)]
        seed: u64,
        #[arg(long, default_value_t = 20000)]
        n: usize,
        #[arg(long)]
        out: PathBuf,
    },
    /// Model-free conformal withholding coverage under a wrong-answer score shift.
    ShiftCoverage {
        #[arg(long, default_value_t = 7)]
        seed: u64,
        #[arg(long, default_value_t = 20000)]
        n: usize,
        #[arg(long)]
        out: PathBuf,
    },
    /// Model-free max-score vs score-gap withholding coverage at a fixed accepted-wrong budget.
    ScoreGapSim {
        #[arg(long, default_value_t = 7)]
        seed: u64,
        #[arg(long, default_value_t = 20000)]
        n: usize,
        #[arg(long)]
        out: PathBuf,
    },
    /// Model-free Benjamini-Hochberg per-sentence vs answer-level threshold withholding at one false-discovery budget.
    FdrSim {
        #[arg(long, default_value_t = 7)]
        seed: u64,
        #[arg(long, default_value_t = 20000)]
        n: usize,
        #[arg(long)]
        out: PathBuf,
    },
    /// Model-free false-withhold share of single-check vs two-check withholding over a base-rate grid.
    PpvSim {
        #[arg(long, default_value_t = 7)]
        seed: u64,
        #[arg(long, default_value_t = 200000)]
        n: usize,
        #[arg(long)]
        out: PathBuf,
    },
    /// Model-free sim of how audit size n sets recall shortfall of a percentile keep-threshold.
    AuditSizeSim {
        #[arg(long, default_value_t = 7)]
        seed: u64,
        #[arg(long, default_value_t = 4000)]
        reps: usize,
        #[arg(long, default_value_t = 200000)]
        heldout: usize,
        #[arg(long)]
        out: PathBuf,
    },
    /// Model-free sim of two verifier score shapes tuned to equal risk at 90% coverage, compared by AURC and crossings.
    RiskCoverageSim {
        #[arg(long, default_value_t = 7)]
        seed: u64,
        #[arg(long, default_value_t = 200000)]
        n: usize,
        #[arg(long)]
        out: PathBuf,
    },
    /// Model-free sim of withhold-if-either versus withhold-if-both for two correlated-noise verifiers.
    TwoVerifierSim {
        #[arg(long, default_value_t = 7)]
        seed: u64,
        #[arg(long, default_value_t = 200000)]
        n: usize,
        #[arg(long)]
        out: PathBuf,
    },
    /// Model-free sim of result-only versus traversal-path deletion audits as the deleted fraction grows.
    DeletionLeakSim {
        #[arg(long, default_value_t = 7)]
        seed: u64,
        #[arg(long, default_value_t = 2000)]
        n: usize,
        #[arg(long)]
        out: PathBuf,
    },
    /// Model-free sim of correct answers lost to withhold-on-link-failure, with and without a re-check.
    LinkFailureSim {
        #[arg(long, default_value_t = 7)]
        seed: u64,
        #[arg(long, default_value_t = 3000)]
        n_answers: usize,
        #[arg(long)]
        out: PathBuf,
    },
    /// Model-free sim of strict vs lenient withhold gates over per-link failure rate and citations per answer.
    LinkMultiSim {
        #[arg(long, default_value_t = 7)]
        seed: u64,
        #[arg(long, default_value_t = 20000)]
        n_answers: usize,
        #[arg(long)]
        out: PathBuf,
    },
    /// Model-free sim of false-withhold share and net-useful score over verifier false-reject rate, with an always-withhold floor.
    WithholdFloorSim {
        #[arg(long, default_value_t = 7)]
        seed: u64,
        #[arg(long, default_value_t = 20000)]
        n_answers: usize,
        #[arg(long)]
        out: PathBuf,
    },
    /// Model-free Jaccard agreement of 0.8 and 0.5 token-overlap verifier flag sets per planted rate.
    VerifierAgreement {
        #[arg(long, default_value_t = 7)]
        seed: u64,
        #[arg(long, default_value_t = 20000)]
        n: usize,
        #[arg(long)]
        out: PathBuf,
    },
    /// Model-free chunk-support check: share of 8-token spans whole inside one chunk, per chunk size and overlap.
    ChunkSupport {
        #[arg(long, default_value_t = 7)]
        seed: u64,
        #[arg(long, default_value_t = 2000)]
        n: usize,
        #[arg(long)]
        out: PathBuf,
    },
    /// Print the version banner and exit.
    Version,
}

fn read_jsonl<T: serde::de::DeserializeOwned>(p: &PathBuf) -> anyhow::Result<Vec<T>> {
    let text = std::fs::read_to_string(p)?;
    let mut out = Vec::new();
    for (i, line) in text.lines().enumerate() {
        let t = line.trim();
        if t.is_empty() {
            continue;
        }
        out.push(serde_json::from_str(t).map_err(|e| anyhow::anyhow!("line {}: {e}", i + 1))?);
    }
    Ok(out)
}

fn utc_iso(secs: u64) -> String {
    let (days, rem) = (secs / 86400, secs % 86400);
    let z = days as i64 + 719468;
    let era = z.div_euclid(146097);
    let doe = z.rem_euclid(146097);
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = yoe + era * 400 + if m <= 2 { 1 } else { 0 };
    format!("{y:04}-{m:02}-{d:02}T{:02}:{:02}:{:02}Z", rem / 3600, rem % 3600 / 60, rem % 60)
}

fn main() -> anyhow::Result<()> {
    let cli = Cli::parse();
    match cli.command {
        Cmd::Canon { manifest } => {
            let m: RagManifest = serde_json::from_str(&std::fs::read_to_string(&manifest)?)?;
            if let Some(r) = is_degenerate(&m) {
                eprintln!("manifest is degenerate: {r}");
                std::process::exit(2);
            }
            println!("{}", manifest_sha256_hex(&m));
        }
        Cmd::Audit {
            manifest,
            retrievals,
            truths,
            generations,
            min_token_len,
            boot,
            seed,
        } => {
            let m: RagManifest = serde_json::from_str(&std::fs::read_to_string(&manifest)?)?;
            let retrievals: Vec<RetrievalResult> = read_jsonl(&retrievals)?;
            let truths: Vec<GroundTruth> = read_jsonl(&truths)?;
            let generations: Vec<GenerationResult> = read_jsonl(&generations)?;
            let r = audit(&m, &retrievals, &truths, &generations, min_token_len, boot, seed);
            println!("{}", serde_json::to_string_pretty(&r)?);
            match r.verdict {
                Verdict::Scored => {}
                Verdict::EmptyRetrieval => std::process::exit(1),
                Verdict::Unverified(_) => std::process::exit(2),
            }
        }
        Cmd::Ladder { seed, n_claims, boot, out } => {
            let t0 = std::time::Instant::now();
            let started = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)?
                .as_secs();
            let ladder = retrievalaudit::ladder::run_ladder(seed, n_claims, boot);
            let doc = serde_json::json!({
                "ladder": ladder,
                "provenance": {
                    "started_at": utc_iso(started),
                    "seeds": [seed],
                    "command": format!("retrievalaudit ladder --seed {seed} --n-claims {n_claims} --boot {boot} --out {}", out.display()),
                    "hardware": "cpu",
                    "wall_s": t0.elapsed().as_secs_f64(),
                    "data_sources": [{"url": "synthetic: generated in-crate from seed, no external data", "license": "MIT"}],
                },
            });
            if let Some(d) = out.parent() {
                std::fs::create_dir_all(d)?;
            }
            std::fs::write(&out, serde_json::to_string_pretty(&doc)? + "\n")?;
        }
        Cmd::Withhold { seed, n_questions, out } => {
            let t0 = std::time::Instant::now();
            let started = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)?
                .as_secs();
            let withhold = retrievalaudit::withhold::run_withhold(seed, n_questions);
            let doc = serde_json::json!({
                "withhold": withhold,
                "provenance": {
                    "started_at": utc_iso(started),
                    "seeds": [seed],
                    "command": format!("retrievalaudit withhold --seed {seed} --n-questions {n_questions} --out {}", out.display()),
                    "hardware": "cpu",
                    "wall_s": t0.elapsed().as_secs_f64(),
                    "data_sources": [{"url": "synthetic: generated in-crate from seed, no external data", "license": "MIT"}],
                },
            });
            if let Some(d) = out.parent() {
                std::fs::create_dir_all(d)?;
            }
            std::fs::write(&out, serde_json::to_string_pretty(&doc)? + "\n")?;
        }
        Cmd::DistractorLadder { seed, n, out } => {
            let t0 = std::time::Instant::now();
            let started = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)?
                .as_secs();
            let mut doc = retrievalaudit::distractorladder::run_distractor_ladder(seed, n);
            doc["provenance"] = serde_json::json!({
                "started_at": utc_iso(started),
                "seeds": [seed],
                "command": format!("retrievalaudit distractor-ladder --seed {seed} --n {n} --out {}", out.display()),
                "hardware": "cpu",
                "wall_s": t0.elapsed().as_secs_f64(),
                "data_sources": [{"url": "synthetic: generated in-crate from seed, no external data", "license": "MIT"}],
            });
            if let Some(d) = out.parent() {
                std::fs::create_dir_all(d)?;
            }
            std::fs::write(&out, serde_json::to_string_pretty(&doc)? + "\n")?;
        }
        Cmd::Pinpoint { seed, n, out } => {
            let t0 = std::time::Instant::now();
            let started = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)?
                .as_secs();
            let mut doc = retrievalaudit::pinpoint::run_pinpoint(seed, n);
            doc["provenance"] = serde_json::json!({
                "started_at": utc_iso(started),
                "seeds": [seed],
                "command": format!("retrievalaudit pinpoint --seed {seed} --n {n} --out {}", out.display()),
                "hardware": "cpu",
                "wall_s": t0.elapsed().as_secs_f64(),
                "data_sources": [{"url": "synthetic: generated in-crate from seed, no external data", "license": "MIT"}],
            });
            if let Some(d) = out.parent() {
                std::fs::create_dir_all(d)?;
            }
            std::fs::write(&out, serde_json::to_string_pretty(&doc)? + "\n")?;
        }
        Cmd::Citefaith { seed, n, out } => {
            let t0 = std::time::Instant::now();
            let started = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)?
                .as_secs();
            let mut doc = retrievalaudit::citefaith::run_citefaith(seed, n);
            doc["provenance"] = serde_json::json!({
                "started_at": utc_iso(started),
                "seeds": [seed],
                "command": format!("retrievalaudit citefaith --seed {seed} --n {n} --out {}", out.display()),
                "hardware": "cpu",
                "wall_s": t0.elapsed().as_secs_f64(),
                "data_sources": [{"url": "synthetic: generated in-crate from seed, no external data", "license": "MIT"}],
            });
            if let Some(d) = out.parent() {
                std::fs::create_dir_all(d)?;
            }
            std::fs::write(&out, serde_json::to_string_pretty(&doc)? + "\n")?;
        }
        Cmd::Supportforms { seed, n, out } => {
            let t0 = std::time::Instant::now();
            let started = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)?
                .as_secs();
            let mut doc = retrievalaudit::supportforms::run_supportforms(seed, n);
            doc["provenance"] = serde_json::json!({
                "started_at": utc_iso(started),
                "seeds": [seed],
                "command": format!("retrievalaudit supportforms --seed {seed} --n {n} --out {}", out.display()),
                "hardware": "cpu",
                "wall_s": t0.elapsed().as_secs_f64(),
                "data_sources": [{"url": "synthetic: generated in-crate from seed, no external data", "license": "MIT"}],
            });
            if let Some(d) = out.parent() {
                std::fs::create_dir_all(d)?;
            }
            std::fs::write(&out, serde_json::to_string_pretty(&doc)? + "\n")?;
        }
        Cmd::SystemRank { seed, n, out } => {
            let t0 = std::time::Instant::now();
            let started = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)?
                .as_secs();
            let mut doc = retrievalaudit::systemrank::run_systemrank(seed, n);
            doc["provenance"] = serde_json::json!({
                "started_at": utc_iso(started),
                "seeds": [seed],
                "command": format!("retrievalaudit system-rank --seed {seed} --n {n} --out {}", out.display()),
                "hardware": "cpu",
                "wall_s": t0.elapsed().as_secs_f64(),
                "data_sources": [{"url": "synthetic: generated in-crate from seed, no external data", "license": "MIT"}],
            });
            if let Some(d) = out.parent() {
                std::fs::create_dir_all(d)?;
            }
            std::fs::write(&out, serde_json::to_string_pretty(&doc)? + "\n")?;
        }
        Cmd::VerifierSpread { seed, n, out } => {
            let t0 = std::time::Instant::now();
            let started = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)?
                .as_secs();
            let mut doc = retrievalaudit::verifierspread::run_verifierspread(seed, n);
            doc["provenance"] = serde_json::json!({
                "started_at": utc_iso(started),
                "seeds": [seed],
                "command": format!("retrievalaudit verifier-spread --seed {seed} --n {n} --out {}", out.display()),
                "hardware": "cpu",
                "wall_s": t0.elapsed().as_secs_f64(),
                "data_sources": [{"url": "synthetic: generated in-crate from seed, no external data", "license": "MIT"}],
            });
            if let Some(d) = out.parent() {
                std::fs::create_dir_all(d)?;
            }
            std::fs::write(&out, serde_json::to_string_pretty(&doc)? + "\n")?;
        }
        Cmd::Sharedwrong { seed, n_questions, out } => {
            let t0 = std::time::Instant::now();
            let started = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)?
                .as_secs();
            let mut doc = retrievalaudit::sharedwrong::run_sharedwrong(seed, n_questions);
            doc["provenance"] = serde_json::json!({
                "started_at": utc_iso(started),
                "seeds": [seed],
                "command": format!("retrievalaudit sharedwrong --seed {seed} --n-questions {n_questions} --out {}", out.display()),
                "hardware": "cpu",
                "wall_s": t0.elapsed().as_secs_f64(),
                "data_sources": [{"url": "synthetic: generated in-crate from seed, no external data", "license": "MIT"}],
            });
            if let Some(d) = out.parent() {
                std::fs::create_dir_all(d)?;
            }
            std::fs::write(&out, serde_json::to_string_pretty(&doc)? + "\n")?;
        }
        Cmd::Abstain { seed, n_questions, out } => {
            let t0 = std::time::Instant::now();
            let started = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)?
                .as_secs();
            let mut doc = retrievalaudit::abstain::run_abstain(seed, n_questions);
            doc["provenance"] = serde_json::json!({
                "started_at": utc_iso(started),
                "seeds": [seed],
                "command": format!("retrievalaudit abstain --seed {seed} --n-questions {n_questions} --out {}", out.display()),
                "hardware": "cpu",
                "wall_s": t0.elapsed().as_secs_f64(),
                "data_sources": [{"url": "synthetic: generated in-crate from seed, no external data", "license": "MIT"}],
            });
            if let Some(d) = out.parent() {
                std::fs::create_dir_all(d)?;
            }
            std::fs::write(&out, serde_json::to_string_pretty(&doc)? + "\n")?;
        }
        Cmd::WithholdCause { seed, n_questions, out } => {
            let t0 = std::time::Instant::now();
            let started = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)?
                .as_secs();
            let mut doc = retrievalaudit::withhold_cause::run_withhold_cause(seed, n_questions);
            doc["provenance"] = serde_json::json!({
                "started_at": utc_iso(started),
                "seeds": [seed],
                "command": format!("retrievalaudit withhold-cause --seed {seed} --n-questions {n_questions} --out {}", out.display()),
                "hardware": "cpu",
                "wall_s": t0.elapsed().as_secs_f64(),
                "data_sources": [{"url": "synthetic: generated in-crate from seed, no external data", "license": "MIT"}],
            });
            if let Some(d) = out.parent() {
                std::fs::create_dir_all(d)?;
            }
            std::fs::write(&out, serde_json::to_string_pretty(&doc)? + "\n")?;
        }
        Cmd::Coverage { seed, n_questions, out } => {
            let t0 = std::time::Instant::now();
            let started = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)?
                .as_secs();
            let mut doc = retrievalaudit::coverage::run_coverage(seed, n_questions);
            doc["provenance"] = serde_json::json!({
                "started_at": utc_iso(started),
                "seeds": [seed],
                "command": format!("retrievalaudit coverage --seed {seed} --n-questions {n_questions} --out {}", out.display()),
                "hardware": "cpu",
                "wall_s": t0.elapsed().as_secs_f64(),
                "data_sources": [{"url": "synthetic: generated in-crate from seed, no external data", "license": "MIT"}],
            });
            if let Some(d) = out.parent() {
                std::fs::create_dir_all(d)?;
            }
            std::fs::write(&out, serde_json::to_string_pretty(&doc)? + "\n")?;
        }
        Cmd::Strictness { seed, n_claims, out } => {
            let t0 = std::time::Instant::now();
            let started = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)?
                .as_secs();
            let mut doc = retrievalaudit::strictness::run_strictness(seed, n_claims);
            doc["provenance"] = serde_json::json!({
                "started_at": utc_iso(started),
                "seeds": [seed],
                "command": format!("retrievalaudit strictness --seed {seed} --n-claims {n_claims} --out {}", out.display()),
                "hardware": "cpu",
                "wall_s": t0.elapsed().as_secs_f64(),
                "data_sources": [{"url": "synthetic: generated in-crate from seed, no external data", "license": "MIT"}],
            });
            if let Some(d) = out.parent() {
                std::fs::create_dir_all(d)?;
            }
            std::fs::write(&out, serde_json::to_string_pretty(&doc)? + "\n")?;
        }
        Cmd::ThresholdSweep { seed, n_questions, out } => {
            let t0 = std::time::Instant::now();
            let started = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)?
                .as_secs();
            let mut doc = retrievalaudit::threshold_sweep::run_threshold_sweep(seed, n_questions);
            doc["provenance"] = serde_json::json!({
                "started_at": utc_iso(started),
                "seeds": [seed],
                "command": format!("retrievalaudit threshold-sweep --seed {seed} --n-questions {n_questions} --out {}", out.display()),
                "hardware": "cpu",
                "wall_s": t0.elapsed().as_secs_f64(),
                "data_sources": [{"url": "synthetic: generated in-crate from seed, no external data", "license": "MIT"}],
            });
            if let Some(d) = out.parent() {
                std::fs::create_dir_all(d)?;
            }
            std::fs::write(&out, serde_json::to_string_pretty(&doc)? + "\n")?;
        }
        Cmd::AbstentionFlip { seed, n_questions, out } => {
            let t0 = std::time::Instant::now();
            let started = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)?
                .as_secs();
            let mut doc = retrievalaudit::abstention_flip::run_abstention_flip(seed, n_questions);
            doc["provenance"] = serde_json::json!({
                "started_at": utc_iso(started),
                "seeds": [seed],
                "command": format!("retrievalaudit abstention-flip --seed {seed} --n-questions {n_questions} --out {}", out.display()),
                "hardware": "cpu",
                "wall_s": t0.elapsed().as_secs_f64(),
                "data_sources": [{"url": "synthetic: generated in-crate from seed, no external data", "license": "MIT"}],
            });
            if let Some(d) = out.parent() {
                std::fs::create_dir_all(d)?;
            }
            std::fs::write(&out, serde_json::to_string_pretty(&doc)? + "\n")?;
        }
        Cmd::ParaphraseSweep { seed, n, out } => {
            let t0 = std::time::Instant::now();
            let started = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)?
                .as_secs();
            let mut doc = retrievalaudit::paraphrase::run_paraphrase(seed, n);
            doc["provenance"] = serde_json::json!({
                "started_at": utc_iso(started),
                "seeds": [seed],
                "command": format!("retrievalaudit paraphrase-sweep --seed {seed} --n {n} --out {}", out.display()),
                "hardware": "cpu",
                "wall_s": t0.elapsed().as_secs_f64(),
                "data_sources": [{"url": "synthetic: generated in-crate from seed, no external data", "license": "MIT"}],
            });
            if let Some(d) = out.parent() {
                std::fs::create_dir_all(d)?;
            }
            std::fs::write(&out, serde_json::to_string_pretty(&doc)? + "\n")?;
        }
        Cmd::SplitEvidence { seed, n, out } => {
            let t0 = std::time::Instant::now();
            let started = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)?
                .as_secs();
            let mut doc = retrievalaudit::splitevidence::run_split_evidence(seed, n);
            doc["provenance"] = serde_json::json!({
                "started_at": utc_iso(started),
                "seeds": [seed],
                "command": format!("retrievalaudit split-evidence --seed {seed} --n {n} --out {}", out.display()),
                "hardware": "cpu",
                "wall_s": t0.elapsed().as_secs_f64(),
                "data_sources": [{"url": "synthetic: generated in-crate from seed, no external data", "license": "MIT"}],
            });
            if let Some(d) = out.parent() {
                std::fs::create_dir_all(d)?;
            }
            std::fs::write(&out, serde_json::to_string_pretty(&doc)? + "\n")?;
        }
        Cmd::ClaimLength { seed, n, out } => {
            let t0 = std::time::Instant::now();
            let started = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)?
                .as_secs();
            let mut doc = retrievalaudit::claimlength::run_claim_length(seed, n);
            doc["provenance"] = serde_json::json!({
                "started_at": utc_iso(started),
                "seeds": [seed],
                "command": format!("retrievalaudit claim-length --seed {seed} --n {n} --out {}", out.display()),
                "hardware": "cpu",
                "wall_s": t0.elapsed().as_secs_f64(),
                "data_sources": [{"url": "synthetic: generated in-crate from seed, no external data", "license": "MIT"}],
            });
            if let Some(d) = out.parent() {
                std::fs::create_dir_all(d)?;
            }
            std::fs::write(&out, serde_json::to_string_pretty(&doc)? + "\n")?;
        }
        Cmd::SurfaceForms { seed, n, out } => {
            let t0 = std::time::Instant::now();
            let started = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)?
                .as_secs();
            let mut doc = retrievalaudit::surfaceforms::run_surface_forms(seed, n);
            doc["provenance"] = serde_json::json!({
                "started_at": utc_iso(started),
                "seeds": [seed],
                "command": format!("retrievalaudit surface-forms --seed {seed} --n {n} --out {}", out.display()),
                "hardware": "cpu",
                "wall_s": t0.elapsed().as_secs_f64(),
                "data_sources": [{"url": "synthetic: generated in-crate from seed, no external data", "license": "MIT"}],
            });
            if let Some(d) = out.parent() {
                std::fs::create_dir_all(d)?;
            }
            std::fs::write(&out, serde_json::to_string_pretty(&doc)? + "\n")?;
        }
        Cmd::WithholdRules { seed, n, out } => {
            let t0 = std::time::Instant::now();
            let started = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)?
                .as_secs();
            let mut doc = retrievalaudit::withhold_rules::run_withhold_rules(seed, n);
            doc["provenance"] = serde_json::json!({
                "started_at": utc_iso(started),
                "seeds": [seed],
                "command": format!("retrievalaudit withhold-rules --seed {seed} --n {n} --out {}", out.display()),
                "hardware": "cpu",
                "wall_s": t0.elapsed().as_secs_f64(),
                "data_sources": [{"url": "synthetic: generated in-crate from seed, no external data", "license": "MIT"}],
            });
            if let Some(d) = out.parent() {
                std::fs::create_dir_all(d)?;
            }
            std::fs::write(&out, serde_json::to_string_pretty(&doc)? + "\n")?;
        }
        Cmd::UnanswerableSweep { seed, n, out } => {
            let t0 = std::time::Instant::now();
            let started = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)?
                .as_secs();
            let mut doc = retrievalaudit::unanswerable_sweep::run_unanswerable_sweep(seed, n);
            doc["provenance"] = serde_json::json!({
                "started_at": utc_iso(started),
                "seeds": [seed],
                "command": format!("retrievalaudit unanswerable-sweep --seed {seed} --n {n} --out {}", out.display()),
                "hardware": "cpu",
                "wall_s": t0.elapsed().as_secs_f64(),
                "data_sources": [{"url": "synthetic: generated in-crate from seed, no external data", "license": "MIT"}],
            });
            if let Some(d) = out.parent() {
                std::fs::create_dir_all(d)?;
            }
            std::fs::write(&out, serde_json::to_string_pretty(&doc)? + "\n")?;
        }
        Cmd::TargetWithholdSim { seed, n, out } => {
            let t0 = std::time::Instant::now();
            let started = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)?
                .as_secs();
            let mut doc = retrievalaudit::targetwithhold::run_target_withhold(seed, n);
            doc["provenance"] = serde_json::json!({
                "started_at": utc_iso(started),
                "seeds": [seed],
                "command": format!("retrievalaudit target-withhold-sim --seed {seed} --n {n} --out {}", out.display()),
                "hardware": "cpu",
                "wall_s": t0.elapsed().as_secs_f64(),
                "data_sources": [{"url": "synthetic: generated in-crate from seed, no external data", "license": "MIT"}],
            });
            if let Some(d) = out.parent() {
                std::fs::create_dir_all(d)?;
            }
            std::fs::write(&out, serde_json::to_string_pretty(&doc)? + "\n")?;
        }
        Cmd::ShiftCoverage { seed, n, out } => {
            let t0 = std::time::Instant::now();
            let started = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)?
                .as_secs();
            let mut doc = retrievalaudit::shiftcoverage::run_shift_coverage(seed, n);
            doc["provenance"] = serde_json::json!({
                "started_at": utc_iso(started),
                "seeds": [seed],
                "command": format!("retrievalaudit shift-coverage --seed {seed} --n {n} --out {}", out.display()),
                "hardware": "cpu",
                "wall_s": t0.elapsed().as_secs_f64(),
                "data_sources": [{"url": "synthetic: generated in-crate from seed, no external data", "license": "MIT"}],
            });
            if let Some(d) = out.parent() {
                std::fs::create_dir_all(d)?;
            }
            std::fs::write(&out, serde_json::to_string_pretty(&doc)? + "\n")?;
        }
        Cmd::ScoreGapSim { seed, n, out } => {
            let t0 = std::time::Instant::now();
            let started = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)?
                .as_secs();
            let mut doc = retrievalaudit::scoregap::run_score_gap(seed, n);
            doc["provenance"] = serde_json::json!({
                "started_at": utc_iso(started),
                "seeds": [seed],
                "command": format!("retrievalaudit score-gap-sim --seed {seed} --n {n} --out {}", out.display()),
                "hardware": "cpu",
                "wall_s": t0.elapsed().as_secs_f64(),
                "data_sources": [{"url": "synthetic: generated in-crate from seed, no external data", "license": "MIT"}],
            });
            if let Some(d) = out.parent() {
                std::fs::create_dir_all(d)?;
            }
            std::fs::write(&out, serde_json::to_string_pretty(&doc)? + "\n")?;
        }
        Cmd::FdrSim { seed, n, out } => {
            let t0 = std::time::Instant::now();
            let started = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)?
                .as_secs();
            let mut doc = retrievalaudit::fdrsim::run_fdr_sim(seed, n);
            doc["provenance"] = serde_json::json!({
                "started_at": utc_iso(started),
                "seeds": [seed],
                "command": format!("retrievalaudit fdr-sim --seed {seed} --n {n} --out {}", out.display()),
                "hardware": "cpu",
                "wall_s": t0.elapsed().as_secs_f64(),
                "data_sources": [{"url": "synthetic: generated in-crate from seed, no external data", "license": "MIT"}],
            });
            if let Some(d) = out.parent() {
                std::fs::create_dir_all(d)?;
            }
            std::fs::write(&out, serde_json::to_string_pretty(&doc)? + "\n")?;
        }
        Cmd::PpvSim { seed, n, out } => {
            let t0 = std::time::Instant::now();
            let started = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)?
                .as_secs();
            let mut doc = retrievalaudit::ppvsim::run_ppv_sim(seed, n);
            doc["provenance"] = serde_json::json!({
                "started_at": utc_iso(started),
                "seeds": [seed],
                "command": format!("retrievalaudit ppv-sim --seed {seed} --n {n} --out {}", out.display()),
                "hardware": "cpu",
                "wall_s": t0.elapsed().as_secs_f64(),
                "data_sources": [{"url": "synthetic: generated in-crate from seed, no external data", "license": "MIT"}],
            });
            if let Some(d) = out.parent() {
                std::fs::create_dir_all(d)?;
            }
            std::fs::write(&out, serde_json::to_string_pretty(&doc)? + "\n")?;
        }
        Cmd::AuditSizeSim { seed, reps, heldout, out } => {
            let t0 = std::time::Instant::now();
            let started = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)?
                .as_secs();
            let mut doc = retrievalaudit::auditsizesim::run_audit_size_sim(seed, reps, heldout);
            doc["provenance"] = serde_json::json!({
                "started_at": utc_iso(started),
                "seeds": [seed],
                "command": format!("retrievalaudit audit-size-sim --seed {seed} --reps {reps} --heldout {heldout} --out {}", out.display()),
                "hardware": "cpu",
                "wall_s": t0.elapsed().as_secs_f64(),
                "data_sources": [{"url": "synthetic: generated in-crate from seed, no external data", "license": "MIT"}],
            });
            if let Some(d) = out.parent() {
                std::fs::create_dir_all(d)?;
            }
            std::fs::write(&out, serde_json::to_string_pretty(&doc)? + "\n")?;
        }
        Cmd::RiskCoverageSim { seed, n, out } => {
            let t0 = std::time::Instant::now();
            let started = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)?
                .as_secs();
            let mut doc = retrievalaudit::riskcoveragesim::run_risk_coverage_sim(seed, n);
            doc["provenance"] = serde_json::json!({
                "started_at": utc_iso(started),
                "seeds": [seed],
                "command": format!("retrievalaudit risk-coverage-sim --seed {seed} --n {n} --out {}", out.display()),
                "hardware": "cpu",
                "wall_s": t0.elapsed().as_secs_f64(),
                "data_sources": [{"url": "synthetic: generated in-crate from seed, no external data", "license": "MIT"}],
            });
            if let Some(d) = out.parent() {
                std::fs::create_dir_all(d)?;
            }
            std::fs::write(&out, serde_json::to_string_pretty(&doc)? + "\n")?;
        }
        Cmd::TwoVerifierSim { seed, n, out } => {
            let t0 = std::time::Instant::now();
            let started = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)?
                .as_secs();
            let mut doc = retrievalaudit::twoverifiersim::run_two_verifier_sim(seed, n);
            doc["provenance"] = serde_json::json!({
                "started_at": utc_iso(started),
                "seeds": [seed],
                "command": format!("retrievalaudit two-verifier-sim --seed {seed} --n {n} --out {}", out.display()),
                "hardware": "cpu",
                "wall_s": t0.elapsed().as_secs_f64(),
                "data_sources": [{"url": "synthetic: generated in-crate from seed, no external data", "license": "MIT"}],
            });
            if let Some(d) = out.parent() {
                std::fs::create_dir_all(d)?;
            }
            std::fs::write(&out, serde_json::to_string_pretty(&doc)? + "\n")?;
        }
        Cmd::DeletionLeakSim { seed, n, out } => {
            let t0 = std::time::Instant::now();
            let started = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)?
                .as_secs();
            let mut doc = retrievalaudit::deletion_leak::run_deletion_leak_sim(seed, n);
            doc["provenance"] = serde_json::json!({
                "started_at": utc_iso(started),
                "seeds": [seed],
                "command": format!("retrievalaudit deletion-leak-sim --seed {seed} --n {n} --out {}", out.display()),
                "hardware": "cpu",
                "wall_s": t0.elapsed().as_secs_f64(),
                "data_sources": [{"url": "synthetic: generated in-crate from seed, no external data", "license": "MIT"}],
            });
            if let Some(d) = out.parent() {
                std::fs::create_dir_all(d)?;
            }
            std::fs::write(&out, serde_json::to_string_pretty(&doc)? + "\n")?;
        }
        Cmd::LinkFailureSim { seed, n_answers, out } => {
            let t0 = std::time::Instant::now();
            let started = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)?
                .as_secs();
            let mut doc = retrievalaudit::linkfail::run_link_failure_sim(seed, n_answers);
            doc["provenance"] = serde_json::json!({
                "started_at": utc_iso(started),
                "seeds": [seed],
                "command": format!("retrievalaudit link-failure-sim --seed {seed} --n-answers {n_answers} --out {}", out.display()),
                "hardware": "cpu",
                "wall_s": t0.elapsed().as_secs_f64(),
                "data_sources": [{"url": "synthetic: generated in-crate from seed, no external data", "license": "MIT"}],
            });
            if let Some(d) = out.parent() {
                std::fs::create_dir_all(d)?;
            }
            std::fs::write(&out, serde_json::to_string_pretty(&doc)? + "\n")?;
        }
        Cmd::LinkMultiSim { seed, n_answers, out } => {
            let t0 = std::time::Instant::now();
            let started = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)?
                .as_secs();
            let mut doc = retrievalaudit::linkmulti::run_link_multi_sim(seed, n_answers);
            doc["provenance"] = serde_json::json!({
                "started_at": utc_iso(started),
                "seeds": [seed],
                "command": format!("retrievalaudit link-multi-sim --seed {seed} --n-answers {n_answers} --out {}", out.display()),
                "hardware": "cpu",
                "wall_s": t0.elapsed().as_secs_f64(),
                "data_sources": [{"url": "synthetic: generated in-crate from seed, no external data", "license": "MIT"}],
            });
            if let Some(d) = out.parent() {
                std::fs::create_dir_all(d)?;
            }
            std::fs::write(&out, serde_json::to_string_pretty(&doc)? + "\n")?;
        }
        Cmd::WithholdFloorSim { seed, n_answers, out } => {
            let t0 = std::time::Instant::now();
            let started = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)?
                .as_secs();
            let mut doc = retrievalaudit::withholdfloor::run_withhold_floor_sim(seed, n_answers);
            doc["provenance"] = serde_json::json!({
                "started_at": utc_iso(started),
                "seeds": [seed],
                "command": format!("retrievalaudit withhold-floor-sim --seed {seed} --n-answers {n_answers} --out {}", out.display()),
                "hardware": "cpu",
                "wall_s": t0.elapsed().as_secs_f64(),
                "data_sources": [{"url": "synthetic: generated in-crate from seed, no external data", "license": "MIT"}],
            });
            if let Some(d) = out.parent() {
                std::fs::create_dir_all(d)?;
            }
            std::fs::write(&out, serde_json::to_string_pretty(&doc)? + "\n")?;
        }
        Cmd::VerifierAgreement { seed, n, out } => {
            let t0 = std::time::Instant::now();
            let started = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)?
                .as_secs();
            let mut doc = retrievalaudit::verifieragreement::run_verifier_agreement(seed, n);
            doc["provenance"] = serde_json::json!({
                "started_at": utc_iso(started),
                "seeds": [seed],
                "command": format!("retrievalaudit verifier-agreement --seed {seed} --n {n} --out {}", out.display()),
                "hardware": "cpu",
                "wall_s": t0.elapsed().as_secs_f64(),
                "data_sources": [{"url": "synthetic: generated in-crate from seed, no external data", "license": "MIT"}],
            });
            if let Some(d) = out.parent() {
                std::fs::create_dir_all(d)?;
            }
            std::fs::write(&out, serde_json::to_string_pretty(&doc)? + "\n")?;
        }
        Cmd::ChunkSupport { seed, n, out } => {
            let t0 = std::time::Instant::now();
            let started = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)?
                .as_secs();
            let mut doc = retrievalaudit::chunksupport::run_chunk_support(seed, n);
            doc["provenance"] = serde_json::json!({
                "started_at": utc_iso(started),
                "seeds": [seed],
                "command": format!("retrievalaudit chunk-support --seed {seed} --n {n} --out {}", out.display()),
                "hardware": "cpu",
                "wall_s": t0.elapsed().as_secs_f64(),
                "data_sources": [{"url": "synthetic: generated in-crate from seed, no external data", "license": "MIT"}],
            });
            if let Some(d) = out.parent() {
                std::fs::create_dir_all(d)?;
            }
            std::fs::write(&out, serde_json::to_string_pretty(&doc)? + "\n")?;
        }
        Cmd::Version => println!("retrievalaudit {}", env!("CARGO_PKG_VERSION")),
    }
    Ok(())
}
