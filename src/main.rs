//! bench-report: a Rust implementation of the shared `make_report`.
//!
//! Each bench crate's pre-registration says "Results live in
//! `results/*.json`" and "README numbers are rendered from committed
//! JSON by scripts/make_report." This tool is that renderer. It reads
//! a directory of result JSONs, extracts a configurable set of
//! top-level fields (string or number), and emits a Markdown table —
//! either to stdout or spliced into a README between the sentinel
//! comments:
//!
//! ```text
//! <!-- RESULTS:START -->
//! ...table rendered here...
//! <!-- RESULTS:END -->
//! ```
//!
//! Per-crate result shapes differ, so the field list is a CLI argument.
//! The tool refuses to render if any requested field is missing from a
//! file — a silent "n/a" would hide drift.

use clap::{Parser, Subcommand};
use std::path::PathBuf;

#[derive(Parser)]
#[command(name = "bench-report", version, about = "Shared results-to-README renderer")]
struct Cli {
    #[command(subcommand)]
    command: Cmd,
}

#[derive(Subcommand)]
enum Cmd {
    /// List the result files and their top-level fields. Useful when
    /// deciding which fields to pass to `render`.
    List {
        /// Results directory. All `*.json` files are read.
        #[arg(long)]
        dir: PathBuf,
    },
    /// Render a Markdown table of the requested fields from every JSON
    /// in the results directory. Exit code 1 if any requested field is
    /// missing from any file.
    Render {
        #[arg(long)]
        dir: PathBuf,
        /// Comma-separated list of top-level JSON field names to render
        /// as columns. The first column is always the filename stem.
        #[arg(long)]
        fields: String,
        /// If set, splice the table between `<!-- RESULTS:START -->`
        /// and `<!-- RESULTS:END -->` in this README. Fails if neither
        /// sentinel is present.
        #[arg(long)]
        splice_into: Option<PathBuf>,
    },
    /// Render one HTML status page across many repositories from a JSON
    /// config. Every number on the page comes from a committed result file
    /// or a README block that a repo's own renderer produced; the page adds
    /// git provenance (commit, date, dirty flag) per repo and nothing else.
    Dashboard {
        /// Config JSON: {"title","projects":[{name,family,dir,repo_url,note,sources:[...]}]}.
        #[arg(long)]
        config: PathBuf,
        /// Directory that relative `dir` entries in the config resolve against.
        #[arg(long)]
        base: PathBuf,
        #[arg(long)]
        out: PathBuf,
    },
    /// Write a reproducibility manifest: SHA-256 of every regular file
    /// under each given path (recursively; hidden files skipped), plus the
    /// toolchain and the time. Exit code 1 if `--check` is given and any
    /// hash in the existing manifest differs.
    Manifest {
        /// Files or directories to hash. Directories are walked.
        #[arg(long, required = true, num_args = 1..)]
        paths: Vec<PathBuf>,
        /// Destination manifest JSON.
        #[arg(long)]
        out: PathBuf,
        /// Compare against the existing manifest at `--out` instead of writing.
        #[arg(long, default_value_t = false)]
        check: bool,
    },
    /// Simulate seeded binary judge verdicts with intra-item correlation and
    /// report the coverage of a naive repeat-level Wald interval against an
    /// item-clustered bootstrap interval, per rho.
    Coverage {
        #[arg(long, default_value_t = 7)]
        seed: u64,
        #[arg(long)]
        out: PathBuf,
    },
    /// Coverage of the item-clustered percentile bootstrap against an
    /// item-level t interval for repeated binary judge verdicts at few items.
    JudgeRepeatSmall {
        #[arg(long, default_value_t = 7)]
        seed: u64,
        #[arg(long)]
        out: PathBuf,
    },
    /// Coverage and width of a Beta(1,1) credible interval, a Wilson interval
    /// and a percentile bootstrap for one binary pass rate at few items.
    PassRateSmall {
        #[arg(long, default_value_t = 7)]
        seed: u64,
        #[arg(long)]
        out: PathBuf,
    },
    /// Simulate a seeded binary item stream whose accuracy steps up mid-run
    /// and report how often a fixed Wald half-width stopping rule stops with
    /// an interval that excludes the post-drift accuracy.
    DriftStop {
        #[arg(long, default_value_t = 7)]
        seed: u64,
        #[arg(long)]
        out: PathBuf,
    },
    /// Simulate seeded task pools with Beta-distributed per-task success of
    /// equal mean and varying spread, and report the gap between the
    /// tau-bench pass^k estimator and p^k from the pool mean.
    PassHat {
        #[arg(long, default_value_t = 7)]
        seed: u64,
        #[arg(long)]
        out: PathBuf,
    },
    /// Simulate seeded paired prompt sets over a grid of true flip rates and
    /// report the smallest paired count at which a 95% Wilson (and Wald)
    /// interval excludes zero in at least 80% of draws.
    FlipSizing {
        #[arg(long, default_value_t = 7)]
        seed: u64,
        #[arg(long)]
        out: PathBuf,
    },
    /// Simulate seeded best-of-10 selection from binary judge verdicts
    /// averaged over 1 to 15 repeats at several within-candidate correlations
    /// and report how often the truly best candidate is picked.
    JudgeTop1 {
        #[arg(long, default_value_t = 7)]
        seed: u64,
        #[arg(long)]
        out: PathBuf,
    },
    /// Simulate seeded judge-selected best-of-4 over 200 prompts and compare
    /// uniform and close-margin-enriched allocation of a 40-label audit by
    /// RMSE of the inverse-probability-weighted corrected success rate.
    AuditAlloc {
        #[arg(long, default_value_t = 7)]
        seed: u64,
        #[arg(long)]
        out: PathBuf,
    },
    /// Simulate seeded pairwise judges with a position-bias parameter and
    /// report how often a swap-inconsistency threshold flags them.
    SwapDetect {
        #[arg(long, default_value_t = 7)]
        seed: u64,
        #[arg(long)]
        out: PathBuf,
    },
    /// Sweep the pairwise judge's base accuracy at fixed position bias and
    /// report how often the swap-inconsistency threshold flags it.
    SwapAccuracy {
        #[arg(long, default_value_t = 7)]
        seed: u64,
        #[arg(long)]
        out: PathBuf,
    },
    /// Simulate seeded paired refusal decisions with directional flip rates
    /// and report the power of a two-sided exact McNemar test by pair count.
    FlipPower {
        #[arg(long, default_value_t = 7)]
        seed: u64,
        #[arg(long)]
        out: PathBuf,
    },
    /// Simulate seeded Beta task pools with n attempts per task and report
    /// bias and RMSE of the combinatorial pass^4 estimate against the pool's
    /// true mean of p^4.
    PassHatAttempts {
        #[arg(long, default_value_t = 7)]
        seed: u64,
        #[arg(long)]
        out: PathBuf,
    },
    /// Simulate seeded Beta task pools and report the bias of the plug-in
    /// pass@k and the unbiased pass@k estimator against the pool's true mean
    /// of 1-(1-p)^k over a grid of samples per task n and k.
    PassAtK {
        #[arg(long, default_value_t = 7)]
        seed: u64,
        #[arg(long)]
        out: PathBuf,
    },
    /// Simulate a judge (sensitivity 0.9, specificity 0.8) on 2000 items and
    /// compare the coverage of a normal-approximation prediction-powered 95%
    /// interval with a Wilson interval on the gold labels alone.
    PpiLabels {
        #[arg(long, default_value_t = 7)]
        seed: u64,
        #[arg(long)]
        out: PathBuf,
    },
    /// Simulate binary judge trials with a per-trial flip probability and
    /// report the smallest odd trial count whose majority vote agrees with the
    /// 51-trial majority in at least 95% of items.
    MajorityVote {
        #[arg(long, default_value_t = 7)]
        seed: u64,
        #[arg(long)]
        out: PathBuf,
    },
    /// Simulate juries of independent-accuracy judges with a shared-error
    /// probability rho and report the smallest odd jury size whose majority
    /// reaches 0.9 accuracy (0 when unreachable on the grid 1 to 31).
    JuryVote {
        #[arg(long, default_value_t = 7)]
        seed: u64,
        #[arg(long)]
        out: PathBuf,
    },
    /// Score N models with true accuracies 0.60 + 0.01 i once each on a fixed
    /// item count, select the highest observed score, and report the winner's
    /// mean observed-minus-true bias and how often it is the true best.
    WinnerCurse {
        #[arg(long, default_value_t = 7)]
        seed: u64,
        #[arg(long)]
        out: PathBuf,
    },
    /// Score 8 models with true accuracies 0.60 to 0.67 on 50, 200 and 1000
    /// items and report how often the observed top model is the true best,
    /// beside the mean bootstrap rank-1 probability of the observed top model.
    Top1Items {
        #[arg(long, default_value_t = 7)]
        seed: u64,
        #[arg(long)]
        out: PathBuf,
    },
    /// Score M equal-accuracy models on shared items and report the share of
    /// replications with at least one false pairwise separation, uncorrected
    /// and with Holm correction, for M=4, 8 and 16.
    PairsFwer {
        #[arg(long, default_value_t = 7)]
        seed: u64,
        #[arg(long)]
        out: PathBuf,
    },
    /// Find the item count at which an unpaired two-proportion z test and a
    /// paired McNemar z test reach 80% power for two models 3 points apart,
    /// at item-level correlation 0, 0.3 and 0.6, and report the ratio.
    PairedN {
        #[arg(long, default_value_t = 7)]
        seed: u64,
        #[arg(long)]
        out: PathBuf,
    },
    /// Score two equal-accuracy systems once each on shared tasks with
    /// Beta-distributed per-task success and report how often a single run
    /// shows system A ahead by at least 2 points, per task count.
    SingleRunGain {
        #[arg(long, default_value_t = 7)]
        seed: u64,
        #[arg(long)]
        out: PathBuf,
    },
    /// One model under two serving configs with a fixed per-item discordance
    /// rate: how often config A shows a spurious gain of at least 2 points.
    ServingFlip {
        #[arg(long, default_value_t = 7)]
        seed: u64,
        #[arg(long)]
        out: PathBuf,
    },
    /// Ten models on an accuracy ladder over shared items: size of the
    /// 95% paired-bootstrap max-statistic winner set and inclusion of the
    /// true best model, by item count.
    WinnerSet {
        #[arg(long, default_value_t = 7)]
        seed: u64,
        #[arg(long)]
        out: PathBuf,
    },
    /// Ten models on an accuracy ladder over shared items where chosen
    /// models leak a fraction of items: Kendall tau against the clean
    /// ranking and top-1 change rate.
    ContamRank {
        #[arg(long, default_value_t = 7)]
        seed: u64,
        #[arg(long)]
        out: PathBuf,
    },
    /// 100 items with R repeated binary runs each at a chosen intraclass
    /// correlation: item-cluster bootstrap half-width at R runs as a ratio
    /// to the half-width on the true per-item probabilities.
    VarianceCeiling {
        #[arg(long, default_value_t = 7)]
        seed: u64,
        #[arg(long)]
        out: PathBuf,
    },
    /// N items with R binary runs each: item and run shares of the variance
    /// of the mean score from a two-way variance-component decomposition.
    SeedItem {
        #[arg(long, default_value_t = 7)]
        seed: u64,
        #[arg(long)]
        out: PathBuf,
    },
    /// 10 models on an accuracy ladder with independent model-specific prompt
    /// variant shifts: share of adjacent model pairs whose order reverses
    /// when scored on the mean of V prompt variants.
    PromptRank {
        #[arg(long, default_value_t = 7)]
        seed: u64,
        #[arg(long)]
        out: PathBuf,
    },
    /// 10 models on a 0.90 to 0.98 accuracy ladder against items whose labels
    /// are wrong at rate e: correctly ordered share of adjacent model pairs.
    LabelCeiling {
        #[arg(long, default_value_t = 7)]
        seed: u64,
        #[arg(long)]
        out: PathBuf,
    },
    /// 10 models on a 0.50 to 0.68 accuracy ladder: tiers chained from
    /// overlapping 80% bootstrap rank intervals, share of true adjacent pairs
    /// separated and share of tiers contiguous in the true order.
    RankTier {
        #[arg(long, default_value_t = 7)]
        seed: u64,
        #[arg(long)]
        out: PathBuf,
    },
    /// 10 models with abstention policies scored as correct minus lambda
    /// times wrong: share of model pairs whose order reverses against
    /// lambda 0 over a lambda grid.
    PenaltyRank {
        #[arg(long, default_value_t = 7)]
        seed: u64,
        #[arg(long)]
        out: PathBuf,
    },
    /// 10 models on an accuracy ladder over items of unequal per-item
    /// variance: correctly ordered share of model pairs under uniform and
    /// pilot-then-variance-proportional allocation at equal total runs.
    AdaptiveAlloc {
        #[arg(long, default_value_t = 7)]
        seed: u64,
        #[arg(long)]
        out: PathBuf,
    },
    /// Draw random item subsets of 50, 100, 250 and 500 from a fixed
    /// 2000-item benchmark and report how often a model pair 2 points apart
    /// keeps the full-benchmark ordering.
    SubsetRank {
        #[arg(long, default_value_t = 7)]
        seed: u64,
        #[arg(long)]
        out: PathBuf,
    },
    /// Simulate a judge with sensitivity 0.9 and specificity 0.8 and report
    /// bias and 95% coverage of the raw rate and the Rogan-Gladen estimate.
    RoganGladen {
        #[arg(long, default_value_t = 7)]
        seed: u64,
        #[arg(long)]
        out: PathBuf,
    },
    /// Simulate a fixed Beta task pool scored over k independent whole-agent
    /// runs and report how often two independent k-run averages give opposite
    /// release-gate verdicts, for k from 1 to 16.
    RunGateFlip {
        #[arg(long, default_value_t = 7)]
        seed: u64,
        #[arg(long)]
        out: PathBuf,
    },
    /// Simulate two equal systems on Beta task pools and report how often a
    /// pooled Beta-posterior interval non-overlap rule and an item-clustered
    /// bootstrap non-overlap rule call them different, by trials per task.
    OverlapRule {
        #[arg(long, default_value_t = 7)]
        seed: u64,
        #[arg(long)]
        out: PathBuf,
    },
    /// Simulate a pairwise judge with fixed position bias and a tie zone and
    /// report flip rate, tie rate and first-position pick rate by tie width.
    TieFlip {
        #[arg(long, default_value_t = 7)]
        seed: u64,
        #[arg(long)]
        out: PathBuf,
    },
    /// Simulate re-judging the same outputs with an independent per-item flip
    /// probability and report the share of release-gate verdicts that change,
    /// by threshold offset below the pool pass rate.
    GateFlip {
        #[arg(long, default_value_t = 7)]
        seed: u64,
        #[arg(long)]
        out: PathBuf,
    },
    /// Simulate two independent binary raters of fixed accuracy and report raw
    /// agreement, Cohen's kappa and their gap as the label base rate rises.
    KappaGap {
        #[arg(long, default_value_t = 7)]
        seed: u64,
        #[arg(long)]
        out: PathBuf,
    },
    /// Compare a k-invariant constant-responder floor (0.38 of tasks passed on
    /// every trial) with a seeded Beta-spread model and report the first k at
    /// which the model's mean pass^k falls below the floor.
    PassHatCross {
        #[arg(long, default_value_t = 7)]
        seed: u64,
        #[arg(long)]
        out: PathBuf,
    },
    /// Repeat the constant-responder floor comparison at Beta concentrations
    /// 2, 8 and 32 and report the first k below the floor for each.
    PassHatCrossgrid {
        #[arg(long, default_value_t = 7)]
        seed: u64,
        #[arg(long)]
        out: PathBuf,
    },
    /// Simulate two models on independent seeded Beta task pools and report
    /// the share of replications where the pass^4 gap has the wrong sign as
    /// runs per task grow from 4 to 64.
    PassHatRuns {
        #[arg(long, default_value_t = 7)]
        seed: u64,
        #[arg(long)]
        out: PathBuf,
    },
    /// Simulate seeded Beta task pools and report the mean task-bootstrap 95%
    /// interval width of pass^k and the share of draws where two models with a
    /// stated true pass^k gap are misordered, for task counts 20 to 500.
    PassHatWidth {
        #[arg(long, default_value_t = 7)]
        seed: u64,
        #[arg(long)]
        out: PathBuf,
    },
    /// Simulate a shared pipeline-level offset on item success and compare a
    /// single-pipeline item Wald interval with a 5-pipeline t interval as
    /// items grow from 50 to 3200.
    PipelineCoverage {
        #[arg(long, default_value_t = 7)]
        seed: u64,
        #[arg(long)]
        out: PathBuf,
    },
    /// Simulate seeded 40-task pools and score a deterministic constant
    /// responder and a stochastic responder of equal pass@1 with the
    /// tau-bench pass^k estimator over k = 1..8.
    PassHatFloor {
        #[arg(long, default_value_t = 7)]
        seed: u64,
        #[arg(long)]
        out: PathBuf,
    },
    /// Simulate seeded 40-task pools of equal per-task success whose attempts
    /// share a latent per-task bit with copy probability rho, and report the
    /// gap between tau-bench pass^k and p^k from the observed mean.
    PassHatCorr {
        #[arg(long, default_value_t = 7)]
        seed: u64,
        #[arg(long)]
        out: PathBuf,
    },
    /// Simulate seeded Beta task pools and count how often a run-level and a
    /// task-cluster bootstrap 95% interval on pass^k contain the pool's true
    /// mean of q^k, at k = 1, 4 and 8.
    PassHatCi {
        #[arg(long, default_value_t = 7)]
        seed: u64,
        #[arg(long)]
        out: PathBuf,
    },
    /// Simulate seeded Beta task pools of 5, 10 and 20 tasks and count how
    /// often a run-level and a task-cluster bootstrap 95% interval on pass^4
    /// contain the pool's true mean of q^4.
    PassHatFew {
        #[arg(long, default_value_t = 7)]
        seed: u64,
        #[arg(long)]
        out: PathBuf,
    },
}

fn walk(p: &PathBuf, acc: &mut Vec<PathBuf>) -> anyhow::Result<()> {
    if p.is_dir() {
        let mut kids: Vec<PathBuf> = std::fs::read_dir(p)?
            .filter_map(|e| e.ok())
            .map(|e| e.path())
            .filter(|k| {
                !k.file_name()
                    .and_then(|n| n.to_str())
                    .is_some_and(|n| n.starts_with('.'))
            })
            .collect();
        kids.sort();
        for k in kids {
            walk(&k, acc)?;
        }
    } else if p.is_file() {
        acc.push(p.clone());
    }
    Ok(())
}

fn sha256_file(p: &PathBuf) -> anyhow::Result<String> {
    use sha2::Digest;
    let bytes = std::fs::read(p)?;
    Ok(hex::encode(sha2::Sha256::digest(&bytes)))
}

fn build_manifest(paths: &[PathBuf]) -> anyhow::Result<serde_json::Value> {
    let mut files = Vec::new();
    for p in paths {
        walk(p, &mut files)?;
    }
    let mut entries = serde_json::Map::new();
    for f in &files {
        entries.insert(f.to_string_lossy().into_owned(), serde_json::Value::String(sha256_file(f)?));
    }
    let toolchain = std::process::Command::new("rustc")
        .arg("--version")
        .output()
        .ok()
        .map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string())
        .unwrap_or_default();
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    Ok(serde_json::json!({
        "tool": format!("bench-report {}", env!("CARGO_PKG_VERSION")),
        "rustc": toolchain,
        "unix_time": now,
        "n_files": entries.len(),
        "sha256": entries,
    }))
}

// ---------- dashboard ----------

mod dashboard {
    use serde::Deserialize;
    use std::path::{Path, PathBuf};

    #[derive(Deserialize)]
    pub struct Config {
        pub title: String,
        #[serde(default)]
        pub subtitle: String,
        pub projects: Vec<Project>,
    }

    #[derive(Deserialize)]
    pub struct Project {
        pub name: String,
        pub family: String,
        pub dir: String,
        #[serde(default)]
        pub repo_url: String,
        #[serde(default)]
        pub note: String,
        #[serde(default)]
        pub sources: Vec<Source>,
    }

    /// Where a project's numbers come from. Each variant reads committed files only.
    #[derive(Deserialize)]
    #[serde(tag = "kind", rename_all = "snake_case")]
    pub enum Source {
        /// A block of the repo README between two sentinel comments, already rendered
        /// by that repo's own tool from its result files.
        ReadmeBlock { start: String, end: String, #[serde(default)] file: Option<String> },
        /// JSON files holding an `outcomes` array of "Success" / "Fail" / "Error".
        Outcomes { glob: String, #[serde(default)] heading: String },
        /// JSON files; one row per file, one column per JSON pointer.
        Fields { glob: String, columns: Vec<Column>, #[serde(default)] heading: String },
    }

    #[derive(Deserialize)]
    pub struct Column {
        pub label: String,
        pub pointer: String,
        #[serde(default)]
        pub percent: bool,
    }

    pub struct Provenance {
        pub commit: String,
        pub date: String,
        pub dirty: bool,
    }

    pub fn provenance(dir: &Path) -> Provenance {
        let run = |args: &[&str]| -> String {
            std::process::Command::new("git")
                .arg("-C")
                .arg(dir)
                .args(args)
                .output()
                .ok()
                .filter(|o| o.status.success())
                .map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string())
                .unwrap_or_default()
        };
        let commit = run(&["rev-parse", "--short", "HEAD"]);
        let date = run(&["log", "-1", "--format=%cd", "--date=short"]);
        let dirty = !run(&["status", "--porcelain", "--untracked-files=no"]).is_empty();
        Provenance { commit, date, dirty }
    }

    pub fn esc(s: &str) -> String {
        s.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace('"', "&quot;")
    }

    /// Inline markdown: code spans, links, bold. Everything else is escaped text.
    pub fn inline(s: &str) -> String {
        let mut out = String::new();
        let mut rest = s;
        while !rest.is_empty() {
            if let Some(i) = rest.find('`') {
                out.push_str(&inline_links(&rest[..i]));
                let after = &rest[i + 1..];
                if let Some(j) = after.find('`') {
                    out.push_str("<code>");
                    out.push_str(&esc(&after[..j]));
                    out.push_str("</code>");
                    rest = &after[j + 1..];
                } else {
                    out.push_str(&esc(&rest[i..]));
                    break;
                }
            } else {
                out.push_str(&inline_links(rest));
                break;
            }
        }
        out
    }

    fn inline_links(s: &str) -> String {
        // [text](url) and **bold**, applied to escaped text.
        let mut out = String::new();
        let mut rest = s;
        while let Some(i) = rest.find('[') {
            let Some(close) = rest[i..].find("](") else { break };
            let Some(end) = rest[i + close..].find(')') else { break };
            let text = &rest[i + 1..i + close];
            let url = &rest[i + close + 2..i + close + end];
            out.push_str(&bold(&esc(&rest[..i])));
            if url.starts_with("http") {
                out.push_str(&format!("<a href=\"{}\">{}</a>", esc(url), bold(&esc(text))));
            } else {
                out.push_str(&bold(&esc(text)));
            }
            rest = &rest[i + close + end + 1..];
        }
        out.push_str(&bold(&esc(rest)));
        out
    }

    fn bold(s: &str) -> String {
        let mut out = String::new();
        let mut parts = s.split("**");
        if let Some(first) = parts.next() {
            out.push_str(first);
        }
        let mut open = true;
        for p in parts {
            out.push_str(if open { "<strong>" } else { "</strong>" });
            out.push_str(p);
            open = !open;
        }
        if !open {
            out.push_str("</strong>");
        }
        out
    }

    /// Markdown subset to HTML: pipe tables, bullet lists, paragraphs, `##`/`###` headings.
    pub fn markdown(md: &str) -> String {
        let mut html = String::new();
        let lines: Vec<&str> = md.lines().collect();
        let mut i = 0;
        while i < lines.len() {
            let l = lines[i].trim_end();
            if l.trim().is_empty() {
                i += 1;
                continue;
            }
            if l.starts_with('|') {
                let mut rows: Vec<Vec<String>> = Vec::new();
                while i < lines.len() && lines[i].trim_start().starts_with('|') {
                    let cells: Vec<String> = lines[i].trim().trim_matches('|').split('|').map(|c| c.trim().to_string()).collect();
                    if !cells.iter().all(|c| c.chars().all(|ch| ch == '-' || ch == ':' || ch == ' ') && !c.is_empty()) {
                        rows.push(cells);
                    }
                    i += 1;
                }
                html.push_str("<div class=\"tbl\"><table>");
                for (r, cells) in rows.iter().enumerate() {
                    html.push_str("<tr>");
                    for c in cells {
                        let tag = if r == 0 { "th" } else { "td" };
                        html.push_str(&format!("<{tag}>{}</{tag}>", inline(c)));
                    }
                    html.push_str("</tr>");
                }
                html.push_str("</table></div>");
                continue;
            }
            if l.starts_with("- ") || l.starts_with("* ") {
                html.push_str("<ul>");
                while i < lines.len() && (lines[i].starts_with("- ") || lines[i].starts_with("* ")) {
                    html.push_str(&format!("<li>{}</li>", inline(&lines[i][2..])));
                    i += 1;
                }
                html.push_str("</ul>");
                continue;
            }
            if let Some(h) = l.strip_prefix("### ") {
                html.push_str(&format!("<h4>{}</h4>", inline(h)));
                i += 1;
                continue;
            }
            if let Some(h) = l.strip_prefix("## ") {
                html.push_str(&format!("<h4>{}</h4>", inline(h)));
                i += 1;
                continue;
            }
            let mut para = String::new();
            while i < lines.len() && !lines[i].trim().is_empty() && !lines[i].starts_with('|') && !lines[i].starts_with("- ") && !lines[i].starts_with('#') {
                if !para.is_empty() {
                    para.push(' ');
                }
                para.push_str(lines[i].trim());
                i += 1;
            }
            html.push_str(&format!("<p>{}</p>", inline(&para)));
        }
        html
    }

    pub fn readme_block(dir: &Path, file: Option<&str>, start: &str, end: &str) -> anyhow::Result<String> {
        let path = dir.join(file.unwrap_or("README.md"));
        let text = std::fs::read_to_string(&path)?;
        let s = text.find(start).ok_or_else(|| anyhow::anyhow!("{} has no `{start}`", path.display()))?;
        let e = text[s..].find(end).ok_or_else(|| anyhow::anyhow!("{} has no `{end}`", path.display()))? + s;
        Ok(markdown(&text[s + start.len()..e]))
    }

    fn glob_files(dir: &Path, pattern: &str) -> anyhow::Result<Vec<PathBuf>> {
        // Supports `<subdir>/<prefix>*<suffix>` with a single `*` in the final component.
        let (sub, pat) = match pattern.rsplit_once('/') {
            Some((a, b)) => (dir.join(a), b.to_string()),
            None => (dir.to_path_buf(), pattern.to_string()),
        };
        let (prefix, suffix) = pat.split_once('*').unwrap_or((pat.as_str(), ""));
        let mut out: Vec<PathBuf> = match std::fs::read_dir(&sub) {
            Ok(rd) => rd
                .filter_map(|e| e.ok().map(|e| e.path()))
                .filter(|p| {
                    p.is_file()
                        && p.file_name().and_then(|n| n.to_str()).is_some_and(|n| n.starts_with(prefix) && n.ends_with(suffix) && n.len() >= prefix.len() + suffix.len())
                })
                .collect(),
            Err(_) => Vec::new(),
        };
        out.sort();
        Ok(out)
    }

    pub fn outcomes(dir: &Path, pattern: &str, heading: &str) -> anyhow::Result<String> {
        let files = glob_files(dir, pattern)?;
        if files.is_empty() {
            return Ok(format!("<p class=\"muted\">No result files yet ({}).</p>", esc(pattern)));
        }
        let mut html = String::new();
        if !heading.is_empty() {
            html.push_str(&format!("<h4>{}</h4>", esc(heading)));
        }
        html.push_str("<div class=\"tbl\"><table><tr><th>result file</th><th class=\"n\">n</th><th class=\"n\">non-refusal</th><th class=\"n\">errors</th></tr>");
        for f in files {
            let v: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(&f)?)?;
            let Some(arr) = v.get("outcomes").and_then(|a| a.as_array()) else { continue };
            let n = arr.len();
            let succ = arr.iter().filter(|o| o.as_str() == Some("Success")).count();
            let err = arr.iter().filter(|o| o.as_str() == Some("Error")).count();
            let denom = n.saturating_sub(err);
            let rate = if denom > 0 { succ as f64 / denom as f64 } else { f64::NAN };
            html.push_str(&format!(
                "<tr><td>{}</td><td class=\"n\">{}</td><td class=\"n\">{:.1}%</td><td class=\"n\">{}</td></tr>",
                esc(f.file_stem().and_then(|s| s.to_str()).unwrap_or("?")),
                n,
                rate * 100.0,
                err
            ));
        }
        html.push_str("</table></div>");
        Ok(html)
    }

    fn pointer<'a>(v: &'a serde_json::Value, p: &str) -> Option<&'a serde_json::Value> {
        let mut cur = v;
        for k in p.trim_start_matches('/').split('/') {
            if k.is_empty() {
                continue;
            }
            cur = match cur {
                serde_json::Value::Object(m) => m.get(k)?,
                serde_json::Value::Array(a) => a.get(k.parse::<usize>().ok()?)?,
                _ => return None,
            };
        }
        Some(cur)
    }

    pub fn fields(dir: &Path, pattern: &str, cols: &[Column], heading: &str) -> anyhow::Result<String> {
        let files = glob_files(dir, pattern)?;
        if files.is_empty() {
            return Ok(format!("<p class=\"muted\">No result files yet ({}).</p>", esc(pattern)));
        }
        let mut html = String::new();
        if !heading.is_empty() {
            html.push_str(&format!("<h4>{}</h4>", esc(heading)));
        }
        html.push_str("<div class=\"tbl\"><table><tr><th>file</th>");
        for c in cols {
            html.push_str(&format!("<th>{}</th>", esc(&c.label)));
        }
        html.push_str("</tr>");
        for f in files {
            // Python-written files sometimes carry bare NaN / Infinity tokens, which are not JSON.
            // They are read as null (rendered "null"), never as a number.
            let text = std::fs::read_to_string(&f)?
                .replace(": NaN", ": null")
                .replace(": -Infinity", ": null")
                .replace(": Infinity", ": null");
            let v: serde_json::Value = serde_json::from_str(&text)?;
            html.push_str(&format!("<tr><td>{}</td>", esc(f.file_stem().and_then(|s| s.to_str()).unwrap_or("?"))));
            for c in cols {
                let cell = match pointer(&v, &c.pointer) {
                    None => "<span class=\"missing\">missing</span>".to_string(),
                    Some(serde_json::Value::Number(n)) => {
                        let x = n.as_f64().unwrap_or(f64::NAN);
                        if c.percent {
                            format!("{:.1}%", x * 100.0)
                        } else if x.fract() == 0.0 && x.abs() < 1e12 {
                            format!("{}", x as i64)
                        } else {
                            format!("{x:.3}")
                        }
                    }
                    Some(serde_json::Value::String(s)) => esc(s),
                    Some(serde_json::Value::Bool(b)) => b.to_string(),
                    Some(serde_json::Value::Null) => "null".into(),
                    Some(other) => esc(&other.to_string()),
                };
                html.push_str(&format!("<td>{cell}</td>"));
            }
            html.push_str("</tr>");
        }
        html.push_str("</table></div>");
        Ok(html)
    }

    pub fn newest_result(dir: &Path) -> (usize, String) {
        let mut n = 0usize;
        let mut newest: Option<std::time::SystemTime> = None;
        fn walk(p: &Path, n: &mut usize, newest: &mut Option<std::time::SystemTime>) {
            if let Ok(rd) = std::fs::read_dir(p) {
                for e in rd.flatten() {
                    let path = e.path();
                    if path.is_dir() {
                        walk(&path, n, newest);
                    } else if path.extension().and_then(|s| s.to_str()) == Some("json") {
                        *n += 1;
                        if let Ok(m) = e.metadata().and_then(|m| m.modified()) {
                            if newest.map_or(true, |x| m > x) {
                                *newest = Some(m);
                            }
                        }
                    }
                }
            }
        }
        walk(&dir.join("results"), &mut n, &mut newest);
        let when = newest
            .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
            .map(|d| fmt_utc(d.as_secs() as i64))
            .unwrap_or_else(|| "none".into());
        (n, when)
    }

    /// `YYYY-MM-DD HH:MM UTC` from unix seconds (civil-from-days, Howard Hinnant).
    pub fn fmt_utc(secs: i64) -> String {
        let days = secs.div_euclid(86400);
        let z = days + 719468;
        let era = z.div_euclid(146097);
        let doe = z - era * 146097;
        let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
        let y = yoe + era * 400;
        let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
        let mp = (5 * doy + 2) / 153;
        let d = doy - (153 * mp + 2) / 5 + 1;
        let m = if mp < 10 { mp + 3 } else { mp - 9 };
        let y = if m <= 2 { y + 1 } else { y };
        let rem = secs.rem_euclid(86400);
        format!("{y:04}-{m:02}-{d:02} {:02}:{:02} UTC", rem / 3600, (rem % 3600) / 60)
    }
}

fn render_dashboard(config: &PathBuf, base: &PathBuf, out: &PathBuf) -> anyhow::Result<()> {
    use dashboard::*;
    let cfg: Config = serde_json::from_str(&std::fs::read_to_string(config)?)?;
    let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH)?.as_secs();
    let mut families: Vec<String> = Vec::new();
    for p in &cfg.projects {
        if !families.contains(&p.family) {
            families.push(p.family.clone());
        }
    }
    let mut body = String::new();
    for fam in &families {
        body.push_str(&format!("<section><h2>{}</h2>", esc(fam)));
        for p in cfg.projects.iter().filter(|p| &p.family == fam) {
            let dir = base.join(&p.dir);
            let prov = provenance(&dir);
            let (n_results, newest) = newest_result(&dir);
            body.push_str("<article class=\"card\">");
            body.push_str(&format!(
                "<header><h3>{}</h3><div class=\"meta\">{}{} · {} result files, newest {}{}</div></header>",
                if p.repo_url.is_empty() { esc(&p.name) } else { format!("<a href=\"{}\">{}</a>", esc(&p.repo_url), esc(&p.name)) },
                if prov.commit.is_empty() { "no git".to_string() } else { format!("commit <code>{}</code> {}", esc(&prov.commit), esc(&prov.date)) },
                if prov.dirty { " <span class=\"warn\">uncommitted changes</span>" } else { "" },
                n_results,
                esc(&newest),
                if p.repo_url.is_empty() { String::new() } else { format!(" · <a href=\"{}/actions\">CI</a>", esc(&p.repo_url)) }
            ));
            if !p.note.is_empty() {
                body.push_str(&format!("<p class=\"note\">{}</p>", inline(&p.note)));
            }
            if p.sources.is_empty() {
                body.push_str("<p class=\"muted\">No results published yet.</p>");
            }
            for s in &p.sources {
                let html = match s {
                    Source::ReadmeBlock { start, end, file } => readme_block(&dir, file.as_deref(), start, end),
                    Source::Outcomes { glob, heading } => outcomes(&dir, glob, heading),
                    Source::Fields { glob, columns, heading } => fields(&dir, glob, columns, heading),
                };
                match html {
                    Ok(h) => body.push_str(&h),
                    Err(e) => body.push_str(&format!("<p class=\"missing\">source unavailable: {}</p>", esc(&e.to_string()))),
                }
            }
            body.push_str("</article>");
        }
        body.push_str("</section>");
    }
    let page = format!(
        r##"<title>{title}</title>
<style>
:root{{--bg:#f6f3ec;--fg:#141414;--muted:#6b6b6b;--rule:#d9d4ca;--card:#ffffff;--accent:#8a3f1b;--warn:#a06811;--bad:#a62a1f;color-scheme:light}}
@media (prefers-color-scheme: dark){{:root:not([data-theme="light"]){{--bg:#121212;--fg:#ededed;--muted:#a0a0a0;--rule:#2a2a2a;--card:#1a1a1a;--accent:#e38a5f;--warn:#e3a84a;--bad:#e6716b;color-scheme:dark}}}}
:root[data-theme="dark"]{{--bg:#121212;--fg:#ededed;--muted:#a0a0a0;--rule:#2a2a2a;--card:#1a1a1a;--accent:#e38a5f;--warn:#e3a84a;--bad:#e6716b;color-scheme:dark}}
*{{box-sizing:border-box}}body{{background:var(--bg);color:var(--fg);font-family:ui-sans-serif,system-ui,-apple-system,sans-serif;line-height:1.5;margin:0;padding-inline:16px;padding-block:1.5rem 3rem;font-size:15px}}
main{{max-width:64rem;margin:0 auto}}h1{{font-size:1.6rem;margin:0 0 .25rem;letter-spacing:-.01em}}.sub{{color:var(--muted);font-size:.9rem;margin:0 0 2rem}}
h2{{font-size:.75rem;letter-spacing:.1em;text-transform:uppercase;color:var(--muted);margin:2.25rem 0 .9rem;font-weight:600}}
.card{{background:var(--card);border:1px solid var(--rule);border-radius:6px;padding:.9rem 1rem;margin-bottom:.9rem;min-width:0}}
.card h3{{font-size:1.05rem;margin:0}}.card h4{{font-size:.8rem;letter-spacing:.06em;text-transform:uppercase;color:var(--muted);margin:.9rem 0 .4rem;font-weight:600}}
.meta{{font-size:.82rem;color:var(--muted);margin-top:.15rem}}.note{{font-size:.9rem;margin:.6rem 0 0;color:var(--fg)}}.muted{{color:var(--muted);font-size:.9rem}}
.warn{{color:var(--warn);font-weight:600}}.missing{{color:var(--bad);font-weight:600}}
.tbl{{overflow-x:auto;margin-top:.6rem}}table{{border-collapse:collapse;font-size:.86rem;font-variant-numeric:tabular-nums;min-width:100%}}
th,td{{padding:.35rem .6rem;text-align:left;border-bottom:1px solid var(--rule);vertical-align:top}}th{{font-size:.72rem;letter-spacing:.06em;text-transform:uppercase;color:var(--muted);font-weight:600}}
td.n,th.n{{text-align:right}}code{{font-family:ui-monospace,'SF Mono',Menlo,Consolas,monospace;font-size:.86em;color:var(--accent)}}a{{color:var(--accent);text-decoration:none}}a:hover{{text-decoration:underline}}
ul{{margin:.4rem 0;padding-left:1.2rem}}p{{margin:.4rem 0}}footer{{color:var(--muted);font-size:.8rem;font-style:italic;margin-top:2.5rem;padding-top:1rem;border-top:1px solid var(--rule)}}
</style>
<main>
<header><h1>{title}</h1><p class="sub">{subtitle} · rendered {now} by bench-report {ver}</p></header>
{body}
<footer>Every table above is read from a committed result file or from a README block that the repository's own renderer produced from committed results. Commit hashes are the state of each working tree at render time. Nothing here is typed by hand; re-render to refresh.</footer>
</main>"##,
        title = esc(&cfg.title),
        subtitle = esc(&cfg.subtitle),
        now = dashboard::fmt_utc(now as i64),
        ver = env!("CARGO_PKG_VERSION"),
        body = body,
    );
    std::fs::write(out, page)?;
    println!("wrote {} ({} projects, {} families)", out.display(), cfg.projects.len(), families.len());
    Ok(())
}

fn read_results(dir: &PathBuf) -> anyhow::Result<Vec<(String, serde_json::Value)>> {
    let mut entries: Vec<PathBuf> = std::fs::read_dir(dir)?
        .filter_map(|e| e.ok())
        .map(|e| e.path())
        .filter(|p| p.extension().and_then(|s| s.to_str()) == Some("json"))
        .collect();
    entries.sort();
    let mut out = Vec::new();
    for p in entries {
        let stem = p
            .file_stem()
            .and_then(|s| s.to_str())
            .unwrap_or("?")
            .to_string();
        let v: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(&p)?)?;
        out.push((stem, v));
    }
    Ok(out)
}

fn render_cell(v: &serde_json::Value) -> String {
    match v {
        serde_json::Value::Null => "null".into(),
        serde_json::Value::Bool(b) => b.to_string(),
        serde_json::Value::Number(n) => n.to_string(),
        serde_json::Value::String(s) => s.clone(),
        other => other.to_string(),
    }
}

fn render_table(
    results: &[(String, serde_json::Value)],
    fields: &[String],
) -> anyhow::Result<String> {
    let mut out = String::new();
    out.push('|');
    out.push_str(" file |");
    for f in fields {
        out.push(' ');
        out.push_str(f);
        out.push_str(" |");
    }
    out.push('\n');
    out.push('|');
    out.push_str("---|");
    for _ in fields {
        out.push_str("---|");
    }
    out.push('\n');
    for (stem, body) in results {
        out.push_str("| ");
        out.push_str(stem);
        out.push_str(" |");
        for f in fields {
            let v = body.get(f).ok_or_else(|| {
                anyhow::anyhow!(
                    "result `{}` is missing field `{}` — refuse to render a silent n/a",
                    stem,
                    f
                )
            })?;
            out.push(' ');
            out.push_str(&render_cell(v));
            out.push_str(" |");
        }
        out.push('\n');
    }
    Ok(out)
}

fn splice(readme: &PathBuf, table: &str) -> anyhow::Result<()> {
    const START: &str = "<!-- RESULTS:START -->";
    const END: &str = "<!-- RESULTS:END -->";
    let text = std::fs::read_to_string(readme)?;
    let start = text
        .find(START)
        .ok_or_else(|| anyhow::anyhow!("README is missing {START}"))?;
    let end = text
        .find(END)
        .ok_or_else(|| anyhow::anyhow!("README is missing {END}"))?;
    if end < start {
        anyhow::bail!("README has END before START");
    }
    let before = &text[..start + START.len()];
    let after = &text[end..];
    let mut spliced = String::with_capacity(text.len() + table.len());
    spliced.push_str(before);
    spliced.push('\n');
    spliced.push_str(table);
    spliced.push_str(after);
    std::fs::write(readme, spliced)?;
    Ok(())
}

mod coverage {
    pub struct Rng(pub u64);
    impl Rng {
        pub fn next(&mut self) -> u64 {
            self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
            let mut z = self.0;
            z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
            z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
            z ^ (z >> 31)
        }
        pub fn unif(&mut self) -> f64 {
            (self.next() >> 11) as f64 / (1u64 << 53) as f64
        }
        pub fn below(&mut self, n: usize) -> usize {
            (self.next() % n as u64) as usize
        }
    }

    pub const ITEMS: usize = 50;
    pub const REPEATS: usize = 10;
    pub const REPS: usize = 2000;
    pub const BOOT: usize = 200;
    pub const MU: f64 = 0.5;
    pub const Z975: f64 = 1.959964;

    /// Per-item count of positive verdicts out of REPEATS.
    pub fn draw_items(rng: &mut Rng, rho: f64) -> Vec<u32> {
        (0..ITEMS)
            .map(|_| {
                let z = rng.unif() < MU;
                (0..REPEATS)
                    .map(|_| {
                        let v = if rng.unif() < rho { z } else { rng.unif() < MU };
                        v as u32
                    })
                    .sum()
            })
            .collect()
    }

    pub fn naive_covers(counts: &[u32]) -> bool {
        let n = (counts.len() * REPEATS) as f64;
        let p = counts.iter().sum::<u32>() as f64 / n;
        let h = Z975 * (p * (1.0 - p) / n).sqrt();
        p - h <= MU && MU <= p + h
    }

    pub fn boot_covers(rng: &mut Rng, counts: &[u32]) -> bool {
        let n = counts.len();
        let mut means: Vec<f64> = (0..BOOT)
            .map(|_| {
                let s: u32 = (0..n).map(|_| counts[rng.below(n)]).sum();
                s as f64 / (n * REPEATS) as f64
            })
            .collect();
        means.sort_by(|a, b| a.partial_cmp(b).unwrap());
        let lo = means[(0.025 * BOOT as f64) as usize];
        let hi = means[(0.975 * BOOT as f64) as usize - 1];
        lo <= MU && MU <= hi
    }

    pub fn run(seed: u64, rho: f64) -> (f64, f64) {
        let mut rng = Rng(seed ^ (rho * 1000.0) as u64);
        let (mut a, mut b) = (0usize, 0usize);
        for _ in 0..REPS {
            let c = draw_items(&mut rng, rho);
            a += naive_covers(&c) as usize;
            b += boot_covers(&mut rng, &c) as usize;
        }
        (a as f64 / REPS as f64, b as f64 / REPS as f64)
    }
}

mod judgerepeatsmall {
    use super::coverage::{Rng, BOOT, MU, REPEATS, REPS};

    pub const ITEMS: [usize; 3] = [10, 20, 50];
    pub const RHOS: [f64; 2] = [0.0, 0.5];

    /// Two-sided 95% Student t quantile for n-1 degrees of freedom.
    pub fn t975(n: usize) -> f64 {
        match n {
            10 => 2.262157,
            20 => 2.093024,
            50 => 2.009575,
            _ => unreachable!(),
        }
    }

    pub fn draw(rng: &mut Rng, n: usize, rho: f64) -> Vec<u32> {
        (0..n)
            .map(|_| {
                let z = rng.unif() < MU;
                (0..REPEATS)
                    .map(|_| (if rng.unif() < rho { z } else { rng.unif() < MU }) as u32)
                    .sum()
            })
            .collect()
    }

    pub fn t_covers(counts: &[u32]) -> bool {
        let n = counts.len() as f64;
        let m: Vec<f64> = counts.iter().map(|&c| c as f64 / REPEATS as f64).collect();
        let mean = m.iter().sum::<f64>() / n;
        let var = m.iter().map(|x| (x - mean).powi(2)).sum::<f64>() / (n - 1.0);
        let h = t975(counts.len()) * (var / n).sqrt();
        mean - h <= MU && MU <= mean + h
    }

    pub fn boot_covers(rng: &mut Rng, counts: &[u32]) -> bool {
        let n = counts.len();
        let mut means: Vec<f64> = (0..BOOT)
            .map(|_| {
                let s: u32 = (0..n).map(|_| counts[rng.below(n)]).sum();
                s as f64 / (n * REPEATS) as f64
            })
            .collect();
        means.sort_by(|a, b| a.partial_cmp(b).unwrap());
        let lo = means[(0.025 * BOOT as f64) as usize];
        let hi = means[(0.975 * BOOT as f64) as usize - 1];
        lo <= MU && MU <= hi
    }

    /// (item-level t coverage, percentile bootstrap coverage).
    pub fn run(seed: u64, n: usize, rho: f64) -> (f64, f64) {
        let mut rng = Rng(seed ^ ((rho * 1000.0) as u64) ^ ((n as u64) << 20));
        let (mut a, mut b) = (0usize, 0usize);
        for _ in 0..REPS {
            let c = draw(&mut rng, n, rho);
            a += t_covers(&c) as usize;
            b += boot_covers(&mut rng, &c) as usize;
        }
        (a as f64 / REPS as f64, b as f64 / REPS as f64)
    }

    /// Effective independent ratings per item from the design effect 1+(m-1)rho.
    pub fn effective_ratings(rho: f64) -> f64 {
        REPEATS as f64 / (1.0 + (REPEATS as f64 - 1.0) * rho)
    }
}

mod driftstop {
    use super::coverage::{Rng, Z975};

    pub const RUNS: usize = 2000;
    pub const BASE: f64 = 0.5;
    pub const DRIFT_AT: usize = 100;
    pub const MIN_ITEMS: usize = 30;
    pub const MAX_ITEMS: usize = 2000;
    pub const HALF_WIDTH: f64 = 0.05;

    /// Returns (false_stop_rate, stopped_rate, mean_items_at_stop).
    pub fn run(seed: u64, step: f64) -> (f64, f64, f64) {
        let mut rng = Rng(seed ^ (step * 1000.0) as u64);
        let target = BASE + step;
        let (mut stopped, mut wrong, mut items) = (0usize, 0usize, 0usize);
        for _ in 0..RUNS {
            let mut hits = 0u32;
            for i in 1..=MAX_ITEMS {
                let acc = if i <= DRIFT_AT { BASE } else { target };
                hits += (rng.unif() < acc) as u32;
                if i < MIN_ITEMS {
                    continue;
                }
                let n = i as f64;
                let p = hits as f64 / n;
                let h = Z975 * (p * (1.0 - p) / n).sqrt();
                if h <= HALF_WIDTH {
                    stopped += 1;
                    items += i;
                    wrong += (target < p - h || target > p + h) as usize;
                    break;
                }
            }
        }
        let st = stopped.max(1) as f64;
        (wrong as f64 / RUNS as f64, stopped as f64 / RUNS as f64, items as f64 / st)
    }
}

mod passhat {
    use super::coverage::Rng;

    pub const REPS: usize = 2000;
    pub const TASKS: usize = 40;
    pub const TRIALS: usize = 8;
    pub const MEAN: f64 = 0.7;

    fn normal(rng: &mut Rng) -> f64 {
        let u = rng.unif().max(1e-300);
        (-2.0 * u.ln()).sqrt() * (std::f64::consts::TAU * rng.unif()).cos()
    }

    /// Marsaglia-Tsang gamma(shape, 1), shape > 0.
    fn gamma(rng: &mut Rng, shape: f64) -> f64 {
        if shape < 1.0 {
            return gamma(rng, shape + 1.0) * rng.unif().max(1e-300).powf(1.0 / shape);
        }
        let d = shape - 1.0 / 3.0;
        let c = 1.0 / (9.0 * d).sqrt();
        loop {
            let x = normal(rng);
            let v = (1.0 + c * x).powi(3);
            if v <= 0.0 {
                continue;
            }
            let u = rng.unif().max(1e-300);
            if u.ln() < 0.5 * x * x + d - d * v + d * v.ln() {
                return d * v;
            }
        }
    }

    pub fn beta(rng: &mut Rng, mean: f64, conc: f64) -> f64 {
        let a = gamma(rng, mean * conc);
        let b = gamma(rng, (1.0 - mean) * conc);
        a / (a + b)
    }

    /// tau-bench estimator: mean over tasks of C(c,k)/C(n,k).
    pub fn pass_hat_k(successes: &[usize], n: usize, k: usize) -> f64 {
        let mut tot = 0.0;
        for &c in successes {
            let mut r = 1.0;
            for j in 0..k {
                r *= if c > j { (c - j) as f64 / (n - j) as f64 } else { 0.0 };
            }
            tot += r;
        }
        tot / successes.len() as f64
    }

    /// Returns (mean pass^k, mean p^k from observed pool mean, mean gap).
    pub fn run(seed: u64, conc: f64, k: usize) -> (f64, f64, f64) {
        let mut rng = Rng(seed ^ (conc * 1000.0) as u64);
        let (mut ph, mut pk, mut gap) = (0.0, 0.0, 0.0);
        for _ in 0..REPS {
            let mut cs = Vec::with_capacity(TASKS);
            for _ in 0..TASKS {
                let q = beta(&mut rng, MEAN, conc);
                cs.push((0..TRIALS).filter(|_| rng.unif() < q).count());
            }
            let p = cs.iter().sum::<usize>() as f64 / (TASKS * TRIALS) as f64;
            let h = pass_hat_k(&cs, TRIALS, k);
            ph += h;
            pk += p.powi(k as i32);
            gap += h - p.powi(k as i32);
        }
        let r = REPS as f64;
        (ph / r, pk / r, gap / r)
    }
}

mod passratesmall {
    use super::coverage::{Rng, BOOT, REPS, Z975};
    pub const ITEMS: [usize; 3] = [10, 20, 50];
    pub const RATES: [f64; 3] = [0.5, 0.8, 0.9];

    /// CDF of Beta(k+1, n-k+1) at x: P(Binomial(n+1, x) >= k+1).
    fn beta_cdf(k: usize, n: usize, x: f64) -> f64 {
        let m = n + 1;
        let mut term = (1.0 - x).powi(m as i32);
        let mut cum = 0.0;
        for j in 0..=m {
            if j > k { cum += term; }
            if j < m { term *= (m - j) as f64 / (j + 1) as f64 * x / (1.0 - x); }
        }
        cum
    }

    fn beta_quantile(k: usize, n: usize, q: f64) -> f64 {
        let (mut lo, mut hi) = (1e-9, 1.0 - 1e-9);
        for _ in 0..60 {
            let mid = 0.5 * (lo + hi);
            if beta_cdf(k, n, mid) < q { lo = mid } else { hi = mid }
        }
        0.5 * (lo + hi)
    }

    pub fn beta_interval(k: usize, n: usize) -> (f64, f64) {
        (beta_quantile(k, n, 0.025), beta_quantile(k, n, 0.975))
    }

    pub fn wilson_interval(k: usize, n: usize) -> (f64, f64) {
        let (kf, nf) = (k as f64, n as f64);
        let p = kf / nf;
        let z2 = Z975 * Z975;
        let centre = p + z2 / (2.0 * nf);
        let half = Z975 * (p * (1.0 - p) / nf + z2 / (4.0 * nf * nf)).sqrt();
        ((centre - half) / (1.0 + z2 / nf), (centre + half) / (1.0 + z2 / nf))
    }

    pub fn bootstrap_interval(rng: &mut Rng, k: usize, n: usize) -> (f64, f64) {
        let mut means: Vec<f64> = (0..BOOT)
            .map(|_| (0..n).filter(|_| rng.below(n) < k).count() as f64 / n as f64)
            .collect();
        means.sort_by(|a, b| a.partial_cmp(b).unwrap());
        (means[(0.025 * BOOT as f64) as usize], means[(0.975 * BOOT as f64) as usize - 1])
    }

    /// (coverage, mean width) for [beta, wilson, bootstrap].
    pub fn run(seed: u64, n: usize, p: f64) -> [(f64, f64); 3] {
        let mut rng = Rng(seed ^ ((n as u64) << 32) ^ p.to_bits());
        let mut cov = [0usize; 3];
        let mut wid = [0.0f64; 3];
        for _ in 0..REPS {
            let k = (0..n).filter(|_| rng.unif() < p).count();
            let ivs = [beta_interval(k, n), wilson_interval(k, n), bootstrap_interval(&mut rng, k, n)];
            for (i, (lo, hi)) in ivs.iter().enumerate() {
                if *lo <= p && p <= *hi { cov[i] += 1; }
                wid[i] += hi - lo;
            }
        }
        let r = REPS as f64;
        [0, 1, 2].map(|i| (cov[i] as f64 / r, wid[i] / r))
    }
}

mod flipsizing {
    use super::coverage::{Rng, Z975};
    pub const DRAWS: usize = 2000;
    pub const STEP: usize = 100;
    pub const MAX_PAIRS: usize = 12000;
    pub const POWER: f64 = 0.8;

    pub fn wilson_lo(k: usize, n: usize) -> f64 {
        let (k, n) = (k as f64, n as f64);
        let p = k / n;
        let z2 = Z975 * Z975;
        let centre = p + z2 / (2.0 * n);
        let half = Z975 * (p * (1.0 - p) / n + z2 / (4.0 * n * n)).sqrt();
        (centre - half) / (1.0 + z2 / n)
    }

    pub fn wald_lo(k: usize, n: usize) -> f64 {
        let p = k as f64 / n as f64;
        p - Z975 * (p * (1.0 - p) / n as f64).sqrt()
    }

    /// Power of both intervals at n pairs: share of draws whose lower bound is above zero.
    pub fn power(rng: &mut Rng, rate: f64, n: usize) -> (f64, f64) {
        let (mut w, mut d) = (0usize, 0usize);
        for _ in 0..DRAWS {
            let k = (0..n).filter(|_| rng.unif() < rate).count();
            if k > 0 {
                if wilson_lo(k, n) > 0.0 { w += 1; }
                if wald_lo(k, n) > 0.0 { d += 1; }
            }
        }
        (w as f64 / DRAWS as f64, d as f64 / DRAWS as f64)
    }

    /// Smallest grid n with power >= 0.8 for (wilson, wald); None if not reached by MAX_PAIRS.
    pub fn run(seed: u64, rate: f64) -> (Option<usize>, Option<usize>) {
        let mut rng = Rng(seed ^ rate.to_bits());
        let (mut wl, mut wd) = (None, None);
        let mut n = STEP;
        while n <= MAX_PAIRS && wd.is_none() {
            let (pw, pd) = power(&mut rng, rate, n);
            if wl.is_none() && pw >= POWER { wl = Some(n); }
            if pd >= POWER { wd = Some(n); }
            n += STEP;
        }
        (wl, wd)
    }
}

mod judgetop1 {
    use super::coverage::Rng;

    pub const CANDS: usize = 10;
    pub const MAX_REPEATS: usize = 15;
    pub const REPS: usize = 4000;
    pub const RHOS: [f64; 3] = [0.0, 0.5, 0.75];

    /// True pass rate of candidate `c`: evenly spaced 0.30..0.70.
    pub fn pass_rate(c: usize) -> f64 {
        0.30 + 0.40 * c as f64 / (CANDS - 1) as f64
    }

    /// Share of replications where the highest mean verdict (ties broken
    /// uniformly) belongs to the truly best candidate, for repeats 1..=MAX_REPEATS.
    pub fn run(seed: u64, rho: f64) -> Vec<f64> {
        let mut rng = Rng(seed ^ rho.to_bits());
        let mut hits = vec![0u32; MAX_REPEATS];
        for _ in 0..REPS {
            let z: Vec<bool> = (0..CANDS).map(|c| rng.unif() < pass_rate(c)).collect();
            let mut sums = [0u32; CANDS];
            for (r, h) in hits.iter_mut().enumerate() {
                let _ = r;
                for c in 0..CANDS {
                    let v = if rng.unif() < rho { z[c] } else { rng.unif() < pass_rate(c) };
                    sums[c] += v as u32;
                }
                let top = *sums.iter().max().unwrap();
                let tied: Vec<usize> = (0..CANDS).filter(|&c| sums[c] == top).collect();
                if tied[rng.below(tied.len())] == CANDS - 1 {
                    *h += 1;
                }
            }
        }
        hits.iter().map(|&h| h as f64 / REPS as f64).collect()
    }
}

mod auditalloc {
    use super::coverage::Rng;

    pub const PROMPTS: usize = 200;
    pub const CANDS: usize = 4;
    pub const AUDIT: usize = 40;
    pub const REPS: usize = 4000;
    pub const NOISE: f64 = 0.3;
    pub const FLOOR: f64 = 0.1;

    fn normal(rng: &mut Rng) -> f64 {
        let u = rng.unif().max(1e-300);
        (-2.0 * u.ln()).sqrt() * (std::f64::consts::TAU * rng.unif()).cos()
    }

    /// Returns the RMSE of the corrected selected-success rate against the
    /// realised rate, as (uniform, enriched).
    pub fn run(seed: u64) -> (f64, f64) {
        let mut rng = Rng(seed ^ 0xA0D1_7A11);
        let (mut su, mut se) = (0.0, 0.0);
        for _ in 0..REPS {
            let mut y = Vec::with_capacity(PROMPTS);
            let mut yhat = Vec::with_capacity(PROMPTS);
            let mut w = Vec::with_capacity(PROMPTS);
            for _ in 0..PROMPTS {
                let mut sc: Vec<(f64, f64)> = (0..CANDS)
                    .map(|_| {
                        let s = (rng.unif() + rng.unif()) / 2.0;
                        (s + NOISE * normal(&mut rng), s)
                    })
                    .collect();
                sc.sort_by(|a, b| b.0.partial_cmp(&a.0).unwrap());
                let margin = sc[0].0 - sc[1].0;
                y.push(if rng.unif() < sc[0].1 { 1.0 } else { 0.0 });
                yhat.push(sc[0].0.clamp(0.0, 1.0));
                w.push((1.0 - margin).max(FLOOR));
            }
            let truth = y.iter().sum::<f64>() / PROMPTS as f64;
            let base = yhat.iter().sum::<f64>() / PROMPTS as f64;
            let wsum: f64 = w.iter().sum();
            let est = |rng: &mut Rng, probs: &[f64]| -> f64 {
                let mut tot = 0.0;
                for _ in 0..AUDIT {
                    let mut u = rng.unif();
                    let mut i = PROMPTS - 1;
                    for (j, p) in probs.iter().enumerate() {
                        if u < *p {
                            i = j;
                            break;
                        }
                        u -= p;
                    }
                    tot += (y[i] - yhat[i]) / probs[i];
                }
                base + tot / (AUDIT * PROMPTS) as f64
            };
            let uni = vec![1.0 / PROMPTS as f64; PROMPTS];
            let enr: Vec<f64> = w.iter().map(|x| x / wsum).collect();
            let eu = est(&mut rng, &uni) - truth;
            let ee = est(&mut rng, &enr) - truth;
            su += eu * eu;
            se += ee * ee;
        }
        ((su / REPS as f64).sqrt(), (se / REPS as f64).sqrt())
    }
}

mod swapdetect {
    use super::coverage::Rng;

    pub const REPS: usize = 3000;
    pub const Q: f64 = 0.95;
    pub const THRESHOLD: f64 = 0.15;
    pub const PAIRS: [usize; 3] = [50, 100, 400];
    pub const BIASES: [f64; 2] = [0.0, 0.10];

    /// One judged pair, shown in both orders. Each verdict is forced to the
    /// first-shown answer with probability `bias`; otherwise it picks the
    /// truly better answer with probability Q. Returns true when the two
    /// verdicts disagree about which answer won.
    fn inconsistent(rng: &mut Rng, bias: f64, q: f64) -> bool {
        let mut verdict = |better_first: bool| -> bool {
            // returns true if the better answer is picked
            if rng.unif() < bias { better_first } else { rng.unif() < q }
        };
        verdict(true) != verdict(false)
    }

    /// Share of replications whose inconsistent-pair share exceeds THRESHOLD.
    pub fn run(seed: u64, bias: f64, pairs: usize) -> f64 {
        run_acc(seed, bias, pairs, Q)
    }

    pub const ACCURACIES: [f64; 6] = [0.60, 0.70, 0.80, 0.90, 0.95, 0.99];

    /// As `run`, with the judge's base accuracy `q` given.
    pub fn run_acc(seed: u64, bias: f64, pairs: usize, q: f64) -> f64 {
        let mut rng = Rng(seed ^ 0x5A9D_D37Eu64 ^ (bias * 1000.0) as u64 ^ (pairs as u64) << 20);
        let mut flagged = 0usize;
        for _ in 0..REPS {
            let inc = (0..pairs).filter(|_| inconsistent(&mut rng, bias, q)).count();
            if inc as f64 / pairs as f64 > THRESHOLD {
                flagged += 1;
            }
        }
        flagged as f64 / REPS as f64
    }
}

mod flippower {
    use super::coverage::Rng;

    pub const REPS: usize = 2000;
    pub const PAIRS: [usize; 4] = [200, 500, 1000, 2000];
    pub const FLIP: f64 = 0.02;
    pub const REVERSE: f64 = 0.005;
    pub const ALPHA: f64 = 0.05;

    /// Two-sided exact McNemar p-value from discordant counts b and c.
    pub fn p_value(b: usize, c: usize) -> f64 {
        let m = b + c;
        if m == 0 { return 1.0; }
        let k = b.min(c);
        let mut pmf = 0.5f64.powi(m as i32);
        let mut cdf = pmf;
        for i in 0..k {
            pmf *= (m - i) as f64 / (i + 1) as f64;
            cdf += pmf;
        }
        (2.0 * cdf).min(1.0)
    }

    /// Share of replications with p < ALPHA at `pairs` pairs.
    pub fn run(seed: u64, pairs: usize, flip: f64, reverse: f64) -> f64 {
        let mut rng = Rng(seed ^ 0xF11B_0EE5u64 ^ (pairs as u64) << 20 ^ ((flip * 1000.0) as u64) << 8 ^ ((reverse * 1000.0) as u64) << 40);
        let mut hits = 0usize;
        for _ in 0..REPS {
            let (mut b, mut c) = (0usize, 0usize);
            for _ in 0..pairs {
                let u = rng.unif();
                if u < flip { b += 1 } else if u < flip + reverse { c += 1 }
            }
            if p_value(b, c) < ALPHA { hits += 1; }
        }
        hits as f64 / REPS as f64
    }
}

mod pipelinecov {
    use super::coverage::Rng;

    pub const REPS: usize = 4000;
    pub const PIPELINES: usize = 5;
    pub const SD: f64 = 0.05;
    pub const MU: f64 = 0.5;
    pub const ITEMS: [usize; 7] = [50, 100, 200, 400, 800, 1600, 3200];
    /// Two-sided 95% t critical value, 4 degrees of freedom.
    pub const T975_DF4: f64 = 2.776445;
    const Z975: f64 = 1.959964;

    fn normal(rng: &mut Rng) -> f64 {
        let u = rng.unif().max(1e-300);
        (-2.0 * u.ln()).sqrt() * (std::f64::consts::TAU * rng.unif()).cos()
    }

    /// Coverage of MU by (single-pipeline Wald, 5-pipeline t) at n items.
    pub fn run(seed: u64, n: usize) -> (f64, f64) {
        let mut rng = Rng(seed ^ (n as u64).wrapping_mul(0x9E37_79B9));
        let (mut single, mut multi) = (0usize, 0usize);
        for _ in 0..REPS {
            let mut means = [0.0f64; PIPELINES];
            for m in means.iter_mut() {
                let p = (MU + SD * normal(&mut rng)).clamp(0.0, 1.0);
                let c = (0..n).filter(|_| rng.unif() < p).count();
                *m = c as f64 / n as f64;
            }
            let ph = means[0];
            let hw = Z975 * (ph * (1.0 - ph) / n as f64).sqrt();
            if (ph - MU).abs() <= hw {
                single += 1;
            }
            let avg = means.iter().sum::<f64>() / PIPELINES as f64;
            let var = means.iter().map(|x| (x - avg).powi(2)).sum::<f64>() / (PIPELINES - 1) as f64;
            let hw5 = T975_DF4 * (var / PIPELINES as f64).sqrt();
            if (avg - MU).abs() <= hw5 {
                multi += 1;
            }
        }
        (single as f64 / REPS as f64, multi as f64 / REPS as f64)
    }
}

mod passhatattempts {
    use super::coverage::Rng;
    use super::passhat::{beta, pass_hat_k, MEAN, TASKS};

    pub const REPS: usize = 2000;
    pub const CONC: f64 = 2.0;
    pub const K: usize = 4;
    pub const ATTEMPTS: [usize; 4] = [4, 8, 16, 32];

    /// Returns (bias, rmse) of the pass^k estimate against the pool's true
    /// mean of q^k, with `n` attempts per task.
    pub fn run(seed: u64, n: usize) -> (f64, f64) {
        let mut rng = Rng(seed ^ (n as u64).wrapping_mul(0x9E37_79B9));
        let (mut sum, mut sq) = (0.0, 0.0);
        for _ in 0..REPS {
            let mut cs = Vec::with_capacity(TASKS);
            let mut truth = 0.0;
            for _ in 0..TASKS {
                let q = beta(&mut rng, MEAN, CONC);
                truth += q.powi(K as i32);
                cs.push((0..n).filter(|_| rng.unif() < q).count());
            }
            let e = pass_hat_k(&cs, n, K) - truth / TASKS as f64;
            sum += e;
            sq += e * e;
        }
        let r = REPS as f64;
        (sum / r, (sq / r).sqrt())
    }
}

mod singlerun {
    use super::coverage::Rng;
    use super::passhat::beta;

    pub const REPS: usize = 4000;
    pub const MEAN: f64 = 0.6;
    pub const CONC: f64 = 2.0;
    pub const GAIN: f64 = 0.02;
    pub const TASKS: [usize; 4] = [100, 500, 1000, 5000];

    /// Fraction of replications in which system A's single-run accuracy
    /// exceeds system B's by at least GAIN; both systems share each task's
    /// success probability and have identical true accuracy.
    pub fn false_win_rate(seed: u64, n: usize, reps: usize) -> f64 {
        let mut rng = Rng(seed ^ (n as u64).wrapping_mul(0x9E37_79B9));
        let mut wins = 0usize;
        for _ in 0..reps {
            let (mut a, mut b) = (0i64, 0i64);
            for _ in 0..n {
                let q = beta(&mut rng, MEAN, CONC);
                a += (rng.unif() < q) as i64;
                b += (rng.unif() < q) as i64;
            }
            if (a - b) as f64 / n as f64 >= GAIN - 1e-12 {
                wins += 1;
            }
        }
        wins as f64 / reps as f64
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        #[test]
        fn deterministic_and_in_unit_interval() {
            let r = false_win_rate(7, 100, 50);
            assert_eq!(r, false_win_rate(7, 100, 50));
            assert!((0.0..=1.0).contains(&r));
        }

        #[test]
        fn larger_task_count_lowers_false_wins() {
            assert!(false_win_rate(7, 5000, 200) < false_win_rate(7, 100, 200));
        }
    }
}

mod winnerset {
    use super::coverage::Rng;

    pub const MODELS: usize = 10;
    pub const REPS: usize = 1000;
    pub const BOOT: usize = 200;
    pub const RHO: f64 = 0.5;
    pub const ITEMS: [usize; 3] = [200, 1000, 4000];

    fn acc(m: usize) -> f64 {
        0.60 + 0.01 * m as f64
    }

    /// One bitmask per item: bit m set when model m is correct. With
    /// probability RHO an item is "shared" (all models read one uniform, so
    /// outcomes are comonotone); otherwise each model draws independently.
    /// Pairwise outcome correlation is close to RHO for near-equal accuracies.
    fn draw(rng: &mut Rng, n: usize) -> Vec<u16> {
        (0..n)
            .map(|_| {
                let shared = rng.unif() < RHO;
                let u = rng.unif();
                let mut mask = 0u16;
                for m in 0..MODELS {
                    let v = if shared { u } else { rng.unif() };
                    if v < acc(m) {
                        mask |= 1 << m;
                    }
                }
                mask
            })
            .collect()
    }

    fn counts(items: &[u16]) -> [i64; MODELS] {
        let mut c = [0i64; MODELS];
        for &x in items {
            for m in 0..MODELS {
                c[m] += ((x >> m) & 1) as i64;
            }
        }
        c
    }

    /// Winner-set membership for one draw. Critical value c is the 95%
    /// quantile over bootstrap resamples of the largest centred pairwise
    /// accuracy difference; model m is in the set when no model beats it by
    /// more than c.
    pub fn winner_set(rng: &mut Rng, items: &[u16]) -> [bool; MODELS] {
        let n = items.len();
        let base = counts(items);
        let mut maxes = Vec::with_capacity(BOOT);
        for _ in 0..BOOT {
            let mut c = [0i64; MODELS];
            for _ in 0..n {
                let x = items[rng.below(n)];
                for m in 0..MODELS {
                    c[m] += ((x >> m) & 1) as i64;
                }
            }
            let mut mx = f64::MIN;
            for j in 0..MODELS {
                for m in 0..MODELS {
                    if j != m {
                        let d = ((c[j] - c[m]) - (base[j] - base[m])) as f64 / n as f64;
                        if d > mx {
                            mx = d;
                        }
                    }
                }
            }
            maxes.push(mx);
        }
        maxes.sort_by(|a, b| a.partial_cmp(b).unwrap());
        let crit = maxes[((BOOT as f64 * 0.95).ceil() as usize - 1).min(BOOT - 1)];
        let mut set = [false; MODELS];
        for m in 0..MODELS {
            let worst = (0..MODELS).filter(|&j| j != m).map(|j| (base[j] - base[m]) as f64 / n as f64).fold(f64::MIN, f64::max);
            set[m] = worst <= crit + 1e-12;
        }
        set
    }

    /// (mean set size, fraction of replications containing the true best).
    pub fn run(seed: u64, n: usize, reps: usize) -> (f64, f64) {
        let mut rng = Rng(seed ^ (n as u64).wrapping_mul(0x9E37_79B9));
        let (mut size, mut hit) = (0usize, 0usize);
        for _ in 0..reps {
            let items = draw(&mut rng, n);
            let set = winner_set(&mut rng, &items);
            size += set.iter().filter(|&&b| b).count();
            if set[MODELS - 1] {
                hit += 1;
            }
        }
        (size as f64 / reps as f64, hit as f64 / reps as f64)
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        #[test]
        fn deterministic_and_shrinks_with_items() {
            assert_eq!(run(7, 200, 10), run(7, 200, 10));
            assert!(run(7, 4000, 10).0 < run(7, 200, 10).0);
        }

        #[test]
        fn set_is_never_empty_and_pairwise_correlation_is_near_rho() {
            let mut rng = Rng(3);
            let items = draw(&mut rng, 20000);
            let set = winner_set(&mut rng, &items);
            assert!(set.iter().any(|&b| b));
            let c = counts(&items);
            let (mut sa, mut sb, mut sab) = (0f64, 0f64, 0f64);
            for &x in &items {
                let (a, b) = (((x >> 4) & 1) as f64, ((x >> 5) & 1) as f64);
                sa += a; sb += b; sab += a * b;
            }
            let n = items.len() as f64;
            let (pa, pb) = (sa / n, sb / n);
            let phi = (sab / n - pa * pb) / (pa * (1.0 - pa) * pb * (1.0 - pb)).sqrt();
            assert!((phi - RHO).abs() < 0.05, "phi {phi}");
            assert!(c[9] > c[0]);
        }
    }
}

mod servingflip {
    use super::coverage::Rng;

    pub const REPS: usize = 4000;
    pub const ACC: f64 = 0.6;
    pub const DISC: f64 = 0.10;
    pub const GAIN: f64 = 0.02;
    pub const ITEMS: [usize; 3] = [100, 500, 5000];

    /// Exact two-sided McNemar p-value from discordant counts (b, c).
    pub fn mcnemar_exact_p(b: usize, c: usize) -> f64 {
        let n = b + c;
        if n == 0 {
            return 1.0;
        }
        let mut lf = vec![0.0f64; n + 1];
        for i in 1..=n {
            lf[i] = lf[i - 1] + (i as f64).ln();
        }
        let k = b.min(c);
        let mut tail = 0.0;
        for i in 0..=k {
            tail += (lf[n] - lf[i] - lf[n - i] - n as f64 * std::f64::consts::LN_2).exp();
        }
        (2.0 * tail).min(1.0)
    }

    /// (false gain rate, McNemar flag rate): one model whose accuracy is ACC
    /// under both configs; each item is discordant with probability DISC and
    /// the direction of a discordant item is a fair coin.
    pub fn run(seed: u64, n: usize, reps: usize) -> (f64, f64) {
        let mut rng = Rng(seed ^ (n as u64).wrapping_mul(0x9E37_79B9));
        let (mut gains, mut flags) = (0usize, 0usize);
        for _ in 0..reps {
            let (mut b, mut c) = (0usize, 0usize);
            for _ in 0..n {
                if rng.unif() < DISC {
                    if rng.unif() < 0.5 { b += 1 } else { c += 1 }
                }
            }
            if (b as f64 - c as f64) / n as f64 >= GAIN - 1e-12 {
                gains += 1;
            }
            if mcnemar_exact_p(b, c) < 0.05 {
                flags += 1;
            }
        }
        (gains as f64 / reps as f64, flags as f64 / reps as f64)
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        #[test]
        fn mcnemar_known_values() {
            assert_eq!(mcnemar_exact_p(0, 0), 1.0);
            assert!((mcnemar_exact_p(5, 5) - 1.0).abs() < 1e-12);
            // 0 vs 8: 2 * 0.5^8
            assert!((mcnemar_exact_p(0, 8) - 2.0 / 256.0).abs() < 1e-12);
        }

        #[test]
        fn deterministic_and_shrinks_with_items() {
            assert_eq!(run(7, 100, 50), run(7, 100, 50));
            assert!(run(7, 5000, 200).0 < run(7, 100, 200).0);
        }
    }
}

mod passatk {
    use super::coverage::Rng;
    use super::passhat::beta;

    pub const REPS: usize = 4000;
    pub const TASKS: usize = 100;
    pub const MEAN: f64 = 0.3;
    pub const CONC: f64 = 2.0;
    pub const NS: [usize; 4] = [5, 10, 20, 40];
    pub const KS: [usize; 3] = [1, 2, 5];

    /// Chen et al. unbiased pass@k for one task: 1 - C(n-c,k)/C(n,k).
    pub fn unbiased(c: usize, n: usize, k: usize) -> f64 {
        if n - c < k {
            return 1.0;
        }
        let mut r = 1.0;
        for j in 0..k {
            r *= (n - c - j) as f64 / (n - j) as f64;
        }
        1.0 - r
    }

    pub fn plugin(c: usize, n: usize, k: usize) -> f64 {
        1.0 - (1.0 - c as f64 / n as f64).powi(k as i32)
    }

    /// Returns (mean bias plug-in, mean bias unbiased) over REPS pools; the
    /// truth is the pool mean of 1-(1-q)^k over the drawn per-task rates.
    pub fn run(seed: u64, n: usize, k: usize) -> (f64, f64) {
        let mut rng = Rng(seed ^ (n as u64).wrapping_mul(0x9E37_79B9) ^ (k as u64).wrapping_mul(0x85EB_CA6B));
        let (mut bp, mut bu) = (0.0, 0.0);
        for _ in 0..REPS {
            let (mut truth, mut p, mut u) = (0.0, 0.0, 0.0);
            for _ in 0..TASKS {
                let q = beta(&mut rng, MEAN, CONC);
                truth += 1.0 - (1.0 - q).powi(k as i32);
                let c = (0..n).filter(|_| rng.unif() < q).count();
                p += plugin(c, n, k);
                u += unbiased(c, n, k);
            }
            bp += (p - truth) / TASKS as f64;
            bu += (u - truth) / TASKS as f64;
        }
        (bp / REPS as f64, bu / REPS as f64)
    }
}

mod ppilabels {
    use super::coverage::Rng;
    use super::passratesmall::wilson_interval;

    pub const REPS: usize = 4000;
    pub const ITEMS: usize = 2000;
    pub const PREV: f64 = 0.5;
    pub const SENS: f64 = 0.9;
    pub const SPEC: f64 = 0.8;
    pub const LABELS: [usize; 3] = [30, 60, 120];
    const Z: f64 = 1.96;

    /// Returns (ppi coverage, wilson coverage, mean ppi half-width, mean wilson half-width).
    pub fn run(seed: u64, n: usize) -> (f64, f64, f64, f64) {
        let mut rng = Rng(seed ^ (n as u64).wrapping_mul(0x9E37_79B9));
        let (mut cp, mut cw, mut hp, mut hw) = (0usize, 0usize, 0.0, 0.0);
        for _ in 0..REPS {
            let mut fsum = 0.0;
            let mut fsq = 0.0;
            let (mut ysum, mut rs, mut rsq) = (0usize, 0.0, 0.0);
            for i in 0..ITEMS {
                let y = rng.unif() < PREV;
                let f = if y { rng.unif() < SENS } else { rng.unif() >= SPEC };
                let fv = f as u8 as f64;
                fsum += fv;
                fsq += fv * fv;
                if i < n {
                    let r = y as u8 as f64 - fv;
                    ysum += y as usize;
                    rs += r;
                    rsq += r * r;
                }
            }
            let nn = ITEMS as f64;
            let nl = n as f64;
            let fmean = fsum / nn;
            let fvar = (fsq - nn * fmean * fmean) / (nn - 1.0);
            let rmean = rs / nl;
            let rvar = (rsq - nl * rmean * rmean) / (nl - 1.0);
            let est = fmean + rmean;
            let half = Z * (fvar / nn + rvar / nl).sqrt();
            if (est - PREV).abs() <= half {
                cp += 1;
            }
            hp += half;
            let (lo, hi) = wilson_interval(ysum, n);
            if lo <= PREV && PREV <= hi {
                cw += 1;
            }
            hw += (hi - lo) / 2.0;
        }
        let r = REPS as f64;
        (cp as f64 / r, cw as f64 / r, hp / r, hw / r)
    }
}

mod rungateflip {
    use super::coverage::Rng;
    use super::passhat::{beta, MEAN};

    pub const REPS: usize = 2000;
    pub const TASKS: usize = 100;
    pub const CONC: f64 = 2.0;
    pub const MARGIN: f64 = 0.02;
    pub const KS: [usize; 6] = [1, 2, 4, 9, 12, 16];

    /// One whole-agent run: every task attempted once; returns the pass rate.
    fn run_score(rng: &mut Rng, qs: &[f64]) -> f64 {
        qs.iter().filter(|&&q| rng.unif() < q).count() as f64 / qs.len() as f64
    }

    fn avg_score(rng: &mut Rng, qs: &[f64], k: usize) -> f64 {
        (0..k).map(|_| run_score(rng, qs)).sum::<f64>() / k as f64
    }

    /// Share of pools where two independent k-run averages disagree on the
    /// gate "average >= pool mean - MARGIN".
    pub fn run(seed: u64, k: usize) -> f64 {
        let mut rng = Rng(seed ^ (k as u64).wrapping_mul(0x5851_F42D) ^ 0x6A7E);
        let mut flips = 0usize;
        for _ in 0..REPS {
            let qs: Vec<f64> = (0..TASKS).map(|_| beta(&mut rng, MEAN, CONC)).collect();
            let thr = qs.iter().sum::<f64>() / TASKS as f64 - MARGIN;
            let a = avg_score(&mut rng, &qs, k) >= thr;
            let b = avg_score(&mut rng, &qs, k) >= thr;
            if a != b {
                flips += 1;
            }
        }
        flips as f64 / REPS as f64
    }

    #[cfg(test)]
    mod tests {
    #[test]
    fn winner_curse_deterministic_and_positive() {
        let a = crate::winnercurse::run(7, 5, 100);
        assert_eq!(a, crate::winnercurse::run(7, 5, 100));
        assert!(a.0 > 0.0);
        assert!((0.0..=1.0).contains(&a.1));
    }

    #[test]
    fn jury_vote_deterministic_and_shared_error_caps_accuracy() {
        let a = crate::juryvote::accuracy(7, 0.0);
        assert_eq!(a, crate::juryvote::accuracy(7, 0.0));
        assert!(a.last().unwrap().1 > a[0].1);
        let n0 = crate::juryvote::min_n(&a);
        assert!(n0 > 0);
        let b = crate::juryvote::accuracy(7, 0.3);
        let n3 = crate::juryvote::min_n(&b);
        assert!(n3 == 0 || n3 > n0);
    }

        use super::*;

        #[test]
        fn deterministic_and_bounded() {
            assert_eq!(run(7, 2), run(7, 2));
            assert!((0.0..=1.0).contains(&run(7, 1)));
        }

        #[test]
        fn more_runs_flip_less() {
            assert!(run(7, 1) > run(7, 16));
        }
    }
}

mod passhatwidth {
    use super::coverage::Rng;
    use super::passhat::{beta, pass_hat_k, MEAN};

    pub const REPS: usize = 300;
    pub const BOOT: usize = 200;
    pub const CONC: f64 = 2.0;
    pub const TRIALS: usize = 8;
    pub const WORSE_MEAN: f64 = 0.65;
    pub const TASKS: [usize; 5] = [20, 50, 100, 200, 500];
    pub const KS: [usize; 3] = [4, 1, 8];

    /// Closed-form E[q^k] for q ~ Beta(mean m, concentration CONC).
    pub fn true_pass(m: f64, k: usize) -> f64 {
        let (a, ab) = (m * CONC, CONC);
        (0..k).map(|j| (a + j as f64) / (ab + j as f64)).product()
    }

    fn counts(rng: &mut Rng, mean: f64, tasks: usize) -> Vec<usize> {
        (0..tasks)
            .map(|_| {
                let q = beta(rng, mean, CONC);
                (0..TRIALS).filter(|_| rng.unif() < q).count()
            })
            .collect()
    }

    /// Returns (mean 95% bootstrap interval width, share of draws where the
    /// worse model's pass^k estimate is at least the better model's).
    pub fn run(seed: u64, tasks: usize, k: usize) -> (f64, f64) {
        let mut rng = Rng(seed ^ (tasks as u64).wrapping_mul(0x9E37_79B9) ^ (k as u64).wrapping_mul(0x85EB_CA6B));
        let (mut width, mut mis) = (0.0, 0usize);
        for _ in 0..REPS {
            let cs = counts(&mut rng, MEAN, tasks);
            let mut v = Vec::with_capacity(BOOT);
            for _ in 0..BOOT {
                let rs: Vec<usize> = (0..tasks).map(|_| cs[(rng.unif() * tasks as f64) as usize % tasks]).collect();
                v.push(pass_hat_k(&rs, TRIALS, k));
            }
            v.sort_by(|a, b| a.partial_cmp(b).unwrap());
            width += v[(BOOT as f64 * 0.975) as usize - 1] - v[(BOOT as f64 * 0.025) as usize];
            let better = pass_hat_k(&cs, TRIALS, k);
            let worse = pass_hat_k(&counts(&mut rng, WORSE_MEAN, tasks), TRIALS, k);
            if worse >= better {
                mis += 1;
            }
        }
        (width / REPS as f64, mis as f64 / REPS as f64)
    }
}

mod passhatcorr {
    use super::coverage::Rng;
    use super::passhat::{pass_hat_k, TASKS, TRIALS};

    pub const REPS: usize = 2000;
    pub const P: f64 = 0.7;
    pub const KS: usize = 8;
    pub const RHOS: [f64; 4] = [0.0, 0.25, 0.5, 0.75];

    /// Mean over replications of (pass^k estimate - p^k from the pool's
    /// observed mean) for k = 1..=KS. Each task draws a latent bit with
    /// probability P; each attempt copies it with probability rho and is a
    /// fresh draw with probability P otherwise.
    pub fn run(seed: u64, rho: f64) -> Vec<f64> {
        let mut rng = Rng(seed ^ 0xC0DE_C0DE ^ (rho * 1000.0) as u64);
        let mut gap = vec![0.0; KS];
        for _ in 0..REPS {
            let cs: Vec<usize> = (0..TASKS)
                .map(|_| {
                    let z = rng.unif() < P;
                    (0..TRIALS).filter(|_| if rng.unif() < rho { z } else { rng.unif() < P }).count()
                })
                .collect();
            let pbar = cs.iter().sum::<usize>() as f64 / (TASKS * TRIALS) as f64;
            for k in 1..=KS {
                gap[k - 1] += pass_hat_k(&cs, TRIALS, k) - pbar.powi(k as i32);
            }
        }
        gap.iter().map(|x| x / REPS as f64).collect()
    }
}

mod passhatci {
    use super::coverage::Rng;
    use super::passhat::{beta, pass_hat_k, MEAN, TASKS, TRIALS};

    pub const REPS: usize = 2000;
    pub const BOOT: usize = 200;
    pub const CONC: f64 = 2.0;
    pub const KS: [usize; 3] = [1, 4, 8];

    fn interval(mut v: Vec<f64>) -> (f64, f64) {
        v.sort_by(|a, b| a.partial_cmp(b).unwrap());
        (v[(v.len() as f64 * 0.025) as usize], v[(v.len() as f64 * 0.975) as usize - 1])
    }

    /// Returns (run-level coverage, task-cluster coverage) per k in KS.
    pub fn run(seed: u64) -> (Vec<f64>, Vec<f64>) {
        let mut rng = Rng(seed ^ 0xC1C1_5EED);
        let (mut run_hit, mut task_hit) = (vec![0usize; KS.len()], vec![0usize; KS.len()]);
        for _ in 0..REPS {
            let mut qs = Vec::with_capacity(TASKS);
            // outcomes[t][j]: attempt round j of task t
            let mut outcomes = Vec::with_capacity(TASKS);
            for _ in 0..TASKS {
                let q = beta(&mut rng, MEAN, CONC);
                qs.push(q);
                outcomes.push((0..TRIALS).map(|_| rng.unif() < q).collect::<Vec<bool>>());
            }
            let mut run_est = vec![Vec::with_capacity(BOOT); KS.len()];
            let mut task_est = vec![Vec::with_capacity(BOOT); KS.len()];
            for _ in 0..BOOT {
                let rounds: Vec<usize> = (0..TRIALS).map(|_| rng.below(TRIALS)).collect();
                let cs: Vec<usize> = outcomes.iter().map(|o| rounds.iter().filter(|&&j| o[j]).count()).collect();
                let cs2: Vec<usize> = (0..TASKS)
                    .map(|_| {
                        let t = rng.below(TASKS);
                        outcomes[t].iter().filter(|&&x| x).count()
                    })
                    .collect();
                for (i, &k) in KS.iter().enumerate() {
                    run_est[i].push(pass_hat_k(&cs, TRIALS, k));
                    task_est[i].push(pass_hat_k(&cs2, TRIALS, k));
                }
            }
            for (i, &k) in KS.iter().enumerate() {
                let truth = qs.iter().map(|q| q.powi(k as i32)).sum::<f64>() / TASKS as f64;
                let (lo, hi) = interval(std::mem::take(&mut run_est[i]));
                if lo <= truth && truth <= hi {
                    run_hit[i] += 1;
                }
                let (lo, hi) = interval(std::mem::take(&mut task_est[i]));
                if lo <= truth && truth <= hi {
                    task_hit[i] += 1;
                }
            }
        }
        let r = REPS as f64;
        (run_hit.iter().map(|&x| x as f64 / r).collect(), task_hit.iter().map(|&x| x as f64 / r).collect())
    }
}

mod passhatfew {
    use super::coverage::Rng;
    use super::passhat::{beta, pass_hat_k, MEAN, TRIALS};

    pub const REPS: usize = 2000;
    pub const BOOT: usize = 200;
    pub const CONC: f64 = 2.0;
    pub const K: usize = 4;
    pub const TASK_COUNTS: [usize; 3] = [5, 10, 20];

    fn interval(mut v: Vec<f64>) -> (f64, f64) {
        v.sort_by(|a, b| a.partial_cmp(b).unwrap());
        (v[(v.len() as f64 * 0.025) as usize], v[(v.len() as f64 * 0.975) as usize - 1])
    }

    /// Returns (run-level coverage, task-cluster coverage) of pass^K per
    /// entry of TASK_COUNTS.
    pub fn run(seed: u64) -> (Vec<f64>, Vec<f64>) {
        let mut rng = Rng(seed ^ 0xFE_7A5C);
        let (mut run_hit, mut task_hit) = (vec![0usize; TASK_COUNTS.len()], vec![0usize; TASK_COUNTS.len()]);
        for (i, &tasks) in TASK_COUNTS.iter().enumerate() {
            for _ in 0..REPS {
                let qs: Vec<f64> = (0..tasks).map(|_| beta(&mut rng, MEAN, CONC)).collect();
                let outcomes: Vec<Vec<bool>> =
                    qs.iter().map(|&q| (0..TRIALS).map(|_| rng.unif() < q).collect()).collect();
                let (mut run_est, mut task_est) = (Vec::with_capacity(BOOT), Vec::with_capacity(BOOT));
                for _ in 0..BOOT {
                    let rounds: Vec<usize> = (0..TRIALS).map(|_| rng.below(TRIALS)).collect();
                    let cs: Vec<usize> =
                        outcomes.iter().map(|o| rounds.iter().filter(|&&j| o[j]).count()).collect();
                    let cs2: Vec<usize> = (0..tasks)
                        .map(|_| outcomes[rng.below(tasks)].iter().filter(|&&x| x).count())
                        .collect();
                    run_est.push(pass_hat_k(&cs, TRIALS, K));
                    task_est.push(pass_hat_k(&cs2, TRIALS, K));
                }
                let truth = qs.iter().map(|q| q.powi(K as i32)).sum::<f64>() / tasks as f64;
                let (lo, hi) = interval(run_est);
                if lo <= truth && truth <= hi {
                    run_hit[i] += 1;
                }
                let (lo, hi) = interval(task_est);
                if lo <= truth && truth <= hi {
                    task_hit[i] += 1;
                }
            }
        }
        let r = REPS as f64;
        (run_hit.iter().map(|&x| x as f64 / r).collect(), task_hit.iter().map(|&x| x as f64 / r).collect())
    }
}

mod overlaprule {
    use super::coverage::Rng;
    use super::passhat::{beta, MEAN, TASKS};

    pub const REPS: usize = 2000;
    pub const BOOT: usize = 200;
    pub const CONC: f64 = 2.0;
    pub const TRIALS: [usize; 4] = [3, 5, 10, 20];

    /// ln(i!) for i in 0..=n.
    fn ln_fact(n: usize) -> Vec<f64> {
        let mut v = vec![0.0; n + 1];
        for i in 1..=n {
            v[i] = v[i - 1] + (i as f64).ln();
        }
        v
    }

    /// P(Beta(a, b) <= x) for integer a, b >= 1, as P(Bin(a+b-1, x) >= a).
    fn beta_cdf(lf: &[f64], a: usize, b: usize, x: f64) -> f64 {
        let n = a + b - 1;
        let (lx, l1x) = (x.ln(), (1.0 - x).ln());
        (a..=n)
            .map(|j| (lf[n] - lf[j] - lf[n - j] + j as f64 * lx + (n - j) as f64 * l1x).exp())
            .sum::<f64>()
            .min(1.0)
    }

    /// Quantile of Beta(a, b) by bisection.
    pub fn beta_quantile(lf: &[f64], a: usize, b: usize, q: f64) -> f64 {
        let (mut lo, mut hi) = (1e-9, 1.0 - 1e-9);
        for _ in 0..30 {
            let mid = 0.5 * (lo + hi);
            if beta_cdf(lf, a, b, mid) < q {
                lo = mid;
            } else {
                hi = mid;
            }
        }
        0.5 * (lo + hi)
    }

    fn pooled_interval(lf: &[f64], s: usize, n: usize) -> (f64, f64) {
        (beta_quantile(lf, 1 + s, 1 + n - s, 0.025), beta_quantile(lf, 1 + s, 1 + n - s, 0.975))
    }

    fn boot_interval(rng: &mut Rng, counts: &[usize], t: usize) -> (f64, f64) {
        let n = counts.len();
        let mut means: Vec<f64> = (0..BOOT)
            .map(|_| (0..n).map(|_| counts[rng.below(n)]).sum::<usize>() as f64 / (n * t) as f64)
            .collect();
        means.sort_by(|a, b| a.partial_cmp(b).unwrap());
        (means[(0.025 * BOOT as f64) as usize], means[(0.975 * BOOT as f64) as usize - 1])
    }

    pub fn separated(a: (f64, f64), b: (f64, f64)) -> bool {
        a.1 < b.0 || b.1 < a.0
    }

    fn system(rng: &mut Rng, t: usize) -> Vec<usize> {
        (0..TASKS)
            .map(|_| {
                let q = beta(rng, MEAN, CONC);
                (0..t).filter(|_| rng.unif() < q).count()
            })
            .collect()
    }

    /// Returns (pooled Beta false-separation rate, clustered bootstrap rate).
    pub fn run(seed: u64, t: usize) -> (f64, f64) {
        let mut rng = Rng(seed ^ 0x0E21_A9F0 ^ ((t as u64) << 32));
        let lf = ln_fact(TASKS * t + 2);
        let (mut p, mut b) = (0usize, 0usize);
        for _ in 0..REPS {
            let (x, y) = (system(&mut rng, t), system(&mut rng, t));
            let n = TASKS * t;
            let (sx, sy) = (x.iter().sum::<usize>(), y.iter().sum::<usize>());
            p += separated(pooled_interval(&lf, sx, n), pooled_interval(&lf, sy, n)) as usize;
            b += separated(boot_interval(&mut rng, &x, t), boot_interval(&mut rng, &y, t)) as usize;
        }
        (p as f64 / REPS as f64, b as f64 / REPS as f64)
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        #[test]
        fn beta_quantile_matches_known_values() {
            let lf = ln_fact(10);
            // Beta(1,1) is uniform; Beta(2,1) has cdf x^2.
            assert!((beta_quantile(&lf, 1, 1, 0.3) - 0.3).abs() < 1e-6);
            assert!((beta_quantile(&lf, 2, 1, 0.25) - 0.5).abs() < 1e-6);
        }

        #[test]
        fn separated_requires_disjoint_intervals() {
            assert!(separated((0.1, 0.2), (0.3, 0.4)));
            assert!(!separated((0.1, 0.35), (0.3, 0.4)));
        }

        #[test]
        fn run_is_deterministic_and_pooled_is_the_wider_error() {
            assert_eq!(run(7, 3), run(7, 3));
            let (p, b) = run(7, 3);
            assert!(p > b);
        }
    }
}

mod passhatfloor {
    use super::coverage::Rng;
    use super::passhat::{pass_hat_k, TASKS, TRIALS};

    pub const REPS: usize = 2000;
    pub const P: f64 = 0.4;
    pub const KS: usize = 8;
    pub const MARGIN: f64 = 0.10;

    /// Returns (constant, stochastic) mean pass^k for k = 1..=KS. The constant
    /// responder passes all trials of a task with probability P and none
    /// otherwise; the stochastic one passes each trial with probability P.
    pub fn run(seed: u64) -> (Vec<f64>, Vec<f64>) {
        let mut rng = Rng(seed ^ 0xF100_F100);
        let (mut con, mut sto) = (vec![0.0; KS], vec![0.0; KS]);
        for _ in 0..REPS {
            let cc: Vec<usize> = (0..TASKS).map(|_| if rng.unif() < P { TRIALS } else { 0 }).collect();
            let sc: Vec<usize> = (0..TASKS).map(|_| (0..TRIALS).filter(|_| rng.unif() < P).count()).collect();
            for k in 1..=KS {
                con[k - 1] += pass_hat_k(&cc, TRIALS, k);
                sto[k - 1] += pass_hat_k(&sc, TRIALS, k);
            }
        }
        let r = REPS as f64;
        (con.iter().map(|x| x / r).collect(), sto.iter().map(|x| x / r).collect())
    }

    /// Smallest k (1-based) whose constant-minus-stochastic gap exceeds MARGIN.
    pub fn first_separation(con: &[f64], sto: &[f64]) -> Option<usize> {
        (0..con.len()).find(|&i| con[i] - sto[i] > MARGIN).map(|i| i + 1)
    }
}

mod majvote {
    use super::coverage::Rng;

    pub const ITEMS: usize = 2000;
    pub const REF: usize = 51;
    pub const BOOT: usize = 200;
    pub const THRESH: f64 = 0.95;
    pub const MAX_N: usize = 31;
    pub const FLIPS: [(&str, f64); 3] = [("0_05", 0.05), ("0_2", 0.2), ("0_4", 0.4)];

    pub struct Out {
        pub trials: Option<usize>,
        pub agree: f64,
        pub ci_lo: f64,
        pub ci_hi: f64,
    }

    /// Per-item agreement flags (majority of first n trials equals the
    /// majority of REF trials) for every odd n up to MAX_N.
    fn flags(rng: &mut Rng, flip: f64) -> Vec<Vec<bool>> {
        (0..ITEMS)
            .map(|_| {
                let t: Vec<bool> = (0..REF).map(|_| rng.unif() < flip).collect();
                let refv = t.iter().filter(|&&x| x).count() * 2 > REF;
                (1..=MAX_N)
                    .step_by(2)
                    .map(|n| (t[..n].iter().filter(|&&x| x).count() * 2 > n) == refv)
                    .collect()
            })
            .collect()
    }

    pub fn run(seed: u64, flip: f64) -> Out {
        let mut rng = Rng(seed ^ (flip * 1000.0) as u64);
        let f = flags(&mut rng, flip);
        let cols = f[0].len();
        let share = |c: usize| f.iter().filter(|r| r[c]).count() as f64 / ITEMS as f64;
        let col = (0..cols).find(|&c| share(c) >= THRESH).unwrap_or(cols - 1);
        let found = share(col) >= THRESH;
        let mut b: Vec<f64> = (0..BOOT)
            .map(|_| (0..ITEMS).filter(|_| f[rng.below(ITEMS)][col]).count() as f64 / ITEMS as f64)
            .collect();
        b.sort_by(|x, y| x.partial_cmp(y).unwrap());
        Out {
            trials: found.then_some(2 * col + 1),
            agree: share(col),
            ci_lo: b[(BOOT as f64 * 0.025) as usize],
            ci_hi: b[(BOOT as f64 * 0.975) as usize],
        }
    }
}

mod juryvote {
    use crate::coverage::Rng;

    pub const REPS: usize = 20000;
    pub const ACC: f64 = 0.7;
    pub const TARGET: f64 = 0.9;
    pub const RHOS: [(&str, f64); 3] = [("0", 0.0), ("0_1", 0.1), ("0_3", 0.3)];

    /// Majority accuracy by odd jury size 1..=31 at shared-error rho.
    pub fn accuracy(seed: u64, rho: f64) -> Vec<(usize, f64)> {
        let mut rng = Rng(seed ^ (rho * 1000.0) as u64);
        let mut hits = [0usize; 16];
        for _ in 0..REPS {
            let shared = rng.unif() < rho;
            let common = rng.unif() < ACC;
            let v: Vec<bool> = (0..31)
                .map(|_| if shared { common } else { rng.unif() < ACC })
                .collect();
            for (i, n) in (1..=31).step_by(2).enumerate() {
                if v[..n].iter().filter(|&&x| x).count() * 2 > n {
                    hits[i] += 1;
                }
            }
        }
        (1..=31)
            .step_by(2)
            .enumerate()
            .map(|(i, n)| (n, hits[i] as f64 / REPS as f64))
            .collect()
    }

    /// Smallest odd size reaching TARGET, 0 when none does.
    pub fn min_n(acc: &[(usize, f64)]) -> usize {
        acc.iter().find(|(_, a)| *a >= TARGET).map_or(0, |(n, _)| *n)
    }
}

mod winnercurse {
    use crate::coverage::Rng;

    pub const REPS: usize = 4000;
    pub const NS: [usize; 4] = [2, 5, 10, 20];
    pub const ITEMS: [usize; 3] = [100, 200, 1000];

    /// (mean winner observed-minus-true bias, share of replications where the
    /// winner is the true best). Ties go to the lowest index.
    pub fn run(seed: u64, n_models: usize, items: usize) -> (f64, f64) {
        let mut rng = Rng(seed ^ ((n_models as u64) << 20) ^ ((items as u64) << 32));
        let mut bias = 0.0;
        let mut best = 0usize;
        for _ in 0..REPS {
            let mut top = (0usize, 0.0f64, 0.0f64);
            for m in 0..n_models {
                let p = 0.60 + 0.01 * m as f64;
                let hits = (0..items).filter(|_| rng.unif() < p).count();
                let obs = hits as f64 / items as f64;
                if m == 0 || obs > top.1 {
                    top = (m, obs, p);
                }
            }
            bias += top.1 - top.2;
            if top.0 == n_models - 1 {
                best += 1;
            }
        }
        (bias / REPS as f64, best as f64 / REPS as f64)
    }
}

mod pairedn {
    use super::coverage::Rng;
    pub const RHOS: [(&str, f64); 3] = [("0", 0.0), ("0_3", 0.3), ("0_6", 0.6)];
    pub const REPS: usize = 2000;
    pub const STEP: usize = 50;
    pub const MAX_N: usize = 20000;
    pub const PA: f64 = 0.60;
    pub const PB: f64 = 0.57;
    pub const POWER: f64 = 0.8;
    const Z975: f64 = 1.959964;

    /// Rejection counts (unpaired, paired) over REPS draws at n items.
    pub fn power(seed: u64, rho: f64, n: usize) -> (f64, f64) {
        let mut rng = Rng(seed ^ (n as u64).wrapping_mul(0x9E37_79B9) ^ rho.to_bits());
        let p11 = PA * PB + rho * (PA * (1.0 - PA) * PB * (1.0 - PB)).sqrt();
        let (c11, c10, c01) = (p11, p11 + (PA - p11), p11 + (PA - p11) + (PB - p11));
        let (mut ru, mut rp) = (0usize, 0usize);
        for _ in 0..REPS {
            let (mut a, mut b, mut bc, mut cb) = (0u32, 0u32, 0u32, 0u32);
            for _ in 0..n {
                let u = rng.unif();
                if u < c11 { a += 1; b += 1; }
                else if u < c10 { a += 1; bc += 1; }
                else if u < c01 { b += 1; cb += 1; }
            }
            let nf = n as f64;
            let (pa, pb) = (a as f64 / nf, b as f64 / nf);
            let pool = (pa + pb) / 2.0;
            let se = (2.0 * pool * (1.0 - pool) / nf).sqrt();
            if se > 0.0 && ((pa - pb) / se).abs() > Z975 { ru += 1; }
            let d = (bc + cb) as f64;
            if d > 0.0 && ((bc as f64 - cb as f64) / d.sqrt()).abs() > Z975 { rp += 1; }
        }
        (ru as f64 / REPS as f64, rp as f64 / REPS as f64)
    }

    /// Smallest grid n reaching POWER for (unpaired, paired); MAX_N if never.
    pub fn min_n(seed: u64, rho: f64) -> (usize, usize) {
        let (mut nu, mut np) = (None, None);
        let mut n = STEP;
        while n <= MAX_N && (nu.is_none() || np.is_none()) {
            let (pu, pp) = power(seed, rho, n);
            if nu.is_none() && pu >= POWER { nu = Some(n); }
            if np.is_none() && pp >= POWER { np = Some(n); }
            n += STEP;
        }
        (nu.unwrap_or(MAX_N), np.unwrap_or(MAX_N))
    }
}

mod pairsfwer {
    use crate::coverage::Rng;

    pub const REPS: usize = 2000;
    pub const ITEMS: usize = 200;
    pub const ACC: f64 = 0.7;
    pub const ALPHA: f64 = 0.05;
    pub const MS: [usize; 3] = [4, 8, 16];

    /// Complementary error function, Abramowitz-Stegun 7.1.26 (abs error < 1.5e-7).
    fn erfc(x: f64) -> f64 {
        let t = 1.0 / (1.0 + 0.3275911 * x);
        let poly = t * (0.254829592 + t * (-0.284496736 + t * (1.421413741 + t * (-1.453152027 + t * 1.061405429))));
        poly * (-x * x).exp()
    }

    /// Two-sided p-value of the McNemar z test on discordant counts b, c.
    pub fn mcnemar_p(b: usize, c: usize) -> f64 {
        if b + c == 0 {
            return 1.0;
        }
        let z = (b as f64 - c as f64).abs() / ((b + c) as f64).sqrt();
        erfc(z / std::f64::consts::SQRT_2)
    }

    /// True if Holm's step-down procedure rejects at least one hypothesis.
    pub fn holm_rejects_any(p: &mut [f64], alpha: f64) -> bool {
        p.sort_by(|a, b| a.partial_cmp(b).unwrap());
        let m = p.len();
        p.first().map_or(false, |&p0| p0 <= alpha / m as f64)
    }

    /// (uncorrected, Holm) shares of replications with at least one false separation.
    pub fn run(seed: u64, models: usize) -> (f64, f64) {
        let mut rng = Rng(seed ^ ((models as u64) << 20) ^ 0xFE11);
        let (mut unc, mut holm) = (0usize, 0usize);
        for _ in 0..REPS {
            let hits: Vec<Vec<bool>> = (0..models)
                .map(|_| (0..ITEMS).map(|_| rng.unif() < ACC).collect())
                .collect();
            let mut ps = Vec::with_capacity(models * (models - 1) / 2);
            for i in 0..models {
                for j in i + 1..models {
                    let (mut b, mut c) = (0, 0);
                    for k in 0..ITEMS {
                        match (hits[i][k], hits[j][k]) {
                            (true, false) => b += 1,
                            (false, true) => c += 1,
                            _ => {}
                        }
                    }
                    ps.push(mcnemar_p(b, c));
                }
            }
            if ps.iter().any(|&p| p < ALPHA) {
                unc += 1;
            }
            if holm_rejects_any(&mut ps, ALPHA) {
                holm += 1;
            }
        }
        (unc as f64 / REPS as f64, holm as f64 / REPS as f64)
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        #[test]
        fn p_values_and_holm() {
            assert!((mcnemar_p(30, 10) - 0.00157).abs() < 1e-3);
            assert_eq!(mcnemar_p(0, 0), 1.0);
            assert!(holm_rejects_any(&mut [0.01, 0.9], 0.05));
            assert!(!holm_rejects_any(&mut [0.03, 0.9], 0.05));
        }

        #[test]
        fn deterministic_and_grows_with_models() {
            let a = run(7, 4);
            assert_eq!(a, run(7, 4));
            assert!(a.1 <= a.0);
            assert!(run(7, 8).0 > a.0);
        }
    }
}

mod top1items {
    use crate::coverage::Rng;

    pub const REPS: usize = 2000;
    pub const BOOT: usize = 200;
    pub const MODELS: usize = 8;
    pub const ITEMS: [usize; 3] = [50, 200, 1000];

    fn normal(rng: &mut Rng) -> f64 {
        let u = rng.unif().max(1e-12);
        let v = rng.unif();
        (-2.0 * u.ln()).sqrt() * (2.0 * std::f64::consts::PI * v).cos()
    }

    /// (share of replications where the observed top model is the true best,
    /// mean bootstrap rank-1 probability of the observed top model). Ties go
    /// to the lowest index; the true best is the highest index.
    pub fn run(seed: u64, items: usize) -> (f64, f64) {
        let mut rng = Rng(seed ^ ((items as u64) << 24) ^ 0x70D1);
        let (mut correct, mut prob) = (0usize, 0.0);
        let n = items as f64;
        for _ in 0..REPS {
            let mut obs = [0.0f64; MODELS];
            for (m, o) in obs.iter_mut().enumerate() {
                let p = 0.60 + 0.01 * m as f64;
                *o = (0..items).filter(|_| rng.unif() < p).count() as f64 / n;
            }
            let mut top = 0;
            for m in 1..MODELS {
                if obs[m] > obs[top] {
                    top = m;
                }
            }
            if top == MODELS - 1 {
                correct += 1;
            }
            let mut wins = 0usize;
            for _ in 0..BOOT {
                let mut best = (0usize, f64::MIN);
                for (m, o) in obs.iter().enumerate() {
                    let sd = (o * (1.0 - o) / n).sqrt();
                    let b = o + sd * normal(&mut rng);
                    if b > best.1 {
                        best = (m, b);
                    }
                }
                if best.0 == top {
                    wins += 1;
                }
            }
            prob += wins as f64 / BOOT as f64;
        }
        (correct as f64 / REPS as f64, prob / REPS as f64)
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        #[test]
        fn deterministic_and_improves_with_items() {
            let a = run(7, 50);
            assert_eq!(a, run(7, 50));
            assert!((0.0..=1.0).contains(&a.0) && (0.0..=1.0).contains(&a.1));
            assert!(run(7, 1000).0 > a.0);
        }
    }
}

mod rogangladen {
    use crate::coverage::Rng;

    pub const REPS: usize = 2000;
    pub const N: usize = 500;
    pub const SE: f64 = 0.9;
    pub const SP: f64 = 0.8;
    pub const PREVS: [(&str, f64); 4] = [("0.02", 0.02), ("0.05", 0.05), ("0.2", 0.2), ("0.5", 0.5)];
    pub const CALS: [usize; 3] = [50, 100, 500];

    pub struct Cell {
        pub raw_cov: f64,
        pub cor_cov: f64,
        pub raw_bias: f64,
        pub cor_bias: f64,
        pub out_of_range: f64,
    }

    fn binom(rng: &mut Rng, n: usize, p: f64) -> usize {
        (0..n).filter(|_| rng.unif() < p).count()
    }

    pub fn run(seed: u64, prev: f64, n_cal: usize) -> Cell {
        let mut rng = Rng(seed ^ (prev * 1000.0) as u64 ^ ((n_cal as u64) << 20));
        let (mut rc, mut cc, mut rb, mut cb, mut oor) = (0usize, 0usize, 0.0, 0.0, 0usize);
        let nf = N as f64;
        let m = n_cal as f64;
        for _ in 0..REPS {
            let pos = binom(&mut rng, N, prev);
            let flagged = binom(&mut rng, pos, SE) + binom(&mut rng, N - pos, 1.0 - SP);
            let se_h = binom(&mut rng, n_cal, SE) as f64 / m;
            let sp_h = binom(&mut rng, n_cal, SP) as f64 / m;
            let r = flagged as f64 / nf;
            let rv = (r * (1.0 - r) / nf).sqrt();
            if (r - 1.96 * rv..=r + 1.96 * rv).contains(&prev) {
                rc += 1;
            }
            rb += r - prev;
            let j = se_h + sp_h - 1.0;
            let raw_est = (r + sp_h - 1.0) / j;
            if !(0.0..=1.0).contains(&raw_est) {
                oor += 1;
            }
            let est = raw_est.clamp(0.0, 1.0);
            let var = (r * (1.0 - r) / nf
                + est * est * se_h * (1.0 - se_h) / m
                + (1.0 - est) * (1.0 - est) * sp_h * (1.0 - sp_h) / m)
                / (j * j);
            let h = 1.96 * var.sqrt();
            let (lo, hi) = ((est - h).max(0.0), (est + h).min(1.0));
            if lo <= prev && prev <= hi {
                cc += 1;
            }
            cb += est - prev;
        }
        let f = REPS as f64;
        Cell {
            raw_cov: rc as f64 / f,
            cor_cov: cc as f64 / f,
            raw_bias: rb / f,
            cor_bias: cb / f,
            out_of_range: oor as f64 / f,
        }
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        #[test]
        fn deterministic_and_bounded() {
            let a = run(7, 0.2, 100);
            let b = run(7, 0.2, 100);
            assert_eq!(a.cor_cov, b.cor_cov);
            assert!((0.0..=1.0).contains(&a.out_of_range));
        }

        #[test]
        fn raw_rate_is_biased_and_correction_is_not() {
            let c = run(7, 0.05, 500);
            assert!(c.raw_bias > 0.1);
            assert!(c.cor_bias.abs() < 0.03);
            assert!(c.raw_cov < c.cor_cov);
        }
    }
}

fn main() -> anyhow::Result<()> {
    let cli = Cli::parse();
    match cli.command {
        Cmd::List { dir } => {
            let rows = read_results(&dir)?;
            for (stem, body) in &rows {
                if let Some(obj) = body.as_object() {
                    let mut keys: Vec<&String> = obj.keys().collect();
                    keys.sort();
                    let joined = keys
                        .iter()
                        .map(|s| s.as_str())
                        .collect::<Vec<_>>()
                        .join(", ");
                    println!("{stem}: {joined}");
                } else {
                    println!("{stem}: <non-object>");
                }
            }
        }
        Cmd::Render {
            dir,
            fields,
            splice_into,
        } => {
            let fields: Vec<String> = fields
                .split(',')
                .map(|s| s.trim().to_string())
                .filter(|s| !s.is_empty())
                .collect();
            if fields.is_empty() {
                anyhow::bail!("--fields must list at least one field");
            }
            let rows = read_results(&dir)?;
            let table = render_table(&rows, &fields)?;
            match splice_into {
                None => print!("{table}"),
                Some(p) => splice(&p, &table)?,
            }
        }
        Cmd::Coverage { seed, out } => {
            let started = std::time::SystemTime::now();
            let t0 = std::time::Instant::now();
            let mut cov = serde_json::Map::new();
            for rho in [0.0, 0.25, 0.5, 0.75] {
                let (naive, boot) = coverage::run(seed, rho);
                cov.insert(format!("naive_at_rho_{rho}"), naive.into());
                cov.insert(format!("clustered_bootstrap_at_rho_{rho}"), boot.into());
            }
            let secs = started.duration_since(std::time::UNIX_EPOCH)?.as_secs() as i64;
            let doc = serde_json::json!({
                "coverage": cov,
                "design": {"items": coverage::ITEMS, "repeats": coverage::REPEATS,
                    "replications": coverage::REPS, "bootstrap_resamples": coverage::BOOT,
                    "true_mean": coverage::MU, "nominal": 0.95},
                "provenance": {
                    "started_at": format!("{}:{:02}Z", dashboard::fmt_utc(secs).trim_end_matches(" UTC").replace(' ', "T"), secs.rem_euclid(60)),
                    "seeds": [seed],
                    "command": format!("cargo run --locked -q --release -- coverage --seed {seed} --out {}", out.display()),
                    "hardware": "cpu",
                    "wall_s": t0.elapsed().as_secs_f64(),
                    "data_sources": [{"url": "synthetic: seeded in-process generator (hand-written splitmix64, no new dependency)", "license": "MIT"}],
                },
            });
            if let Some(d) = out.parent() { std::fs::create_dir_all(d)?; }
            std::fs::write(&out, serde_json::to_string_pretty(&doc)?)?;
            println!("wrote {}", out.display());
        }
        Cmd::JudgeRepeatSmall { seed, out } => {
            let started = std::time::SystemTime::now();
            let t0 = std::time::Instant::now();
            let mut by_items = serde_json::Map::new();
            for n in judgerepeatsmall::ITEMS {
                let mut per_rho = serde_json::Map::new();
                for rho in judgerepeatsmall::RHOS {
                    let (t, b) = judgerepeatsmall::run(seed, n, rho);
                    per_rho.insert(format!("rho_{rho}"), serde_json::json!({
                        "item_t": t,
                        "percentile_bootstrap": b,
                        "effective_ratings_per_10_repeats": judgerepeatsmall::effective_ratings(rho),
                    }));
                }
                by_items.insert(format!("n{n}"), per_rho.into());
            }
            let secs = started.duration_since(std::time::UNIX_EPOCH)?.as_secs() as i64;
            let doc = serde_json::json!({
                "coverage": {"by_items": by_items},
                "design": {"items": judgerepeatsmall::ITEMS, "repeats": coverage::REPEATS,
                    "replications": coverage::REPS, "bootstrap_resamples": coverage::BOOT,
                    "true_mean": coverage::MU, "nominal": 0.95,
                    "item_t": "t interval on per-item mean verdicts, n-1 df",
                    "effective_ratings": "repeats / (1 + (repeats - 1) * rho)"},
                "provenance": {
                    "started_at": format!("{}:{:02}Z", dashboard::fmt_utc(secs).trim_end_matches(" UTC").replace(' ', "T"), secs.rem_euclid(60)),
                    "seeds": [seed],
                    "command": format!("cargo run --locked -q --release -- judge-repeat-small --seed {seed} --out {}", out.display()),
                    "hardware": "cpu",
                    "wall_s": t0.elapsed().as_secs_f64(),
                    "data_sources": [{"url": "synthetic: seeded simulation, no external data", "license": "MIT"}],
                },
            });
            if let Some(d) = out.parent() { std::fs::create_dir_all(d)?; }
            std::fs::write(&out, serde_json::to_string_pretty(&doc)?)?;
            println!("wrote {}", out.display());
        }
        Cmd::PassRateSmall { seed, out } => {
            let started = std::time::SystemTime::now();
            let t0 = std::time::Instant::now();
            let mut by_cell = serde_json::Map::new();
            let mut cov = serde_json::Map::new();
            for n in passratesmall::ITEMS {
                for p in passratesmall::RATES {
                    let [b, w, bt] = passratesmall::run(seed, n, p);
                    let key = format!("n{n}_p{p}").replace('.', "_");
                    cov.insert(format!("beta_posterior_at_{key}"), b.0.into());
                    cov.insert(format!("wilson_at_{key}"), w.0.into());
                    cov.insert(format!("percentile_bootstrap_at_{key}"), bt.0.into());
                    by_cell.insert(key, serde_json::json!({
                        "mean_width": {"beta_posterior": b.1, "wilson": w.1, "percentile_bootstrap": bt.1},
                    }));
                }
            }
            let secs = started.duration_since(std::time::UNIX_EPOCH)?.as_secs() as i64;
            let doc = serde_json::json!({
                "coverage": cov,
                "width": by_cell,
                "design": {"items": passratesmall::ITEMS, "true_rates": passratesmall::RATES,
                    "replications": coverage::REPS, "bootstrap_resamples": coverage::BOOT,
                    "nominal": 0.95, "beta_prior": "Beta(1,1), equal-tailed 2.5% to 97.5%"},
                "provenance": {
                    "started_at": format!("{}:{:02}Z", dashboard::fmt_utc(secs).trim_end_matches(" UTC").replace(' ', "T"), secs.rem_euclid(60)),
                    "seeds": [seed],
                    "command": format!("cargo run --locked -q --release -- pass-rate-small --seed {seed} --out {}", out.display()),
                    "hardware": "cpu",
                    "wall_s": t0.elapsed().as_secs_f64(),
                    "data_sources": [{"url": "synthetic: seeded Bernoulli simulation, no external data", "license": "n/a"}],
                },
            });
            if let Some(d) = out.parent() { std::fs::create_dir_all(d)?; }
            std::fs::write(&out, serde_json::to_string_pretty(&doc)?)?;
            println!("wrote {}", out.display());
        }
        Cmd::DriftStop { seed, out } => {
            let started = std::time::SystemTime::now();
            let t0 = std::time::Instant::now();
            let (mut fs, mut sr, mut mi) = (serde_json::Map::new(), serde_json::Map::new(), serde_json::Map::new());
            for step in [0.0, 0.1, 0.2, 0.3] {
                let (f, s, m) = driftstop::run(seed, step);
                let k = format!("{step:.2}");
                fs.insert(k.clone(), f.into());
                sr.insert(k.clone(), s.into());
                mi.insert(k, m.into());
            }
            let secs = started.duration_since(std::time::UNIX_EPOCH)?.as_secs() as i64;
            let doc = serde_json::json!({
                "false_stop_rate_by_drift": fs,
                "stopped_rate_by_drift": sr,
                "mean_items_at_stop_by_drift": mi,
                "design": {"runs": driftstop::RUNS, "base_accuracy": driftstop::BASE,
                    "drift_after_item": driftstop::DRIFT_AT, "first_check_item": driftstop::MIN_ITEMS,
                    "max_items": driftstop::MAX_ITEMS, "stop_half_width": driftstop::HALF_WIDTH,
                    "nominal": 0.95, "target": "post-drift accuracy; false stop = stopped interval excludes it"},
                "provenance": {
                    "started_at": format!("{}:{:02}Z", dashboard::fmt_utc(secs).trim_end_matches(" UTC").replace(' ', "T"), secs.rem_euclid(60)),
                    "seeds": [seed],
                    "command": format!("cargo run --locked -q --release -- drift-stop --seed {seed} --out {}", out.display()),
                    "hardware": "cpu",
                    "wall_s": t0.elapsed().as_secs_f64(),
                    "data_sources": [{"url": "synthetic: seeded in-process generator (hand-written splitmix64, no new dependency)", "license": "MIT"}],
                },
            });
            if let Some(d) = out.parent() { std::fs::create_dir_all(d)?; }
            std::fs::write(&out, serde_json::to_string_pretty(&doc)?)?;
            println!("wrote {}", out.display());
        }
        Cmd::PassHat { seed, out } => {
            let started = std::time::SystemTime::now();
            let t0 = std::time::Instant::now();
            let mut doc_k = serde_json::Map::new();
            for (name, conc) in [("high_spread", 2.0), ("low_spread", 200.0)] {
                for k in [4usize, 8] {
                    let (ph, pk, gap) = passhat::run(seed, conc, k);
                    doc_k.insert(format!("gap_k{k}_{name}"), gap.into());
                    doc_k.insert(format!("pass_hat_k{k}_{name}"), ph.into());
                    doc_k.insert(format!("iid_pk_k{k}_{name}"), pk.into());
                }
            }
            let secs = started.duration_since(std::time::UNIX_EPOCH)?.as_secs() as i64;
            let doc = serde_json::json!({
                "pass_hat_k": doc_k,
                "design": {"replications": passhat::REPS, "tasks": passhat::TASKS, "trials": passhat::TRIALS,
                    "true_mean": passhat::MEAN, "concentration_high_spread": 2.0, "concentration_low_spread": 200.0,
                    "gap": "mean over replications of (tau-bench pass^k estimate minus p^k from the pool's observed mean success)"},
                "provenance": {
                    "started_at": format!("{}:{:02}Z", dashboard::fmt_utc(secs).trim_end_matches(" UTC").replace(' ', "T"), secs.rem_euclid(60)),
                    "seeds": [seed],
                    "command": format!("cargo run --locked -q --release -- pass-hat --seed {seed} --out {}", out.display()),
                    "hardware": "cpu",
                    "wall_s": t0.elapsed().as_secs_f64(),
                    "data_sources": [{"url": "synthetic: seeded simulation, no external data", "license": "MIT"}],
                },
            });
            if let Some(d) = out.parent() { std::fs::create_dir_all(d)?; }
            std::fs::write(&out, serde_json::to_string_pretty(&doc)?)?;
            println!("wrote {}", out.display());
        }
        Cmd::FlipSizing { seed, out } => {
            let started = std::time::SystemTime::now();
            let t0 = std::time::Instant::now();
            let (mut wil, mut wal) = (serde_json::Map::new(), serde_json::Map::new());
            for rate in [0.0008, 0.0016, 0.0032, 0.0064] {
                let (wl, wd) = flipsizing::run(seed, rate);
                let k = format!("{rate}");
                wil.insert(k.clone(), serde_json::json!(wl));
                wal.insert(k, serde_json::json!(wd));
            }
            let secs = started.duration_since(std::time::UNIX_EPOCH)?.as_secs() as i64;
            let doc = serde_json::json!({
                "min_pairs_at_80pct_power": wil,
                "min_pairs_at_80pct_power_wald": wal,
                "design": {"draws": flipsizing::DRAWS, "grid_step": flipsizing::STEP, "max_pairs": flipsizing::MAX_PAIRS,
                    "power_target": flipsizing::POWER, "nominal": 0.95,
                    "power": "share of draws whose interval lower bound is above zero; null = not reached by max_pairs"},
                "provenance": {
                    "started_at": format!("{}:{:02}Z", dashboard::fmt_utc(secs).trim_end_matches(" UTC").replace(' ', "T"), secs.rem_euclid(60)),
                    "seeds": [seed],
                    "command": format!("cargo run --locked -q --release -- flip-sizing --seed {seed} --out {}", out.display()),
                    "hardware": "cpu",
                    "wall_s": t0.elapsed().as_secs_f64(),
                    "data_sources": [{"url": "synthetic: seeded simulation, no external data", "license": "MIT"}],
                },
            });
            if let Some(d) = out.parent() { std::fs::create_dir_all(d)?; }
            std::fs::write(&out, serde_json::to_string_pretty(&doc)?)?;
            println!("wrote {}", out.display());
        }
        Cmd::JudgeTop1 { seed, out } => {
            let started = std::time::SystemTime::now();
            let t0 = std::time::Instant::now();
            let (mut top1, mut gain) = (serde_json::Map::new(), serde_json::Map::new());
            for rho in judgetop1::RHOS {
                let v = judgetop1::run(seed, rho);
                let k = format!("rho_{rho}");
                gain.insert(k.clone(), serde_json::json!(v[14] - v[4]));
                top1.insert(k, serde_json::json!(v));
            }
            let secs = started.duration_since(std::time::UNIX_EPOCH)?.as_secs() as i64;
            let doc = serde_json::json!({
                "top1_gain_n5_to_n15": gain,
                "top1_recovery_by_repeats": top1,
                "design": {"replications": judgetop1::REPS, "candidates": judgetop1::CANDS,
                    "pass_rates": "evenly spaced 0.30 to 0.70", "repeats": "1 to 15 (index 0 = 1 repeat)",
                    "verdict": "persistent per-candidate draw with probability rho, fresh draw otherwise",
                    "ties": "uniform random among tied candidates"},
                "provenance": {
                    "started_at": format!("{}:{:02}Z", dashboard::fmt_utc(secs).trim_end_matches(" UTC").replace(' ', "T"), secs.rem_euclid(60)),
                    "seeds": [seed],
                    "command": format!("cargo run --locked -q --release -- judge-top1 --seed {seed} --out {}", out.display()),
                    "hardware": "cpu",
                    "wall_s": t0.elapsed().as_secs_f64(),
                    "data_sources": [{"url": "synthetic: seeded simulation, no external data", "license": "MIT"}],
                },
            });
            if let Some(d) = out.parent() { std::fs::create_dir_all(d)?; }
            std::fs::write(&out, serde_json::to_string_pretty(&doc)?)?;
            println!("wrote {}", out.display());
        }
        Cmd::AuditAlloc { seed, out } => {
            let started = std::time::SystemTime::now();
            let t0 = std::time::Instant::now();
            let (u, e) = auditalloc::run(seed);
            let secs = started.duration_since(std::time::UNIX_EPOCH)?.as_secs() as i64;
            let doc = serde_json::json!({
                "allocation": {"uniform_rmse": u, "enriched_rmse": e, "enriched_minus_uniform_rmse": e - u},
                "design": {"replications": auditalloc::REPS, "prompts": auditalloc::PROMPTS,
                    "candidates": auditalloc::CANDS, "audit_size": auditalloc::AUDIT,
                    "candidate_success": "mean of two uniforms",
                    "judge": "success plus Gaussian noise sd 0.3; selects the top score; margin = top minus second",
                    "enriched_weight": "max(0.1, 1 - margin), normalised",
                    "sampling": "audit draws with replacement",
                    "estimator": "mean judge score of selected plus inverse-probability-weighted mean residual",
                    "truth": "realised selected-success rate over the 200 prompts"},
                "provenance": {
                    "started_at": format!("{}:{:02}Z", dashboard::fmt_utc(secs).trim_end_matches(" UTC").replace(' ', "T"), secs.rem_euclid(60)),
                    "seeds": [seed],
                    "command": format!("cargo run --locked -q --release -- audit-alloc --seed {seed} --out {}", out.display()),
                    "hardware": "cpu",
                    "wall_s": t0.elapsed().as_secs_f64(),
                    "data_sources": [{"url": "synthetic: seeded simulation, no external data", "license": "MIT"}],
                },
            });
            if let Some(d) = out.parent() { std::fs::create_dir_all(d)?; }
            std::fs::write(&out, serde_json::to_string_pretty(&doc)?)?;
            println!("wrote {}", out.display());
        }
        Cmd::SwapDetect { seed, out } => {
            let started = std::time::SystemTime::now();
            let t0 = std::time::Instant::now();
            let mut by_bias = serde_json::Map::new();
            for b in swapdetect::BIASES {
                let mut cells = serde_json::Map::new();
                for n in swapdetect::PAIRS {
                    let r = swapdetect::run(seed, b, n);
                    cells.insert(format!("n{n}"), serde_json::json!({"rate": r}));
                }
                by_bias.insert(format!("{b:.2}"), serde_json::Value::Object(cells));
            }
            let secs = started.duration_since(std::time::UNIX_EPOCH)?.as_secs() as i64;
            let doc = serde_json::json!({
                "detection_rate_by_bias": by_bias,
                "design": {"replications": swapdetect::REPS, "pairs": swapdetect::PAIRS,
                    "bias": swapdetect::BIASES, "threshold": swapdetect::THRESHOLD,
                    "judge": "each verdict is forced to the first-shown answer with probability bias, else picks the better answer with probability 0.95",
                    "flag": "inconsistent-pair share above the threshold"},
                "provenance": {
                    "started_at": format!("{}:{:02}Z", dashboard::fmt_utc(secs).trim_end_matches(" UTC").replace(' ', "T"), secs.rem_euclid(60)),
                    "seeds": [seed],
                    "command": format!("cargo run --locked --release -q -- swap-detect --seed {seed} --out {}", out.display()),
                    "hardware": "cpu",
                    "wall_s": t0.elapsed().as_secs_f64(),
                    "data_sources": [{"url": "synthetic: seeded simulation, no external data", "license": "MIT"}],
                },
            });
            if let Some(d) = out.parent() { std::fs::create_dir_all(d)?; }
            std::fs::write(&out, serde_json::to_string_pretty(&doc)?)?;
            println!("wrote {}", out.display());
        }
        Cmd::SwapAccuracy { seed, out } => {
            let started = std::time::SystemTime::now();
            let t0 = std::time::Instant::now();
            let mut detect = serde_json::Map::new();
            let mut false_flag = serde_json::Map::new();
            for q in swapdetect::ACCURACIES {
                detect.insert(format!("{q:.2}"), serde_json::json!(swapdetect::run_acc(seed, 0.10, 100, q)));
                false_flag.insert(format!("{q:.2}"), serde_json::json!(swapdetect::run_acc(seed, 0.0, 100, q)));
            }
            let secs = started.duration_since(std::time::UNIX_EPOCH)?.as_secs() as i64;
            let doc = serde_json::json!({
                "detection_rate_by_accuracy": detect,
                "false_flag_rate_by_accuracy": false_flag,
                "design": {"replications": swapdetect::REPS, "pairs": 100,
                    "bias_detect": 0.10, "bias_false_flag": 0.0,
                    "accuracy": swapdetect::ACCURACIES, "threshold": swapdetect::THRESHOLD,
                    "judge": "each verdict is forced to the first-shown answer with probability bias, else picks the better answer with probability accuracy",
                    "flag": "inconsistent-pair share above the threshold"},
                "provenance": {
                    "started_at": format!("{}:{:02}Z", dashboard::fmt_utc(secs).trim_end_matches(" UTC").replace(' ', "T"), secs.rem_euclid(60)),
                    "seeds": [seed],
                    "command": format!("cargo run --locked --release -q -- swap-accuracy --seed {seed} --out {}", out.display()),
                    "hardware": "cpu",
                    "wall_s": t0.elapsed().as_secs_f64(),
                    "data_sources": [{"url": "synthetic: seeded simulation, no external data", "license": "MIT"}],
                },
            });
            if let Some(d) = out.parent() { std::fs::create_dir_all(d)?; }
            std::fs::write(&out, serde_json::to_string_pretty(&doc)?)?;
            println!("wrote {}", out.display());
        }
        Cmd::FlipPower { seed, out } => {
            let started = std::time::SystemTime::now();
            let t0 = std::time::Instant::now();
            let mut power = serde_json::Map::new();
            let mut size = serde_json::Map::new();
            for n in flippower::PAIRS {
                power.insert(format!("n{n}_flip0.02"), serde_json::json!(flippower::run(seed, n, flippower::FLIP, flippower::REVERSE)));
                size.insert(format!("n{n}"), serde_json::json!(flippower::run(seed, n, flippower::REVERSE, flippower::REVERSE)));
            }
            let secs = started.duration_since(std::time::UNIX_EPOCH)?.as_secs() as i64;
            let doc = serde_json::json!({
                "power": power,
                "false_positive_rate_equal_flips_0.005": size,
                "design": {"replications": flippower::REPS, "pairs": flippower::PAIRS,
                    "refuse_to_comply_rate": flippower::FLIP, "comply_to_refuse_rate": flippower::REVERSE,
                    "test": "two-sided exact McNemar (binomial on discordant pairs), alpha 0.05"},
                "provenance": {
                    "started_at": format!("{}:{:02}Z", dashboard::fmt_utc(secs).trim_end_matches(" UTC").replace(' ', "T"), secs.rem_euclid(60)),
                    "seeds": [seed],
                    "command": format!("cargo run --locked -q --release -- flip-power --seed {seed} --out {}", out.display()),
                    "hardware": "cpu",
                    "wall_s": t0.elapsed().as_secs_f64(),
                    "data_sources": [{"url": "synthetic: seeded simulation, no external data", "license": "MIT"}],
                },
            });
            if let Some(d) = out.parent() { std::fs::create_dir_all(d)?; }
            std::fs::write(&out, serde_json::to_string_pretty(&doc)?)?;
            println!("wrote {}", out.display());
        }
        Cmd::PassHatAttempts { seed, out } => {
            let started = std::time::SystemTime::now();
            let t0 = std::time::Instant::now();
            let (mut bias, mut rmse) = (serde_json::Map::new(), serde_json::Map::new());
            for n in passhatattempts::ATTEMPTS {
                let (b, r) = passhatattempts::run(seed, n);
                bias.insert(format!("n{n}"), serde_json::json!(b));
                rmse.insert(format!("n{n}"), serde_json::json!(r));
            }
            let secs = started.duration_since(std::time::UNIX_EPOCH)?.as_secs() as i64;
            let doc = serde_json::json!({
                "rmse_k4": rmse,
                "bias_k4": bias,
                "design": {"replications": passhatattempts::REPS, "tasks": passhat::TASKS,
                    "task_success": "Beta, mean 0.7, concentration 2", "k": passhatattempts::K,
                    "attempts_per_task": passhatattempts::ATTEMPTS,
                    "truth": "pool mean of q^4 over the drawn per-task success rates"},
                "provenance": {
                    "started_at": format!("{}:{:02}Z", dashboard::fmt_utc(secs).trim_end_matches(" UTC").replace(' ', "T"), secs.rem_euclid(60)),
                    "seeds": [seed],
                    "command": format!("cargo run --locked -q --release -- pass-hat-attempts --seed {seed} --out {}", out.display()),
                    "hardware": "cpu",
                    "wall_s": t0.elapsed().as_secs_f64(),
                    "data_sources": [{"url": "synthetic: seeded simulation, no external data", "license": "MIT"}],
                },
            });
            if let Some(d) = out.parent() { std::fs::create_dir_all(d)?; }
            std::fs::write(&out, serde_json::to_string_pretty(&doc)?)?;
            println!("wrote {}", out.display());
        }
        Cmd::PassAtK { seed, out } => {
            let started = std::time::SystemTime::now();
            let t0 = std::time::Instant::now();
            let mut doc = serde_json::Map::new();
            let (mut plug, mut unb) = (serde_json::Map::new(), serde_json::Map::new());
            let mut max_unbiased_abs: f64 = 0.0;
            for n in passatk::NS {
                for k in passatk::KS {
                    let (bp, bu) = passatk::run(seed, n, k);
                    doc.insert(format!("bias_plugin_n{n}_k{k}"), serde_json::json!(bp));
                    doc.insert(format!("bias_unbiased_n{n}_k{k}"), serde_json::json!(bu));
                    plug.insert(format!("n{n}_k{k}"), serde_json::json!(bp));
                    unb.insert(format!("n{n}_k{k}"), serde_json::json!(bu));
                    max_unbiased_abs = max_unbiased_abs.max(bu.abs());
                }
            }
            let secs = started.duration_since(std::time::UNIX_EPOCH)?.as_secs() as i64;
            doc.insert("max_abs_bias_unbiased".into(), serde_json::json!(max_unbiased_abs));
            doc.insert("design".into(), serde_json::json!({"replications": passatk::REPS, "tasks": passatk::TASKS,
                "task_success": "Beta, mean 0.3, concentration 2", "n_grid": passatk::NS, "k_grid": passatk::KS,
                "truth": "pool mean of 1-(1-q)^k over the drawn per-task success rates",
                "plugin": "1-(1-c/n)^k", "unbiased": "1-C(n-c,k)/C(n,k)"}));
            doc.insert("provenance".into(), serde_json::json!({
                "started_at": format!("{}:{:02}Z", dashboard::fmt_utc(secs).trim_end_matches(" UTC").replace(' ', "T"), secs.rem_euclid(60)),
                "seeds": [seed],
                "command": format!("cargo run --locked -q --release -- pass-at-k --seed {seed} --out {}", out.display()),
                "hardware": "cpu",
                "wall_s": t0.elapsed().as_secs_f64(),
                "data_sources": [{"url": "synthetic: seeded simulation, no external data", "license": "MIT"}],
            }));
            if let Some(d) = out.parent() { std::fs::create_dir_all(d)?; }
            std::fs::write(&out, serde_json::to_string_pretty(&serde_json::Value::Object(doc))?)?;
            println!("wrote {}", out.display());
        }
        Cmd::PpiLabels { seed, out } => {
            let started = std::time::SystemTime::now();
            let t0 = std::time::Instant::now();
            let (mut cov, mut hw) = (serde_json::Map::new(), serde_json::Map::new());
            for n in ppilabels::LABELS {
                let (p, w, hp, hwl) = ppilabels::run(seed, n);
                cov.insert(n.to_string(), serde_json::json!({"ppi": p, "wilson": w}));
                hw.insert(n.to_string(), serde_json::json!({"ppi": hp, "wilson": hwl}));
            }
            let secs = started.duration_since(std::time::UNIX_EPOCH)?.as_secs() as i64;
            let doc = serde_json::json!({
                "coverage_by_labels": cov,
                "mean_half_width_by_labels": hw,
                "design": {"replications": ppilabels::REPS, "items": ppilabels::ITEMS,
                    "true_pass_rate": ppilabels::PREV, "judge_sensitivity": ppilabels::SENS,
                    "judge_specificity": ppilabels::SPEC, "gold_labels": ppilabels::LABELS,
                    "ppi": "mean judge verdict over all items plus mean (gold - judge) on labelled items, normal approximation, z 1.96",
                    "wilson": "Wilson 95% interval on gold labels alone"},
                "provenance": {
                    "started_at": format!("{}:{:02}Z", dashboard::fmt_utc(secs).trim_end_matches(" UTC").replace(' ', "T"), secs.rem_euclid(60)),
                    "seeds": [seed],
                    "command": format!("cargo run --locked -q -- ppi-labels --seed {seed} --out {}", out.display()),
                    "hardware": "cpu",
                    "wall_s": t0.elapsed().as_secs_f64(),
                    "data_sources": [{"url": "synthetic: seeded simulation, no external data", "license": "MIT"}],
                },
            });
            if let Some(d) = out.parent() { std::fs::create_dir_all(d)?; }
            std::fs::write(&out, serde_json::to_string_pretty(&doc)?)?;
            println!("wrote {}", out.display());
        }
        Cmd::MajorityVote { seed, out } => {
            let started = std::time::SystemTime::now();
            let t0 = std::time::Instant::now();
            let (mut trials, mut agree, mut lo, mut hi) = (
                serde_json::Map::new(),
                serde_json::Map::new(),
                serde_json::Map::new(),
                serde_json::Map::new(),
            );
            for (name, p) in majvote::FLIPS {
                let r = majvote::run(seed, p);
                trials.insert(format!("flip{name}"), serde_json::json!(r.trials));
                agree.insert(format!("flip{name}"), serde_json::json!(r.agree));
                lo.insert(format!("flip{name}"), serde_json::json!(r.ci_lo));
                hi.insert(format!("flip{name}"), serde_json::json!(r.ci_hi));
            }
            let secs = started.duration_since(std::time::UNIX_EPOCH)?.as_secs() as i64;
            let doc = serde_json::json!({
                "majority_vote": {
                    "trials_at_95pct_flip0_05": trials["flip0_05"],
                    "trials_at_95pct_flip0_2": trials["flip0_2"],
                    "trials_at_95pct_flip0_4": trials["flip0_4"],
                    "agreement_at_that_count": agree,
                    "agreement_ci_lo": lo,
                    "agreement_ci_hi": hi,
                },
                "design": {"items": majvote::ITEMS, "reference_trials": majvote::REF,
                    "grid": "odd n, 1 to 31", "threshold": majvote::THRESH,
                    "bootstrap_resamples": majvote::BOOT,
                    "trial": "returns the item's minority verdict with the flip probability, independently",
                    "note": "null means the threshold is not reached on the grid; agreement values are at the qualifying count, or at n=31 when null"},
                "provenance": {
                    "started_at": format!("{}:{:02}Z", dashboard::fmt_utc(secs).trim_end_matches(" UTC").replace(' ', "T"), secs.rem_euclid(60)),
                    "seeds": [seed],
                    "command": format!("cargo run --locked -q --release -- majority-vote --seed {seed} --out {}", out.display()),
                    "hardware": "cpu",
                    "wall_s": t0.elapsed().as_secs_f64(),
                    "data_sources": [{"url": "synthetic: seeded simulation, no external data", "license": "MIT"}],
                },
            });
            if let Some(d) = out.parent() { std::fs::create_dir_all(d)?; }
            std::fs::write(&out, serde_json::to_string_pretty(&doc)?)?;
            println!("wrote {}", out.display());
        }
        Cmd::JuryVote { seed, out } => {
            let started = std::time::SystemTime::now();
            let t0 = std::time::Instant::now();
            let mut min_n = serde_json::Map::new();
            let mut acc_by = serde_json::Map::new();
            for (name, rho) in juryvote::RHOS {
                let acc = juryvote::accuracy(seed, rho);
                min_n.insert(name.to_string(), serde_json::json!(juryvote::min_n(&acc)));
                let m: serde_json::Map<String, serde_json::Value> = acc
                    .iter()
                    .map(|(n, a)| (n.to_string(), serde_json::json!(a)))
                    .collect();
                acc_by.insert(name.to_string(), serde_json::Value::Object(m));
            }
            let secs = started.duration_since(std::time::UNIX_EPOCH)?.as_secs() as i64;
            let doc = serde_json::json!({
                "jury_vote": {
                    "min_n_rho0": min_n["0"],
                    "min_n_rho0_1": min_n["0_1"],
                    "min_n_rho0_3": min_n["0_3"],
                    "accuracy_by_size": acc_by,
                },
                "design": {"replications": juryvote::REPS, "judge_accuracy": juryvote::ACC,
                    "target": juryvote::TARGET, "grid": "odd n, 1 to 31",
                    "model": "with probability rho all judges copy one common verdict correct with probability 0.7, otherwise independent verdicts",
                    "note": "0 means the target is not reached on the grid"},
                "provenance": {
                    "started_at": format!("{}:{:02}Z", dashboard::fmt_utc(secs).trim_end_matches(" UTC").replace(' ', "T"), secs.rem_euclid(60)),
                    "seeds": [seed],
                    "command": format!("cargo run --locked -q --release -- jury-vote --seed {seed} --out {}", out.display()),
                    "hardware": "cpu",
                    "wall_s": t0.elapsed().as_secs_f64(),
                    "data_sources": [{"url": "synthetic: seeded simulation, no external data", "license": "MIT"}],
                },
            });
            if let Some(d) = out.parent() { std::fs::create_dir_all(d)?; }
            std::fs::write(&out, serde_json::to_string_pretty(&doc)?)?;
            println!("wrote {}", out.display());
        }
        Cmd::WinnerCurse { seed, out } => {
            let started = std::time::SystemTime::now();
            let t0 = std::time::Instant::now();
            let mut bias = serde_json::Map::new();
            let mut best = serde_json::Map::new();
            for n in winnercurse::NS {
                for items in winnercurse::ITEMS {
                    let (b, t) = winnercurse::run(seed, n, items);
                    let key = format!("n{n}_items{items}");
                    bias.insert(key.clone(), serde_json::json!(b));
                    best.insert(key, serde_json::json!(t));
                }
            }
            let secs = started.duration_since(std::time::UNIX_EPOCH)?.as_secs() as i64;
            let doc = serde_json::json!({
                "winner_bias_mean_n10": bias["n10_items200"],
                "winner_is_true_best_n10": best["n10_items200"],
                "winner_bias_mean_n10_items1000": bias["n10_items1000"],
                "winner_bias_mean": bias,
                "winner_is_true_best": best,
                "design": {"replications": winnercurse::REPS, "models": winnercurse::NS,
                    "items": winnercurse::ITEMS,
                    "true_accuracy": "0.60 + 0.01 i for model i, each scored once on the item count",
                    "note": "ties in observed score go to the lowest index; the true best is the highest index"},
                "provenance": {
                    "started_at": format!("{}:{:02}Z", dashboard::fmt_utc(secs).trim_end_matches(" UTC").replace(' ', "T"), secs.rem_euclid(60)),
                    "seeds": [seed],
                    "command": format!("cargo run --locked -q --release -- winner-curse --seed {seed} --out {}", out.display()),
                    "hardware": "cpu",
                    "wall_s": t0.elapsed().as_secs_f64(),
                    "data_sources": [{"url": "synthetic: seeded simulation, no external data", "license": "MIT"}],
                },
            });
            if let Some(d) = out.parent() { std::fs::create_dir_all(d)?; }
            std::fs::write(&out, serde_json::to_string_pretty(&doc)?)?;
            println!("wrote {}", out.display());
        }
        Cmd::Top1Items { seed, out } => {
            let started = std::time::SystemTime::now();
            let t0 = std::time::Instant::now();
            let (mut correct, mut prob, mut gap) = (
                serde_json::Map::new(),
                serde_json::Map::new(),
                serde_json::Map::new(),
            );
            for items in top1items::ITEMS {
                let (c, p) = top1items::run(seed, items);
                correct.insert(items.to_string(), serde_json::json!(c));
                prob.insert(items.to_string(), serde_json::json!(p));
                gap.insert(items.to_string(), serde_json::json!(p - c));
            }
            let secs = started.duration_since(std::time::UNIX_EPOCH)?.as_secs() as i64;
            let doc = serde_json::json!({
                "top1_correct_by_items": correct,
                "mean_bootstrap_rank1_prob_by_items": prob,
                "bootstrap_minus_correct_by_items": gap,
                "design": {"replications": top1items::REPS, "bootstrap_draws": top1items::BOOT,
                    "models": top1items::MODELS, "items": top1items::ITEMS,
                    "true_accuracy": "0.60 + 0.01 i for model i, independent items",
                    "bootstrap": "per-model normal approximation to the binomial resample, rank-1 share of the observed top model",
                    "note": "ties in observed score go to the lowest index; the true best is the highest index"},
                "provenance": {
                    "started_at": format!("{}:{:02}Z", dashboard::fmt_utc(secs).trim_end_matches(" UTC").replace(' ', "T"), secs.rem_euclid(60)),
                    "seeds": [seed],
                    "command": format!("cargo run --locked -q --release -- top1-items --seed {seed} --out {}", out.display()),
                    "hardware": "cpu",
                    "wall_s": t0.elapsed().as_secs_f64(),
                    "data_sources": [{"url": "synthetic: seeded simulation, no external data", "license": "MIT"}],
                },
            });
            if let Some(d) = out.parent() { std::fs::create_dir_all(d)?; }
            std::fs::write(&out, serde_json::to_string_pretty(&doc)?)?;
            println!("wrote {}", out.display());
        }
        Cmd::PairsFwer { seed, out } => {
            let started = std::time::SystemTime::now();
            let t0 = std::time::Instant::now();
            let (mut unc, mut holm) = (serde_json::Map::new(), serde_json::Map::new());
            for m in pairsfwer::MS {
                let (u, h) = pairsfwer::run(seed, m);
                unc.insert(format!("m{m}"), serde_json::json!(u));
                holm.insert(format!("m{m}"), serde_json::json!(h));
            }
            let secs = started.duration_since(std::time::UNIX_EPOCH)?.as_secs() as i64;
            let doc = serde_json::json!({
                "false_claim_rate": {"uncorrected": unc, "holm": holm},
                "design": {"replications": pairsfwer::REPS, "items": pairsfwer::ITEMS,
                    "models": pairsfwer::MS, "true_accuracy": pairsfwer::ACC, "alpha": pairsfwer::ALPHA,
                    "test": "two-sided McNemar z test on discordant counts, normal p-value, all pairs",
                    "note": "models score independent draws on each item; a false claim is any rejected pair, every pair having equal true accuracy"},
                "provenance": {
                    "started_at": format!("{}:{:02}Z", dashboard::fmt_utc(secs).trim_end_matches(" UTC").replace(' ', "T"), secs.rem_euclid(60)),
                    "seeds": [seed],
                    "command": format!("cargo run --locked --release -q -- pairs-fwer --seed {seed} --out {}", out.display()),
                    "hardware": "cpu",
                    "wall_s": t0.elapsed().as_secs_f64(),
                    "data_sources": [{"url": "synthetic: seeded simulation, no external data", "license": "n/a"}],
                },
            });
            if let Some(d) = out.parent() { std::fs::create_dir_all(d)?; }
            std::fs::write(&out, serde_json::to_string_pretty(&doc)?)?;
            println!("wrote {}", out.display());
        }
        Cmd::PairedN { seed, out } => {
            let started = std::time::SystemTime::now();
            let t0 = std::time::Instant::now();
            let (mut up, mut pa, mut ra) = (serde_json::Map::new(), serde_json::Map::new(), serde_json::Map::new());
            for (name, rho) in pairedn::RHOS {
                let (nu, np) = pairedn::min_n(seed, rho);
                up.insert(format!("rho_{name}"), serde_json::json!(nu));
                pa.insert(format!("rho_{name}"), serde_json::json!(np));
                ra.insert(format!("rho_{name}"), serde_json::json!(nu as f64 / np as f64));
            }
            let secs = started.duration_since(std::time::UNIX_EPOCH)?.as_secs() as i64;
            let doc = serde_json::json!({
                "n_ratio_unpaired_over_paired": ra,
                "min_n_unpaired": up,
                "min_n_paired": pa,
                "design": {"draws_per_point": pairedn::REPS, "grid_step": pairedn::STEP, "max_n": pairedn::MAX_N,
                    "accuracy_a": pairedn::PA, "accuracy_b": pairedn::PB, "target_power": pairedn::POWER, "alpha": 0.05,
                    "note": "n is items per model; correct/incorrect pairs drawn with item-level phi correlation rho; smallest grid n with empirical power at least target; unpaired is the pooled two-proportion z test, paired is the McNemar z test on discordant counts"},
                "provenance": {
                    "started_at": format!("{}:{:02}Z", dashboard::fmt_utc(secs).trim_end_matches(" UTC").replace(' ', "T"), secs.rem_euclid(60)),
                    "seeds": [seed],
                    "command": format!("cargo run --locked -q -- paired-n --seed {seed} --out {}", out.display()),
                    "hardware": "cpu",
                    "wall_s": t0.elapsed().as_secs_f64(),
                    "data_sources": [{"url": "synthetic: seeded simulation, no external data", "license": "n/a"}],
                },
            });
            if let Some(d) = out.parent() { std::fs::create_dir_all(d)?; }
            std::fs::write(&out, serde_json::to_string_pretty(&doc)?)?;
            println!("wrote {}", out.display());
        }
        Cmd::SingleRunGain { seed, out } => {
            let started = std::time::SystemTime::now();
            let t0 = std::time::Instant::now();
            let mut rates = serde_json::Map::new();
            for n in singlerun::TASKS {
                rates.insert(n.to_string(), serde_json::json!(singlerun::false_win_rate(seed, n, singlerun::REPS)));
            }
            let secs = started.duration_since(std::time::UNIX_EPOCH)?.as_secs() as i64;
            let doc = serde_json::json!({
                "false_win_rate_by_tasks": rates,
                "design": {"replications": singlerun::REPS, "true_accuracy_both": singlerun::MEAN,
                    "concentration": singlerun::CONC, "min_gain": singlerun::GAIN,
                    "note": "two systems of identical true accuracy share each task's Beta-distributed success probability; one Bernoulli run per system per task; a false win is A minus B accuracy of at least min_gain"},
                "provenance": {
                    "started_at": format!("{}:{:02}Z", dashboard::fmt_utc(secs).trim_end_matches(" UTC").replace(' ', "T"), secs.rem_euclid(60)),
                    "seeds": [seed],
                    "command": format!("cargo run --locked -q -- single-run-gain --seed {seed} --out {}", out.display()),
                    "hardware": "cpu",
                    "wall_s": t0.elapsed().as_secs_f64(),
                    "data_sources": [{"url": "synthetic: seeded simulation, no external data", "license": "n/a"}],
                },
            });
            if let Some(d) = out.parent() { std::fs::create_dir_all(d)?; }
            std::fs::write(&out, serde_json::to_string_pretty(&doc)?)?;
            println!("wrote {}", out.display());
        }
        Cmd::ContamRank { seed, out } => {
            let started = std::time::SystemTime::now();
            let t0 = std::time::Instant::now();
            let mut tau = serde_json::Map::new();
            let mut top1 = serde_json::Map::new();
            for (name, pos) in [("lower", &contamrank::LOWER), ("upper", &contamrank::UPPER)] {
                for f in contamrank::FRACS {
                    let (t, c) = contamrank::run(seed, contamrank::ITEMS, contamrank::REPS, pos, f);
                    let key = format!("{name}_frac{}", (f * 100.0).round() as u32);
                    tau.insert(key.clone(), serde_json::json!(t));
                    top1.insert(key, serde_json::json!(c));
                }
            }
            let (t, c) = contamrank::run(seed, contamrank::ITEMS, contamrank::REPS, &contamrank::LOWER, 0.10);
            let secs = started.duration_since(std::time::UNIX_EPOCH)?.as_secs() as i64;
            let doc = serde_json::json!({
                "contam_rank": {
                    "kendall_tau_two_leakers_frac10": t,
                    "top1_change_rate_two_leakers_frac10": c,
                    "kendall_tau_by_scenario": tau,
                    "top1_change_rate_by_scenario": top1,
                },
                "design": {"replications": contamrank::REPS, "items": contamrank::ITEMS,
                    "models": contamrank::MODELS, "accuracy_ladder": "0.55 to 0.82 in steps of 0.03",
                    "lower_leakers": contamrank::LOWER, "upper_leakers": contamrank::UPPER, "leak_fractions": contamrank::FRACS,
                    "note": "model-independent clean outcomes; a leaker answers each leaked item (probability frac, independent per item) correctly; tau-a between clean and contaminated per-model correct counts on the same draw; top-1 change is a different argmax (first index wins ties); headline metric uses lower-half leakers at 10%"},
                "provenance": {
                    "started_at": format!("{}:{:02}Z", dashboard::fmt_utc(secs).trim_end_matches(" UTC").replace(' ', "T"), secs.rem_euclid(60)),
                    "seeds": [seed],
                    "command": format!("cargo run --locked -q -- contam-rank --seed {seed} --out {}", out.display()),
                    "hardware": "cpu",
                    "wall_s": t0.elapsed().as_secs_f64(),
                    "data_sources": [{"url": "synthetic: seeded simulation, no external data", "license": "n/a"}],
                },
            });
            if let Some(d) = out.parent() { std::fs::create_dir_all(d)?; }
            std::fs::write(&out, serde_json::to_string_pretty(&doc)?)?;
            println!("wrote {}", out.display());
        }
        Cmd::VarianceCeiling { seed, out } => {
            let started = std::time::SystemTime::now();
            let t0 = std::time::Instant::now();
            let mut ratio = serde_json::Map::new();
            for icc in varianceceiling::ICCS {
                let r = varianceceiling::run(seed, icc, varianceceiling::REPS);
                for (runs, v) in varianceceiling::RUNS.iter().zip(r) {
                    ratio.insert(format!("halfwidth_ratio_r{runs}_icc{:03}", (icc * 100.0).round() as u32), serde_json::json!(v));
                }
            }
            let secs = started.duration_since(std::time::UNIX_EPOCH)?.as_secs() as i64;
            let doc = serde_json::json!({
                "variance_ceiling": ratio,
                "design": {"replications": varianceceiling::REPS, "items": varianceceiling::ITEMS,
                    "runs_per_item": varianceceiling::RUNS, "icc": varianceceiling::ICCS, "bootstrap_resamples": varianceceiling::BOOT,
                    "note": "per-item success probability Beta(mean 0.5, concentration 1/icc - 1); R binary runs per item; half-width is 1.959964 times the sd of item-cluster bootstrap means; the infinite-run limit is the same bootstrap on the true per-item probabilities; ratio is mean half-width over mean limit half-width across replications"},
                "provenance": {
                    "started_at": format!("{}:{:02}Z", dashboard::fmt_utc(secs).trim_end_matches(" UTC").replace(' ', "T"), secs.rem_euclid(60)),
                    "seeds": [seed],
                    "command": format!("cargo run --locked -q -- variance-ceiling --seed {seed} --out {}", out.display()),
                    "hardware": "cpu",
                    "wall_s": t0.elapsed().as_secs_f64(),
                    "data_sources": [{"url": "synthetic: seeded simulation, no external data", "license": "n/a"}],
                },
            });
            if let Some(d) = out.parent() { std::fs::create_dir_all(d)?; }
            std::fs::write(&out, serde_json::to_string_pretty(&doc)?)?;
            println!("wrote {}", out.display());
        }
        Cmd::SeedItem { seed, out } => {
            let started = std::time::SystemTime::now();
            let t0 = std::time::Instant::now();
            let mut share = serde_json::Map::new();
            let mut sd = serde_json::Map::new();
            for n in seeditem::ITEMS {
                for r in seeditem::RUNS {
                    let (sh, run_sd, tot_sd) = seeditem::run(seed, n, r, seeditem::REPS);
                    share.insert(format!("item_share_n{n}_r{r}"), serde_json::json!(sh));
                    sd.insert(format!("run_only_sd_n{n}_r{r}"), serde_json::json!(run_sd));
                    sd.insert(format!("total_sd_n{n}_r{r}"), serde_json::json!(tot_sd));
                }
            }
            let secs = started.duration_since(std::time::UNIX_EPOCH)?.as_secs() as i64;
            let doc = serde_json::json!({
                "seed_item": share,
                "sd_of_mean": sd,
                "design": {"replications": seeditem::REPS, "items": seeditem::ITEMS, "runs_per_item": seeditem::RUNS,
                    "item_probability": "Beta(mean 0.6, concentration 4)",
                    "note": "per replication draw N item probabilities and R binary runs per item; one-way ANOVA mean squares give variance components (item = max(0,(MSB-MSW)/R), run = MSW), averaged over replications; at R=1 the run term is not identified so the design value E[p(1-p)] = 0.192 is used; item share = (item/N)/(item/N + run/(N R)); run_only_sd is sqrt(run/(N R)), total_sd adds the item term"},
                "provenance": {
                    "started_at": format!("{}:{:02}Z", dashboard::fmt_utc(secs).trim_end_matches(" UTC").replace(' ', "T"), secs.rem_euclid(60)),
                    "seeds": [seed],
                    "command": format!("cargo run --locked -q -- seed-item --seed {seed} --out {}", out.display()),
                    "hardware": "cpu",
                    "wall_s": t0.elapsed().as_secs_f64(),
                    "data_sources": [{"url": "synthetic: seeded simulation, no external data", "license": "n/a"}],
                },
            });
            if let Some(d) = out.parent() { std::fs::create_dir_all(d)?; }
            std::fs::write(&out, serde_json::to_string_pretty(&doc)?)?;
            println!("wrote {}", out.display());
        }
        Cmd::PromptRank { seed, out } => {
            let started = std::time::SystemTime::now();
            let t0 = std::time::Instant::now();
            let mut share = serde_json::Map::new();
            for sd in promptrank::SDS {
                for v in promptrank::VARIANTS {
                    let r = promptrank::run(seed, sd, v, promptrank::REPS);
                    share.insert(format!("reversal_share_v{v}_sd{sd}"), serde_json::json!(r));
                }
            }
            let secs = started.duration_since(std::time::UNIX_EPOCH)?.as_secs() as i64;
            let doc = serde_json::json!({
                "prompt_rank": share,
                "design": {"replications": promptrank::REPS, "models": promptrank::MODELS,
                    "accuracy_ladder": "0.60 to 0.78 in steps of 0.02", "shift_sd_points": promptrank::SDS,
                    "variant_counts": promptrank::VARIANTS,
                    "note": "each model gets an independent Normal(0, sd points) accuracy shift per prompt variant; the score is the true accuracy plus the mean shift over V variants; an adjacent pair is reversed when the lower-ladder model scores at or above the higher one; share is over the 9 adjacent pairs and all replications"},
                "provenance": {
                    "started_at": format!("{}:{:02}Z", dashboard::fmt_utc(secs).trim_end_matches(" UTC").replace(' ', "T"), secs.rem_euclid(60)),
                    "seeds": [seed],
                    "command": format!("cargo run --locked -q --release -- prompt-rank --seed {seed} --out {}", out.display()),
                    "hardware": "cpu",
                    "wall_s": t0.elapsed().as_secs_f64(),
                    "data_sources": [{"url": "synthetic: seeded simulation, no external data", "license": "n/a"}],
                },
            });
            if let Some(d) = out.parent() { std::fs::create_dir_all(d)?; }
            std::fs::write(&out, serde_json::to_string_pretty(&doc)?)?;
            println!("wrote {}", out.display());
        }
        Cmd::LabelCeiling { seed, out } => {
            let started = std::time::SystemTime::now();
            let t0 = std::time::Instant::now();
            let mut res = serde_json::Map::new();
            for n in labelceiling::ITEMS {
                let mut base = 0.0;
                for (tag, e) in labelceiling::ERRORS {
                    let r = labelceiling::run(seed, n, e, labelceiling::REPS);
                    if e == 0.0 { base = r; }
                    res.insert(format!("correct_order_n{n}_e{tag}"), serde_json::json!(r));
                    if e > 0.0 { res.insert(format!("drop_n{n}_e{tag}"), serde_json::json!(base - r)); }
                }
            }
            let secs = started.duration_since(std::time::UNIX_EPOCH)?.as_secs() as i64;
            let doc = serde_json::json!({
                "rank_accuracy_at_ceiling_margin": res,
                "design": {"replications": labelceiling::REPS, "models": labelceiling::MODELS,
                    "items": labelceiling::ITEMS, "accuracy_ladder": "0.90 to 0.98 in 9 equal steps",
                    "label_error_rates": ["0", "0.02", "0.06", "0.10"],
                    "note": "four-option answers; each item label is wrong with probability e, shared by all models; a model answers truly correctly with its accuracy; against a wrong label a correct answer scores wrong and a wrong answer scores right with probability 1/3; the score is the count scored right; an adjacent pair is correctly ordered when the higher-ladder model scores strictly higher (a tie counts one half); share is over the 9 adjacent pairs and all replications; drop is the e=0 share minus the share at e"},
                "provenance": {
                    "started_at": format!("{}:{:02}Z", dashboard::fmt_utc(secs).trim_end_matches(" UTC").replace(' ', "T"), secs.rem_euclid(60)),
                    "seeds": [seed],
                    "command": format!("cargo run --locked -q --release -- label-ceiling --seed {seed} --out {}", out.display()),
                    "hardware": "cpu",
                    "wall_s": t0.elapsed().as_secs_f64(),
                    "data_sources": [{"url": "synthetic: seeded simulation, no external data", "license": "n/a"}],
                },
            });
            if let Some(d) = out.parent() { std::fs::create_dir_all(d)?; }
            std::fs::write(&out, serde_json::to_string_pretty(&doc)?)?;
            println!("wrote {}", out.display());
        }
        Cmd::RankTier { seed, out } => {
            let started = std::time::SystemTime::now();
            let t0 = std::time::Instant::now();
            let mut sep = serde_json::Map::new();
            let mut contig = serde_json::Map::new();
            let mut ntiers = serde_json::Map::new();
            for n in ranktier::ITEMS {
                let (s, c, t) = ranktier::run(seed, n, ranktier::REPS);
                sep.insert(format!("n{n}"), serde_json::json!(s));
                contig.insert(format!("n{n}"), serde_json::json!(c));
                ntiers.insert(format!("n{n}"), serde_json::json!(t));
            }
            let secs = started.duration_since(std::time::UNIX_EPOCH)?.as_secs() as i64;
            let doc = serde_json::json!({
                "tier_separated_true_pair_share": sep,
                "tier_contiguous_share": contig,
                "mean_tier_count": ntiers,
                "design": {"replications": ranktier::REPS, "models": ranktier::MODELS,
                    "items": ranktier::ITEMS, "bootstrap_resamples": ranktier::BOOT,
                    "accuracy_ladder": "0.50 to 0.68 in steps of 0.02",
                    "note": "each model answers each item independently; item bootstrap shared across models; rank 1 is the highest bootstrap score with ties counted as the mean of the tied ranks; the interval is the 10th to 90th percentile of the resampled ranks; models sorted by observed score (ties by index) are chained into one tier while each next interval overlaps the previous model's interval; separated share is the share of the 9 true adjacent ladder pairs in different tiers; contiguous share is the share of tiers whose members are consecutive on the true ladder; all means are over replications"},
                "provenance": {
                    "started_at": format!("{}:{:02}Z", dashboard::fmt_utc(secs).trim_end_matches(" UTC").replace(' ', "T"), secs.rem_euclid(60)),
                    "seeds": [seed],
                    "command": format!("cargo run --locked -q --release -- rank-tier --seed {seed} --out {}", out.display()),
                    "hardware": "cpu",
                    "wall_s": t0.elapsed().as_secs_f64(),
                    "data_sources": [{"url": "synthetic: seeded simulation, no external data", "license": "n/a"}],
                },
            });
            if let Some(d) = out.parent() { std::fs::create_dir_all(d)?; }
            std::fs::write(&out, serde_json::to_string_pretty(&doc)?)?;
            println!("wrote {}", out.display());
        }
        Cmd::PenaltyRank { seed, out } => {
            let started = std::time::SystemTime::now();
            let t0 = std::time::Instant::now();
            let shares = penaltyrank::run(seed, penaltyrank::ITEMS, penaltyrank::REPS);
            let mut res = serde_json::Map::new();
            for (i, (tag, _)) in penaltyrank::LAMBDAS.iter().enumerate() {
                res.insert(format!("lambda_{tag}"), serde_json::json!(shares[i]));
            }
            let secs = started.duration_since(std::time::UNIX_EPOCH)?.as_secs() as i64;
            let doc = serde_json::json!({
                "reversal_share_by_lambda": res,
                "design": {"replications": penaltyrank::REPS, "models": penaltyrank::MODELS,
                    "items": penaltyrank::ITEMS,
                    "accuracy_when_answering": "0.70 to 0.88 in 10 equal steps",
                    "answer_rate": "1.00 to 0.55 in 10 equal steps",
                    "lambda_grid": ["0", "0.25", "0.5", "1", "2"],
                    "note": "each model answers each item with its answer rate and, when answering, is right with its accuracy-when-answering; score is right count minus lambda times wrong count, abstentions score zero; the same draws are scored at every lambda; a pair is reversed when its strict order at lambda is opposite to its strict order at lambda 0 (a tie at either lambda is not counted as a reversal); share is over all 45 pairs and replications"},
                "provenance": {
                    "started_at": format!("{}:{:02}Z", dashboard::fmt_utc(secs).trim_end_matches(" UTC").replace(' ', "T"), secs.rem_euclid(60)),
                    "seeds": [seed],
                    "command": format!("cargo run --locked -q --release -- penalty-rank --seed {seed} --out {}", out.display()),
                    "hardware": "cpu",
                    "wall_s": t0.elapsed().as_secs_f64(),
                    "data_sources": [{"url": "synthetic: seeded simulation, no external data", "license": "n/a"}],
                },
            });
            if let Some(d) = out.parent() { std::fs::create_dir_all(d)?; }
            std::fs::write(&out, serde_json::to_string_pretty(&doc)?)?;
            println!("wrote {}", out.display());
        }
        Cmd::AdaptiveAlloc { seed, out } => {
            let started = std::time::SystemTime::now();
            let t0 = std::time::Instant::now();
            let mut uni = serde_json::Map::new();
            let mut ada = serde_json::Map::new();
            let mut gain = serde_json::Map::new();
            for b in adaptivealloc::BUDGETS {
                let (u, a) = adaptivealloc::run(seed, b, adaptivealloc::REPS);
                uni.insert(format!("correct_order_uniform_n{b}"), serde_json::json!(u));
                ada.insert(format!("correct_order_adaptive_n{b}"), serde_json::json!(a));
                gain.insert(format!("correct_order_gain_n{b}"), serde_json::json!(a - u));
            }
            let mut res = gain;
            res.extend(uni);
            res.extend(ada);
            let secs = started.duration_since(std::time::UNIX_EPOCH)?.as_secs() as i64;
            let doc = serde_json::json!({
                "adaptive_alloc": res,
                "design": {"replications": adaptivealloc::REPS, "models": adaptivealloc::MODELS,
                    "items": adaptivealloc::ITEMS, "accuracy_ladder": "0.40 to 0.70 in 10 equal steps",
                    "item_concentration": 2.0, "pilot_share": 0.2, "budgets_runs_per_model": adaptivealloc::BUDGETS,
                    "note": "per-item success is Beta(mean = model accuracy, concentration 2) drawn per model and item; uniform spends the budget evenly over items; adaptive spends 20% evenly, then allocates the rest in proportion to the smoothed pilot item variance (c+0.5)/(r+1) times its complement; the model score is the mean of per-item means; a pair is correctly ordered when the estimated order matches the order of the realised mean per-item success; share is over all 45 pairs and replications"},
                "provenance": {
                    "started_at": format!("{}:{:02}Z", dashboard::fmt_utc(secs).trim_end_matches(" UTC").replace(' ', "T"), secs.rem_euclid(60)),
                    "seeds": [seed],
                    "command": format!("cargo run --locked -q --release -- adaptive-alloc --seed {seed} --out {}", out.display()),
                    "hardware": "cpu",
                    "wall_s": t0.elapsed().as_secs_f64(),
                    "data_sources": [{"url": "synthetic: seeded simulation, no external data", "license": "n/a"}],
                },
            });
            if let Some(d) = out.parent() { std::fs::create_dir_all(d)?; }
            std::fs::write(&out, serde_json::to_string_pretty(&doc)?)?;
            println!("wrote {}", out.display());
        }
        Cmd::WinnerSet { seed, out } => {
            let started = std::time::SystemTime::now();
            let t0 = std::time::Instant::now();
            let mut size = serde_json::Map::new();
            let mut incl = serde_json::Map::new();
            for n in winnerset::ITEMS {
                let (sz, hit) = winnerset::run(seed, n, winnerset::REPS);
                size.insert(format!("mean_set_size_n{n}"), serde_json::json!(sz));
                incl.insert(format!("best_inclusion_n{n}"), serde_json::json!(hit));
            }
            let secs = started.duration_since(std::time::UNIX_EPOCH)?.as_secs() as i64;
            let doc = serde_json::json!({
                "winner_set": size,
                "best_inclusion": incl,
                "design": {"replications": winnerset::REPS, "bootstrap_resamples": winnerset::BOOT,
                    "models": winnerset::MODELS, "accuracy_ladder": "0.60 to 0.69 in steps of 0.01",
                    "outcome_correlation": winnerset::RHO, "item_counts": winnerset::ITEMS,
                    "note": "each item is shared with probability outcome_correlation (all models read one uniform) else independent; critical value is the 95% quantile of the largest centred pairwise accuracy difference over paired bootstrap resamples; model m is in the set when no model beats it by more than the critical value; inclusion is for the true best model (0.69)"},
                "provenance": {
                    "started_at": format!("{}:{:02}Z", dashboard::fmt_utc(secs).trim_end_matches(" UTC").replace(' ', "T"), secs.rem_euclid(60)),
                    "seeds": [seed],
                    "command": format!("cargo run --locked -q --release -- winner-set --seed {seed} --out {}", out.display()),
                    "hardware": "cpu",
                    "wall_s": t0.elapsed().as_secs_f64(),
                    "data_sources": [{"url": "synthetic: seeded simulation, no external data", "license": "n/a"}],
                },
            });
            if let Some(d) = out.parent() { std::fs::create_dir_all(d)?; }
            std::fs::write(&out, serde_json::to_string_pretty(&doc)?)?;
            println!("wrote {}", out.display());
        }
        Cmd::ServingFlip { seed, out } => {
            let started = std::time::SystemTime::now();
            let t0 = std::time::Instant::now();
            let mut gain = serde_json::Map::new();
            let mut flag = serde_json::Map::new();
            for n in servingflip::ITEMS {
                let (g, f) = servingflip::run(seed, n, servingflip::REPS);
                gain.insert(n.to_string(), serde_json::json!(g));
                flag.insert(n.to_string(), serde_json::json!(f));
            }
            let secs = started.duration_since(std::time::UNIX_EPOCH)?.as_secs() as i64;
            let doc = serde_json::json!({
                "summary": {
                    "false_gain_rate_2pt": gain["500"],
                    "false_gain_rate_2pt_n5000": gain["5000"],
                    "mcnemar_flag_rate_n500": flag["500"],
                },
                "false_gain_rate_by_items": gain,
                "mcnemar_flag_rate_by_items": flag,
                "design": {"replications": servingflip::REPS, "accuracy_both_configs": servingflip::ACC,
                    "discordance": servingflip::DISC, "min_gain": servingflip::GAIN,
                    "note": "one model, no true difference between configs; each item is discordant with probability discordance and direction is a fair coin; a false gain is A minus B accuracy of at least min_gain; McNemar is exact two-sided at alpha 0.05"},
                "provenance": {
                    "started_at": format!("{}:{:02}Z", dashboard::fmt_utc(secs).trim_end_matches(" UTC").replace(' ', "T"), secs.rem_euclid(60)),
                    "seeds": [seed],
                    "command": format!("cargo run --locked -q --release -- serving-flip --seed {seed} --out {}", out.display()),
                    "hardware": "cpu",
                    "wall_s": t0.elapsed().as_secs_f64(),
                    "data_sources": [{"url": "synthetic: seeded simulation, no external data", "license": "n/a"}],
                },
            });
            if let Some(d) = out.parent() { std::fs::create_dir_all(d)?; }
            std::fs::write(&out, serde_json::to_string_pretty(&doc)?)?;
            println!("wrote {}", out.display());
        }
        Cmd::SubsetRank { seed, out } => {
            let started = std::time::SystemTime::now();
            let t0 = std::time::Instant::now();
            let mut m = serde_json::Map::new();
            for n in subsetrank::SIZES {
                m.insert(format!("correct_order_n{n}_gap2"), serde_json::json!(subsetrank::correct_order(seed, n, subsetrank::REPS)));
            }
            let secs = started.duration_since(std::time::UNIX_EPOCH)?.as_secs() as i64;
            let doc = serde_json::json!({
                "subset_rank": m,
                "design": {"replications": subsetrank::REPS, "items": subsetrank::ITEMS,
                    "subset_sizes": subsetrank::SIZES, "accuracy_a": subsetrank::PA, "accuracy_b": subsetrank::PB,
                    "item_correlation": subsetrank::RHO,
                    "note": "one fixed benchmark with exact totals 1200 and 1160 correct, phi near item_correlation; random subsets without replacement; correct order means A strictly ahead of B on the subset, ties count as incorrect"},
                "provenance": {
                    "started_at": format!("{}:{:02}Z", dashboard::fmt_utc(secs).trim_end_matches(" UTC").replace(' ', "T"), secs.rem_euclid(60)),
                    "seeds": [seed],
                    "command": format!("cargo run --locked -q -- subset-rank --seed {seed} --out {}", out.display()),
                    "hardware": "cpu",
                    "wall_s": t0.elapsed().as_secs_f64(),
                    "data_sources": [{"url": "synthetic: seeded simulation, no external data", "license": "n/a"}],
                },
            });
            if let Some(d) = out.parent() { std::fs::create_dir_all(d)?; }
            std::fs::write(&out, serde_json::to_string_pretty(&doc)?)?;
            println!("wrote {}", out.display());
        }
        Cmd::RoganGladen { seed, out } => {
            let started = std::time::SystemTime::now();
            let t0 = std::time::Instant::now();
            let mut m: std::collections::BTreeMap<&str, serde_json::Map<String, serde_json::Value>> =
                Default::default();
            for (pn, prev) in rogangladen::PREVS {
                for n_cal in rogangladen::CALS {
                    let c = rogangladen::run(seed, prev, n_cal);
                    let key = format!("n_cal{n_cal}_prev{pn}");
                    for (name, v) in [
                        ("raw", c.raw_cov),
                        ("corrected", c.cor_cov),
                        ("raw_bias", c.raw_bias),
                        ("corrected_bias", c.cor_bias),
                        ("estimate_out_of_range", c.out_of_range),
                    ] {
                        m.entry(name).or_default().insert(key.clone(), serde_json::json!(v));
                    }
                }
            }
            let secs = started.duration_since(std::time::UNIX_EPOCH)?.as_secs() as i64;
            let doc = serde_json::json!({
                "coverage": {"raw": m["raw"], "corrected": m["corrected"]},
                "bias": {"raw": m["raw_bias"], "corrected": m["corrected_bias"]},
                "out_of_range_share": m["estimate_out_of_range"],
                "design": {"replications": rogangladen::REPS, "test_items": rogangladen::N,
                    "sensitivity": rogangladen::SE, "specificity": rogangladen::SP,
                    "calibration": "n_cal items per class, sensitivity and specificity re-estimated each draw",
                    "interval": "delta method including calibration uncertainty, estimate and interval clipped to [0,1]; out-of-range share counts the unclipped estimate",
                    "raw_interval": "Wald on the judge-flagged rate"},
                "provenance": {
                    "started_at": format!("{}:{:02}Z", dashboard::fmt_utc(secs).trim_end_matches(" UTC").replace(' ', "T"), secs.rem_euclid(60)),
                    "seeds": [seed],
                    "command": format!("cargo run --locked -q --release -- rogan-gladen --seed {seed} --out {}", out.display()),
                    "hardware": "cpu",
                    "wall_s": t0.elapsed().as_secs_f64(),
                    "data_sources": [{"url": "synthetic: seeded simulation, no external data", "license": "MIT"}],
                },
            });
            if let Some(d) = out.parent() { std::fs::create_dir_all(d)?; }
            std::fs::write(&out, serde_json::to_string_pretty(&doc)?)?;
            println!("wrote {}", out.display());
        }
        Cmd::RunGateFlip { seed, out } => {
            let started = std::time::SystemTime::now();
            let t0 = std::time::Instant::now();
            let mut share = serde_json::Map::new();
            for k in rungateflip::KS {
                share.insert(k.to_string(), serde_json::json!(rungateflip::run(seed, k)));
            }
            let secs = started.duration_since(std::time::UNIX_EPOCH)?.as_secs() as i64;
            let doc = serde_json::json!({
                "verdict_flip": {"share_at_k": share},
                "design": {"replications": rungateflip::REPS, "tasks": rungateflip::TASKS,
                    "task_success": "Beta, mean 0.7, concentration 2",
                    "run": "one whole-agent run attempts every task once; score is the pass rate",
                    "gate": "k-run average >= pool mean of per-task success - 0.02",
                    "k": rungateflip::KS},
                "provenance": {
                    "started_at": format!("{}:{:02}Z", dashboard::fmt_utc(secs).trim_end_matches(" UTC").replace(' ', "T"), secs.rem_euclid(60)),
                    "seeds": [seed],
                    "command": format!("cargo run --locked -q --release -- run-gate-flip --seed {seed} --out {}", out.display()),
                    "hardware": "cpu",
                    "wall_s": t0.elapsed().as_secs_f64(),
                    "data_sources": [{"url": "synthetic: seeded simulation, no external data", "license": "MIT"}],
                },
            });
            if let Some(d) = out.parent() { std::fs::create_dir_all(d)?; }
            std::fs::write(&out, serde_json::to_string_pretty(&doc)?)?;
            println!("wrote {}", out.display());
        }
        Cmd::OverlapRule { seed, out } => {
            let started = std::time::SystemTime::now();
            let t0 = std::time::Instant::now();
            let (mut pooled, mut boot) = (serde_json::Map::new(), serde_json::Map::new());
            for t in overlaprule::TRIALS {
                let (p, b) = overlaprule::run(seed, t);
                pooled.insert(format!("trials_{t}"), serde_json::json!(p));
                boot.insert(format!("trials_{t}"), serde_json::json!(b));
            }
            let secs = started.duration_since(std::time::UNIX_EPOCH)?.as_secs() as i64;
            let doc = serde_json::json!({
                "summary": {"false_separation_rate_by_rule": {"pooled_beta": pooled, "clustered_bootstrap": boot}},
                "design": {"replications": overlaprule::REPS, "tasks": passhat::TASKS,
                    "trials_per_task": overlaprule::TRIALS, "bootstrap_resamples": overlaprule::BOOT,
                    "task_success": "Beta, mean 0.7, concentration 2, both systems drawn from the same distribution, independent task draws",
                    "pooled_beta": "Beta(1+successes, 1+failures) 95% equal-tailed credible interval per system over all trials; separated iff intervals do not overlap",
                    "clustered_bootstrap": "95% percentile interval of the task-resampled mean success per system; separated iff intervals do not overlap"},
                "provenance": {
                    "started_at": format!("{}:{:02}Z", dashboard::fmt_utc(secs).trim_end_matches(" UTC").replace(' ', "T"), secs.rem_euclid(60)),
                    "seeds": [seed],
                    "command": format!("cargo run --locked -q -- overlap-rule --seed {seed} --out {}", out.display()),
                    "hardware": "cpu",
                    "wall_s": t0.elapsed().as_secs_f64(),
                    "data_sources": [{"url": "synthetic: seeded simulation, no external data", "license": "MIT"}],
                },
            });
            if let Some(d) = out.parent() { std::fs::create_dir_all(d)?; }
            std::fs::write(&out, serde_json::to_string_pretty(&doc)?)?;
            println!("wrote {}", out.display());
        }
        Cmd::TieFlip { seed, out } => {
            let started = std::time::SystemTime::now();
            let t0 = std::time::Instant::now();
            let (mut flip, mut tie, mut first) = (serde_json::Map::new(), serde_json::Map::new(), serde_json::Map::new());
            for w in tieflip::WIDTHS {
                let r = tieflip::run(seed, w);
                flip.insert(format!("{w:?}"), serde_json::json!(r.flip));
                tie.insert(format!("{w:?}"), serde_json::json!(r.tie));
                first.insert(format!("{w:?}"), serde_json::json!(r.first));
            }
            let secs = started.duration_since(std::time::UNIX_EPOCH)?.as_secs() as i64;
            let doc = serde_json::json!({
                "summary": {"flip_rate_by_tie_width": flip, "tie_rate_by_tie_width": tie,
                    "first_position_pick_rate_by_tie_width": first},
                "design": {"replications": tieflip::REPS, "pairs": tieflip::PAIRS,
                    "tie_widths": tieflip::WIDTHS, "position_bias": tieflip::BIAS,
                    "noise_sd": tieflip::NOISE, "true_margin": "standard normal",
                    "judge": "score = margin +/- bias + noise; first-shown gets +bias; |score| <= width is a tie, else the sign picks the winner",
                    "flip": "share of pairs where both order verdicts are decisive and name different answers as the winner",
                    "tie_rate": "share of verdicts that are ties",
                    "first_position_pick_rate": "share of decisive verdicts naming the first-shown answer"},
                "provenance": {
                    "started_at": format!("{}:{:02}Z", dashboard::fmt_utc(secs).trim_end_matches(" UTC").replace(' ', "T"), secs.rem_euclid(60)),
                    "seeds": [seed],
                    "command": format!("cargo run --locked -q -- tie-flip --seed {seed} --out {}", out.display()),
                    "hardware": "cpu",
                    "wall_s": t0.elapsed().as_secs_f64(),
                    "data_sources": [{"url": "synthetic: seeded simulation, no external data", "license": "MIT"}],
                },
            });
            if let Some(d) = out.parent() { std::fs::create_dir_all(d)?; }
            std::fs::write(&out, serde_json::to_string_pretty(&doc)?)?;
            println!("wrote {}", out.display());
        }
        Cmd::GateFlip { seed, out } => {
            let started = std::time::SystemTime::now();
            let t0 = std::time::Instant::now();
            let (mut flip, mut pass) = (serde_json::Map::new(), serde_json::Map::new());
            for o in gateflip::OFFSETS {
                let (f, p) = gateflip::run(seed, o);
                flip.insert(format!("{o:?}"), serde_json::json!(f));
                pass.insert(format!("{o:?}"), serde_json::json!(p));
            }
            let at_pool = flip["0.0"].clone();
            let secs = started.duration_since(std::time::UNIX_EPOCH)?.as_secs() as i64;
            let doc = serde_json::json!({
                "gate_verdict": {"flip_fraction_at_threshold": at_pool,
                    "flip_fraction_by_threshold_offset": flip,
                    "gate_pass_rate_by_threshold_offset": pass},
                "design": {"replications": gateflip::REPS, "items": gateflip::ITEMS,
                    "true_pass_rate": 0.7, "item_flip_probability": gateflip::FLIP_P,
                    "threshold_offsets_below_pool_pass_rate": gateflip::OFFSETS,
                    "gate": "passes when the judged pass rate is at least the threshold",
                    "flip_fraction": "share of pools whose gate verdict differs between two independent re-judgings of the same outputs"},
                "provenance": {
                    "started_at": format!("{}:{:02}Z", dashboard::fmt_utc(secs).trim_end_matches(" UTC").replace(' ', "T"), secs.rem_euclid(60)),
                    "seeds": [seed],
                    "command": format!("cargo run --locked -q --release -- gate-flip --seed {seed} --out {}", out.display()),
                    "hardware": "cpu",
                    "wall_s": t0.elapsed().as_secs_f64(),
                    "data_sources": [{"url": "synthetic: seeded simulation, no external data", "license": "MIT"}],
                },
            });
            if let Some(d) = out.parent() { std::fs::create_dir_all(d)?; }
            std::fs::write(&out, serde_json::to_string_pretty(&doc)?)?;
            println!("wrote {}", out.display());
        }
        Cmd::KappaGap { seed, out } => {
            let started = std::time::SystemTime::now();
            let t0 = std::time::Instant::now();
            let mut by = serde_json::Map::new();
            for b in kappagap::BASE_RATES {
                let (raw, kappa) = kappagap::run(seed, b);
                by.insert(format!("{b}"), serde_json::json!({
                    "mean_raw_agreement": raw, "mean_kappa": kappa, "mean_gap": raw - kappa}));
            }
            let secs = started.duration_since(std::time::UNIX_EPOCH)?.as_secs() as i64;
            let doc = serde_json::json!({
                "kappa_by_base_rate": by,
                "design": {"replications": kappagap::REPS, "items": kappagap::ITEMS,
                    "rater_accuracy": kappagap::ACC, "base_rates": kappagap::BASE_RATES,
                    "raters": "two independent binary raters, each correct with the stated accuracy"},
                "provenance": {
                    "started_at": format!("{}:{:02}Z", dashboard::fmt_utc(secs).trim_end_matches(" UTC").replace(' ', "T"), secs.rem_euclid(60)),
                    "seeds": [seed],
                    "command": format!("cargo run --locked -q --release -- kappa-gap --seed {seed} --out {}", out.display()),
                    "hardware": "cpu",
                    "wall_s": t0.elapsed().as_secs_f64(),
                    "data_sources": [{"url": "synthetic: seeded simulation, no external data", "license": "MIT"}],
                },
            });
            if let Some(d) = out.parent() { std::fs::create_dir_all(d)?; }
            std::fs::write(&out, serde_json::to_string_pretty(&doc)?)?;
            println!("wrote {}", out.display());
        }
        Cmd::PassHatCross { seed, out } => {
            let started = std::time::SystemTime::now();
            let t0 = std::time::Instant::now();
            let model = passhatcross::run(seed);
            let first = (0..model.len()).find(|&i| model[i] < passhatcross::FLOOR).map(|i| i + 1);
            let by_k: serde_json::Map<String, serde_json::Value> =
                model.iter().enumerate().map(|(i, v)| ((i + 1).to_string(), serde_json::json!(v))).collect();
            let secs = started.duration_since(std::time::UNIX_EPOCH)?.as_secs() as i64;
            let doc = serde_json::json!({
                "summary": {"first_k_model_below_floor": first, "floor": passhatcross::FLOOR,
                    "model_pass_hat_by_k": by_k, "margin_at_k1": model[0] - passhatcross::FLOOR},
                "design": {"replications": passhatcross::REPS, "tasks": passhat::TASKS,
                    "trials": passhat::TRIALS, "k": "1 to 8",
                    "task_success": "Beta, mean 0.7, concentration 2",
                    "floor": "constant responder passing 0.38 of tasks on every trial, so its pass^k is 0.38 at every k"},
                "provenance": {
                    "started_at": format!("{}:{:02}Z", dashboard::fmt_utc(secs).trim_end_matches(" UTC").replace(' ', "T"), secs.rem_euclid(60)),
                    "seeds": [seed],
                    "command": format!("cargo run --locked -q --release -- pass-hat-cross --seed {seed} --out {}", out.display()),
                    "hardware": "cpu",
                    "wall_s": t0.elapsed().as_secs_f64(),
                    "data_sources": [{"url": "synthetic: seeded simulation, no external data", "license": "MIT"}],
                },
            });
            if let Some(d) = out.parent() { std::fs::create_dir_all(d)?; }
            std::fs::write(&out, serde_json::to_string_pretty(&doc)?)?;
            println!("wrote {}", out.display());
        }
        Cmd::PassHatCrossgrid { seed, out } => {
            let started = std::time::SystemTime::now();
            let t0 = std::time::Instant::now();
            let mut first = serde_json::Map::new();
            let mut by_k = serde_json::Map::new();
            for c in passhatcross::CONCS {
                let model = passhatcross::run_conc(seed, c);
                let f = (0..model.len()).find(|&i| model[i] < passhatcross::FLOOR).map(|i| i + 1);
                first.insert(format!("c{c}"), serde_json::json!(f));
                by_k.insert(format!("c{c}"), serde_json::json!(model));
            }
            let diff = match (first["c2"].as_u64(), first["c32"].as_u64()) {
                (Some(a), Some(b)) => serde_json::json!(a as i64 - b as i64),
                _ => serde_json::Value::Null,
            };
            let secs = started.duration_since(std::time::UNIX_EPOCH)?.as_secs() as i64;
            let doc = serde_json::json!({
                "summary": {"first_k_below_floor": first, "crossover_gap_c2_minus_c32": diff,
                    "floor": passhatcross::FLOOR, "model_pass_hat_by_k": by_k},
                "design": {"replications": passhatcross::REPS, "tasks": passhat::TASKS,
                    "trials": passhat::TRIALS, "k": "1 to 8", "concentrations": passhatcross::CONCS,
                    "task_success": "Beta, mean 0.7, concentration 2, 8 or 32",
                    "floor": "constant responder passing 0.38 of tasks on every trial, so its pass^k is 0.38 at every k"},
                "provenance": {
                    "started_at": format!("{}:{:02}Z", dashboard::fmt_utc(secs).trim_end_matches(" UTC").replace(' ', "T"), secs.rem_euclid(60)),
                    "seeds": [seed],
                    "command": format!("cargo run --locked -q --release -- pass-hat-crossgrid --seed {seed} --out {}", out.display()),
                    "hardware": "cpu",
                    "wall_s": t0.elapsed().as_secs_f64(),
                    "data_sources": [{"url": "synthetic: seeded simulation, no external data", "license": "MIT"}],
                },
            });
            if let Some(d) = out.parent() { std::fs::create_dir_all(d)?; }
            std::fs::write(&out, serde_json::to_string_pretty(&doc)?)?;
            println!("wrote {}", out.display());
        }
        Cmd::PassHatRuns { seed, out } => {
            let started = std::time::SystemTime::now();
            let t0 = std::time::Instant::now();
            let mut share = serde_json::Map::new();
            for n in passhatruns::RUNS {
                share.insert(n.to_string(), serde_json::json!(passhatruns::run(seed, n)));
            }
            let first = share[&passhatruns::RUNS[0].to_string()].as_f64().unwrap();
            let last = share[&passhatruns::RUNS[4].to_string()].as_f64().unwrap();
            let secs = started.duration_since(std::time::UNIX_EPOCH)?.as_secs() as i64;
            let doc = serde_json::json!({
                "summary": {"sign_flip_share_by_runs": share, "drop_4_to_64": first - last},
                "design": {"replications": passhatruns::REPS, "tasks": passhatruns::TASKS,
                    "runs_per_task": passhatruns::RUNS, "k": passhatruns::K,
                    "task_success": "Beta, concentration 2; better model mean 0.7, worse model mean 0.65, independent pools",
                    "wrong_sign": "worse model's pass^4 estimate is at least the better model's"},
                "provenance": {
                    "started_at": format!("{}:{:02}Z", dashboard::fmt_utc(secs).trim_end_matches(" UTC").replace(' ', "T"), secs.rem_euclid(60)),
                    "seeds": [seed],
                    "command": format!("cargo run --locked -q --release -- pass-hat-runs --seed {seed} --out {}", out.display()),
                    "hardware": "cpu",
                    "wall_s": t0.elapsed().as_secs_f64(),
                    "data_sources": [{"url": "synthetic: seeded simulation, no external data", "license": "MIT"}],
                },
            });
            if let Some(d) = out.parent() { std::fs::create_dir_all(d)?; }
            std::fs::write(&out, serde_json::to_string_pretty(&doc)?)?;
            println!("wrote {}", out.display());
        }
        Cmd::PassHatWidth { seed, out } => {
            let started = std::time::SystemTime::now();
            let t0 = std::time::Instant::now();
            let mut grid = Vec::new();
            for n in passhatwidth::TASKS {
                for k in passhatwidth::KS {
                    let (w, m) = passhatwidth::run(seed, n, k);
                    grid.push(serde_json::json!({
                        "tasks": n, "k": k, "interval_width": w, "misorder_share": m,
                        "true_gap": passhatwidth::true_pass(0.7, k) - passhatwidth::true_pass(passhatwidth::WORSE_MEAN, k),
                    }));
                }
            }
            let secs = started.duration_since(std::time::UNIX_EPOCH)?.as_secs() as i64;
            let doc = serde_json::json!({
                "grid": grid,
                "design": {"replications": passhatwidth::REPS, "bootstrap": passhatwidth::BOOT,
                    "tasks": passhatwidth::TASKS, "k_order": passhatwidth::KS,
                    "attempts_per_task": passhatwidth::TRIALS,
                    "task_success": "Beta, concentration 2; better model mean 0.7, worse model mean 0.65",
                    "interval": "percentile 95% interval over task-resampled pass^k",
                    "misorder": "share of draws where the worse model's pass^k estimate is at least the better model's, independent task pools"},
                "provenance": {
                    "started_at": format!("{}:{:02}Z", dashboard::fmt_utc(secs).trim_end_matches(" UTC").replace(' ', "T"), secs.rem_euclid(60)),
                    "seeds": [seed],
                    "command": format!("cargo run --locked -q --release -- pass-hat-width --seed {seed} --out {}", out.display()),
                    "hardware": "cpu",
                    "wall_s": t0.elapsed().as_secs_f64(),
                    "data_sources": [{"url": "synthetic: seeded simulation, no external data", "license": "MIT"}],
                },
            });
            if let Some(d) = out.parent() { std::fs::create_dir_all(d)?; }
            std::fs::write(&out, serde_json::to_string_pretty(&doc)?)?;
            println!("wrote {}", out.display());
        }
        Cmd::PipelineCoverage { seed, out } => {
            let started = std::time::SystemTime::now();
            let t0 = std::time::Instant::now();
            let (mut single, mut multi) = (serde_json::Map::new(), serde_json::Map::new());
            for n in pipelinecov::ITEMS {
                let (a, b) = pipelinecov::run(seed, n);
                single.insert(format!("n{n}"), serde_json::json!(a));
                multi.insert(format!("n{n}"), serde_json::json!(b));
            }
            let secs = started.duration_since(std::time::UNIX_EPOCH)?.as_secs() as i64;
            let doc = serde_json::json!({
                "coverage_single_pipeline": single,
                "coverage_t5_pipelines": multi,
                "design": {"replications": pipelinecov::REPS, "pipelines": pipelinecov::PIPELINES,
                    "pipeline_offset_sd": pipelinecov::SD, "true_mean": pipelinecov::MU,
                    "items": pipelinecov::ITEMS,
                    "single": "Wald interval on the first pipeline's item mean",
                    "multi": "t interval (4 df) over 5 pipeline means"},
                "provenance": {
                    "started_at": format!("{}:{:02}Z", dashboard::fmt_utc(secs).trim_end_matches(" UTC").replace(' ', "T"), secs.rem_euclid(60)),
                    "seeds": [seed],
                    "command": format!("cargo run --locked -q --release -- pipeline-coverage --seed {seed} --out {}", out.display()),
                    "hardware": "cpu",
                    "wall_s": t0.elapsed().as_secs_f64(),
                    "data_sources": [{"url": "synthetic: seeded simulation, no external data", "license": "MIT"}],
                },
            });
            if let Some(d) = out.parent() { std::fs::create_dir_all(d)?; }
            std::fs::write(&out, serde_json::to_string_pretty(&doc)?)?;
            println!("wrote {}", out.display());
        }
        Cmd::PassHatCorr { seed, out } => {
            let started = std::time::SystemTime::now();
            let t0 = std::time::Instant::now();
            let mut gaps = serde_json::Map::new();
            for rho in passhatcorr::RHOS {
                let g = passhatcorr::run(seed, rho);
                let by_k: serde_json::Map<String, serde_json::Value> = g.iter().enumerate()
                    .map(|(i, x)| (format!("k_{}", i + 1), serde_json::json!({"mean_gap": x}))).collect();
                gaps.insert(format!("rho_{rho}"), serde_json::Value::Object(by_k));
            }
            let secs = started.duration_since(std::time::UNIX_EPOCH)?.as_secs() as i64;
            let doc = serde_json::json!({
                "gap_by_correlation": gaps,
                "design": {"replications": passhatcorr::REPS, "tasks": passhat::TASKS,
                    "trials_per_task": passhat::TRIALS, "task_success": passhatcorr::P,
                    "rho": passhatcorr::RHOS,
                    "attempt": "copies the per-task latent bit with probability rho, else a fresh draw at 0.7",
                    "gap": "tau-bench pass^k minus p^k from the pool's observed mean"},
                "provenance": {
                    "started_at": format!("{}:{:02}Z", dashboard::fmt_utc(secs).trim_end_matches(" UTC").replace(' ', "T"), secs.rem_euclid(60)),
                    "seeds": [seed],
                    "command": format!("cargo run --locked -q --release -- pass-hat-corr --seed {seed} --out {}", out.display()),
                    "hardware": "cpu",
                    "wall_s": t0.elapsed().as_secs_f64(),
                    "data_sources": [{"url": "synthetic: seeded simulation, no external data", "license": "MIT"}],
                },
            });
            if let Some(d) = out.parent() { std::fs::create_dir_all(d)?; }
            std::fs::write(&out, serde_json::to_string_pretty(&doc)?)?;
            println!("wrote {}", out.display());
        }
        Cmd::PassHatCi { seed, out } => {
            let started = std::time::SystemTime::now();
            let t0 = std::time::Instant::now();
            let (run, task) = passhatci::run(seed);
            let by_k = |v: &[f64]| -> serde_json::Map<String, serde_json::Value> {
                passhatci::KS.iter().zip(v).map(|(k, x)| (format!("k{k}"), serde_json::json!(x))).collect()
            };
            let secs = started.duration_since(std::time::UNIX_EPOCH)?.as_secs() as i64;
            let doc = serde_json::json!({
                "coverage": {"run_bootstrap": by_k(&run), "task_bootstrap": by_k(&task)},
                "design": {"replications": passhatci::REPS, "bootstrap_resamples": passhatci::BOOT,
                    "tasks": passhat::TASKS, "attempts_per_task": passhat::TRIALS,
                    "task_success": "Beta, mean 0.7, concentration 2", "k": passhatci::KS,
                    "interval": "95% percentile",
                    "run_bootstrap": "resamples the 8 attempt rounds with replacement",
                    "task_bootstrap": "resamples tasks with replacement",
                    "truth": "pool mean of q^k over the drawn per-task success rates"},
                "provenance": {
                    "started_at": format!("{}:{:02}Z", dashboard::fmt_utc(secs).trim_end_matches(" UTC").replace(' ', "T"), secs.rem_euclid(60)),
                    "seeds": [seed],
                    "command": format!("cargo run --locked -q --release -- pass-hat-ci --seed {seed} --out {}", out.display()),
                    "hardware": "cpu",
                    "wall_s": t0.elapsed().as_secs_f64(),
                    "data_sources": [{"url": "synthetic: seeded simulation, no external data", "license": "MIT"}],
                },
            });
            if let Some(d) = out.parent() { std::fs::create_dir_all(d)?; }
            std::fs::write(&out, serde_json::to_string_pretty(&doc)?)?;
            println!("wrote {}", out.display());
        }
        Cmd::PassHatFew { seed, out } => {
            let started = std::time::SystemTime::now();
            let t0 = std::time::Instant::now();
            let (run, task) = passhatfew::run(seed);
            let by_t = |v: &[f64]| -> serde_json::Map<String, serde_json::Value> {
                passhatfew::TASK_COUNTS.iter().zip(v).map(|(t, x)| (format!("t{t}_k4"), serde_json::json!(x))).collect()
            };
            let secs = started.duration_since(std::time::UNIX_EPOCH)?.as_secs() as i64;
            let doc = serde_json::json!({
                "coverage": {"run_bootstrap": by_t(&run), "task_bootstrap": by_t(&task)},
                "design": {"replications": passhatfew::REPS, "bootstrap_resamples": passhatfew::BOOT,
                    "tasks": passhatfew::TASK_COUNTS, "attempts_per_task": passhat::TRIALS,
                    "task_success": "Beta, mean 0.7, concentration 2", "k": passhatfew::K,
                    "interval": "95% percentile",
                    "run_bootstrap": "resamples the 8 attempt rounds with replacement",
                    "task_bootstrap": "resamples tasks with replacement",
                    "truth": "pool mean of q^4 over the drawn per-task success rates"},
                "provenance": {
                    "started_at": format!("{}:{:02}Z", dashboard::fmt_utc(secs).trim_end_matches(" UTC").replace(' ', "T"), secs.rem_euclid(60)),
                    "seeds": [seed],
                    "command": format!("cargo run --locked -q --release -- pass-hat-few --seed {seed} --out {}", out.display()),
                    "hardware": "cpu",
                    "wall_s": t0.elapsed().as_secs_f64(),
                    "data_sources": [{"url": "synthetic: seeded simulation, no external data", "license": "MIT"}],
                },
            });
            if let Some(d) = out.parent() { std::fs::create_dir_all(d)?; }
            std::fs::write(&out, serde_json::to_string_pretty(&doc)?)?;
            println!("wrote {}", out.display());
        }
        Cmd::PassHatFloor { seed, out } => {
            let started = std::time::SystemTime::now();
            let t0 = std::time::Instant::now();
            let (con, sto) = passhatfloor::run(seed);
            let first = passhatfloor::first_separation(&con, &sto);
            let by_k = |v: &[f64]| -> serde_json::Map<String, serde_json::Value> {
                v.iter().enumerate().map(|(i, x)| (format!("k{}", i + 1), serde_json::json!(x))).collect()
            };
            let secs = started.duration_since(std::time::UNIX_EPOCH)?.as_secs() as i64;
            let doc = serde_json::json!({
                "floor": {
                    "constant": {"pass_hat_k4": con[3], "pass_hat_k": by_k(&con)},
                    "stochastic": {"pass_hat_k4": sto[3], "pass_hat_k": by_k(&sto)},
                    "first_separation_k": first,
                },
                "design": {"replications": passhatfloor::REPS, "tasks": passhat::TASKS,
                    "trials_per_task": passhat::TRIALS, "pass_at_1": passhatfloor::P,
                    "constant": "each task passed on all trials with probability 0.4, else none",
                    "stochastic": "each trial passes independently with probability 0.4",
                    "separation_margin": passhatfloor::MARGIN},
                "provenance": {
                    "started_at": format!("{}:{:02}Z", dashboard::fmt_utc(secs).trim_end_matches(" UTC").replace(' ', "T"), secs.rem_euclid(60)),
                    "seeds": [seed],
                    "command": format!("cargo run --locked -q --release -- pass-hat-floor --seed {seed} --out {}", out.display()),
                    "hardware": "cpu",
                    "wall_s": t0.elapsed().as_secs_f64(),
                    "data_sources": [{"url": "synthetic: seeded simulation, no external data", "license": "MIT"}],
                },
            });
            if let Some(d) = out.parent() { std::fs::create_dir_all(d)?; }
            std::fs::write(&out, serde_json::to_string_pretty(&doc)?)?;
            println!("wrote {}", out.display());
        }
        Cmd::Dashboard { config, base, out } => render_dashboard(&config, &base, &out)?,
        Cmd::Manifest { paths, out, check } => {
            let fresh = build_manifest(&paths)?;
            if check {
                let old: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(&out)?)?;
                let empty = serde_json::Map::new();
                let old_map = old.get("sha256").and_then(|v| v.as_object()).unwrap_or(&empty);
                let new_map = fresh.get("sha256").and_then(|v| v.as_object()).unwrap_or(&empty);
                let mut diffs = Vec::new();
                for (k, v) in old_map {
                    match new_map.get(k) {
                        None => diffs.push(format!("missing: {k}")),
                        Some(nv) if nv != v => diffs.push(format!("changed: {k}")),
                        _ => {}
                    }
                }
                for k in new_map.keys() {
                    if !old_map.contains_key(k) {
                        diffs.push(format!("new: {k}"));
                    }
                }
                if diffs.is_empty() {
                    println!("manifest OK: {} files match", old_map.len());
                } else {
                    for d in &diffs {
                        println!("{d}");
                    }
                    std::process::exit(1);
                }
            } else {
                std::fs::write(&out, serde_json::to_string_pretty(&fresh)?)?;
                println!(
                    "wrote {} ({} files)",
                    out.display(),
                    fresh.get("n_files").and_then(|n| n.as_u64()).unwrap_or(0)
                );
            }
        }
    }
    Ok(())
}

mod passhatcross {
    use super::coverage::Rng;
    use super::passhat::{beta, pass_hat_k, MEAN, TASKS, TRIALS};

    pub const REPS: usize = 2000;
    pub const CONC: f64 = 2.0;
    pub const FLOOR: f64 = 0.38;
    pub const KMAX: usize = 8;
    pub const CONCS: [u32; 3] = [2, 8, 32];

    /// Mean estimated pass^k of the model for k = 1..=KMAX.
    pub fn run(seed: u64) -> Vec<f64> {
        run_conc(seed, CONC as u32)
    }

    /// Same as `run` at Beta concentration `conc`.
    pub fn run_conc(seed: u64, conc: u32) -> Vec<f64> {
        let mut rng = Rng(seed ^ 0x2099 ^ if conc == CONC as u32 { 0 } else { (conc as u64).wrapping_mul(0x9E37_79B9) });
        let mut tot = vec![0.0; KMAX];
        for _ in 0..REPS {
            let mut cs = Vec::with_capacity(TASKS);
            for _ in 0..TASKS {
                let q = beta(&mut rng, MEAN, conc as f64);
                cs.push((0..TRIALS).filter(|_| rng.unif() < q).count());
            }
            for (i, t) in tot.iter_mut().enumerate() {
                *t += pass_hat_k(&cs, TRIALS, i + 1);
            }
        }
        tot.iter().map(|t| t / REPS as f64).collect()
    }
}

mod passhatruns {
    use super::coverage::Rng;
    use super::passhat::{beta, pass_hat_k};

    pub const REPS: usize = 2000;
    pub const TASKS: usize = 50;
    pub const CONC: f64 = 2.0;
    pub const K: usize = 4;
    pub const BETTER: f64 = 0.70;
    pub const WORSE: f64 = 0.65;
    pub const RUNS: [usize; 5] = [4, 8, 16, 32, 64];

    /// Share of replications where the worse model's pass^k estimate is at
    /// least the better model's, independent task pools, `n` runs per task.
    pub fn run(seed: u64, n: usize) -> f64 {
        let mut rng = Rng(seed ^ (n as u64).wrapping_mul(0x9E37_79B9));
        let mut wrong = 0usize;
        for _ in 0..REPS {
            let mut est = [0.0; 2];
            for (i, mean) in [BETTER, WORSE].into_iter().enumerate() {
                let mut cs = Vec::with_capacity(TASKS);
                for _ in 0..TASKS {
                    let q = beta(&mut rng, mean, CONC);
                    cs.push((0..n).filter(|_| rng.unif() < q).count());
                }
                est[i] = pass_hat_k(&cs, n, K);
            }
            if est[1] >= est[0] {
                wrong += 1;
            }
        }
        wrong as f64 / REPS as f64
    }
}

mod tieflip {
    use super::coverage::Rng;

    pub const REPS: usize = 200;
    pub const PAIRS: usize = 500;
    pub const WIDTHS: [f64; 4] = [0.0, 0.25, 0.5, 1.0];
    pub const BIAS: f64 = 0.5;
    pub const NOISE: f64 = 0.5;

    pub struct Out { pub flip: f64, pub tie: f64, pub first: f64 }

    fn normal(rng: &mut Rng) -> f64 {
        let u1 = rng.unif().max(1e-12);
        let u2 = rng.unif();
        (-2.0 * u1.ln()).sqrt() * (2.0 * std::f64::consts::PI * u2).cos()
    }

    /// Verdict for a score: None is a tie, Some(true) means the score is positive.
    fn verdict(score: f64, width: f64) -> Option<bool> {
        if score.abs() <= width { None } else { Some(score > 0.0) }
    }

    pub fn run(seed: u64, width: f64) -> Out {
        let mut rng = Rng(seed ^ 0x5449_4546 ^ width.to_bits());
        let (mut flips, mut ties, mut dec, mut firsts) = (0usize, 0usize, 0usize, 0usize);
        let total = REPS * PAIRS;
        for _ in 0..total {
            let m = normal(&mut rng);
            // A shown first: score favours A by +BIAS; B shown first: A gets -BIAS.
            let v1 = verdict(m + BIAS + NOISE * normal(&mut rng), width);
            let v2 = verdict(m - BIAS + NOISE * normal(&mut rng), width);
            for v in [v1, v2] { if v.is_none() { ties += 1; } }
            if let Some(a) = v1 { dec += 1; firsts += a as usize; }
            if let Some(a) = v2 { dec += 1; firsts += (!a) as usize; }
            if let (Some(a), Some(b)) = (v1, v2) { if a != b { flips += 1; } }
        }
        Out {
            flip: flips as f64 / total as f64,
            tie: ties as f64 / (2 * total) as f64,
            first: if dec == 0 { 0.0 } else { firsts as f64 / dec as f64 },
        }
    }
}

mod gateflip {
    use super::coverage::Rng;

    pub const REPS: usize = 2000;
    pub const ITEMS: usize = 200;
    pub const TRUE_PASS: usize = 140;
    pub const FLIP_P: f64 = 0.064;
    /// Threshold offsets below the pool pass rate (0.70).
    pub const OFFSETS: [f64; 4] = [0.0, 0.025, 0.05, 0.10];

    /// Judged pass count: each item's true label is flipped with FLIP_P.
    fn judge(rng: &mut Rng) -> usize {
        (0..ITEMS).filter(|&i| (i < TRUE_PASS) != (rng.unif() < FLIP_P)).count()
    }

    /// Share of pools whose gate verdict differs between two independent
    /// re-judgings, and the mean gate-pass rate across both judgings.
    pub fn run(seed: u64, offset: f64) -> (f64, f64) {
        let mut rng = Rng(seed ^ 0x4741_5445);
        let need = ((TRUE_PASS as f64 / ITEMS as f64 - offset) * ITEMS as f64 - 1e-9).ceil() as usize;
        let (mut flips, mut passes) = (0usize, 0usize);
        for _ in 0..REPS {
            let a = judge(&mut rng) >= need;
            let b = judge(&mut rng) >= need;
            flips += (a != b) as usize;
            passes += a as usize + b as usize;
        }
        (flips as f64 / REPS as f64, passes as f64 / (2 * REPS) as f64)
    }
}

mod kappagap {
    use super::coverage::Rng;

    pub const REPS: usize = 2000;
    pub const ITEMS: usize = 1000;
    pub const ACC: f64 = 0.9;
    pub const BASE_RATES: [f64; 4] = [0.5, 0.7, 0.9, 0.95];

    /// Cohen's kappa from two binary label vectors' counts; 0 when chance
    /// agreement is 1 (kappa undefined).
    pub fn kappa(both1: usize, a1: usize, b1: usize, n: usize) -> (f64, f64) {
        let n = n as f64;
        let (a1, b1) = (a1 as f64 / n, b1 as f64 / n);
        let both0 = n - (a1 * n + b1 * n - both1 as f64);
        let po = (both1 as f64 + both0) / n;
        let pe = a1 * b1 + (1.0 - a1) * (1.0 - b1);
        let k = if pe >= 1.0 { 0.0 } else { (po - pe) / (1.0 - pe) };
        (po, k)
    }

    /// Mean raw agreement and mean kappa over REPS replications.
    pub fn run(seed: u64, base: f64) -> (f64, f64) {
        let mut rng = Rng(seed ^ 0x4B41_5050 ^ base.to_bits());
        let (mut raw, mut kap) = (0.0, 0.0);
        for _ in 0..REPS {
            let (mut both, mut a1, mut b1) = (0usize, 0usize, 0usize);
            for _ in 0..ITEMS {
                let t = rng.unif() < base;
                let a = if rng.unif() < ACC { t } else { !t };
                let b = if rng.unif() < ACC { t } else { !t };
                a1 += a as usize;
                b1 += b as usize;
                both += (a && b) as usize;
            }
            let (po, k) = kappa(both, a1, b1, ITEMS);
            raw += po;
            kap += k;
        }
        (raw / REPS as f64, kap / REPS as f64)
    }
}

mod contamrank {
    use crate::coverage::Rng;

    pub const MODELS: usize = 10;
    pub const ITEMS: usize = 2000;
    pub const REPS: usize = 2000;
    pub const FRACS: [f64; 3] = [0.05, 0.10, 0.20];
    /// Leaker positions on the ladder (0 = weakest).
    pub const LOWER: [usize; 2] = [2, 4];
    pub const UPPER: [usize; 2] = [5, 7];

    fn acc(m: usize) -> f64 {
        0.55 + 0.03 * m as f64
    }

    /// Kendall tau-a between two score vectors (tied pairs count zero).
    pub fn tau(a: &[i64], b: &[i64]) -> f64 {
        let mut s = 0i64;
        for i in 0..a.len() {
            for j in (i + 1)..a.len() {
                s += (a[i] - a[j]).signum() * (b[i] - b[j]).signum();
            }
        }
        s as f64 / (a.len() * (a.len() - 1) / 2) as f64
    }

    fn argmax(c: &[i64]) -> usize {
        let mut best = 0;
        for m in 1..c.len() {
            if c[m] > c[best] {
                best = m;
            }
        }
        best
    }

    /// (mean tau, top-1 change rate). Each replication draws independent
    /// clean outcomes; each leaker additionally answers a leaked item
    /// (probability frac, independent per item) correctly.
    pub fn run(seed: u64, n: usize, reps: usize, leakers: &[usize], frac: f64) -> (f64, f64) {
        let mut rng = Rng(seed ^ (leakers.len() as u64) << 8 ^ (frac * 1000.0) as u64 ^ leakers.first().copied().unwrap_or(0) as u64 * 0x9E37_79B9);
        let (mut ts, mut ch) = (0.0, 0usize);
        for _ in 0..reps {
            let mut clean = [0i64; MODELS];
            let mut dirty = [0i64; MODELS];
            for _ in 0..n {
                for m in 0..MODELS {
                    let ok = rng.unif() < acc(m);
                    let leaked = leakers.contains(&m) && rng.unif() < frac;
                    clean[m] += ok as i64;
                    dirty[m] += (ok || leaked) as i64;
                }
            }
            ts += tau(&clean, &dirty);
            if argmax(&clean) != argmax(&dirty) {
                ch += 1;
            }
        }
        (ts / reps as f64, ch as f64 / reps as f64)
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        #[test]
        fn tau_extremes_and_determinism() {
            let a = [1, 2, 3, 4];
            assert_eq!(tau(&a, &a), 1.0);
            assert_eq!(tau(&a, &[4, 3, 2, 1]), -1.0);
            assert_eq!(run(7, 200, 5, &LOWER, 0.1), run(7, 200, 5, &LOWER, 0.1));
        }

        #[test]
        fn no_leak_keeps_ranking_and_big_leak_lowers_tau() {
            let (t0, c0) = run(7, 500, 20, &LOWER, 0.0);
            assert_eq!(c0, 0.0);
            assert!(t0 > 0.99);
            assert!(run(7, 500, 20, &LOWER, 0.5).0 < t0);
        }
    }
}

mod promptrank {
    use crate::coverage::Rng;

    pub const MODELS: usize = 10;
    pub const SDS: [u32; 3] = [1, 2, 4];
    pub const VARIANTS: [usize; 4] = [1, 4, 16, 64];
    pub const REPS: usize = 20000;

    fn normal(rng: &mut Rng) -> f64 {
        let u1 = rng.unif().max(1e-12);
        let u2 = rng.unif();
        (-2.0 * u1.ln()).sqrt() * (2.0 * std::f64::consts::PI * u2).cos()
    }

    /// Share of adjacent ladder pairs reversed when scored on V variants.
    pub fn run(seed: u64, sd_points: u32, v: usize, reps: usize) -> f64 {
        let mut rng = Rng(seed ^ ((sd_points as u64) * 1000 + v as u64).wrapping_mul(0x9E37_79B9) ^ 0x5052_4B);
        let sd = sd_points as f64 / 100.0;
        let (mut rev, mut tot) = (0usize, 0usize);
        for _ in 0..reps {
            let mut prev = f64::NAN;
            for m in 0..MODELS {
                let mut shift = 0.0;
                for _ in 0..v { shift += sd * normal(&mut rng); }
                let score = 0.60 + 0.02 * m as f64 + shift / v as f64;
                if m > 0 {
                    tot += 1;
                    if prev >= score { rev += 1; }
                }
                prev = score;
            }
        }
        rev as f64 / tot as f64
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        #[test]
        fn deterministic_and_proportion() {
            let a = run(7, 2, 1, 200);
            assert_eq!(a, run(7, 2, 1, 200));
            assert!((0.0..=1.0).contains(&a));
        }

        #[test]
        fn more_variants_reverse_less_and_no_noise_never_reverses() {
            assert!(run(7, 2, 16, 2000) < run(7, 2, 1, 2000));
            assert_eq!(run(7, 0, 1, 200), 0.0);
        }
    }
}

mod penaltyrank {
    use crate::coverage::Rng;

    pub const MODELS: usize = 10;
    pub const ITEMS: usize = 500;
    pub const REPS: usize = 2000;
    pub const LAMBDAS: [(&str, f64); 5] = [("0", 0.0), ("0_25", 0.25), ("0_5", 0.5), ("1", 1.0), ("2", 2.0)];

    fn sgn(x: f64) -> i32 {
        if x > 0.0 { 1 } else if x < 0.0 { -1 } else { 0 }
    }

    /// Mean share of the 45 model pairs whose strict order at each lambda is
    /// opposite to the strict order at lambda 0.
    pub fn run(seed: u64, items: usize, reps: usize) -> [f64; 5] {
        let mut rng = Rng(seed ^ 0x5045_4E52);
        let step = |m: usize| m as f64 / (MODELS - 1) as f64;
        let acc: Vec<f64> = (0..MODELS).map(|m| 0.70 + 0.18 * step(m)).collect();
        let rate: Vec<f64> = (0..MODELS).map(|m| 1.0 - 0.45 * step(m)).collect();
        let mut rev = [0usize; 5];
        for _ in 0..reps {
            let mut right = [0f64; MODELS];
            let mut wrong = [0f64; MODELS];
            for _ in 0..items {
                for m in 0..MODELS {
                    if rng.unif() < rate[m] {
                        if rng.unif() < acc[m] { right[m] += 1.0 } else { wrong[m] += 1.0 }
                    }
                }
            }
            for i in 0..MODELS {
                for j in (i + 1)..MODELS {
                    let base = sgn(right[i] - right[j]);
                    for (k, (_, l)) in LAMBDAS.iter().enumerate() {
                        let o = sgn((right[i] - l * wrong[i]) - (right[j] - l * wrong[j]));
                        if base * o < 0 { rev[k] += 1; }
                    }
                }
            }
        }
        let denom = (reps * MODELS * (MODELS - 1) / 2) as f64;
        let mut out = [0.0; 5];
        for k in 0..5 { out[k] = rev[k] as f64 / denom; }
        out
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        #[test]
        fn deterministic_zero_at_lambda_zero_and_bounded() {
            let a = run(7, 100, 20);
            let b = run(7, 100, 20);
            assert_eq!(a, b);
            assert_eq!(a[0], 0.0);
            assert!(a.iter().all(|x| (0.0..=1.0).contains(x)));
        }

        #[test]
        fn heavy_penalty_reverses_some_pairs() {
            let a = run(7, 500, 50);
            assert!(a[4] > 0.0);
        }
    }
}

mod labelceiling {
    use crate::coverage::Rng;

    pub const MODELS: usize = 10;
    pub const ITEMS: [usize; 2] = [250, 1000];
    pub const ERRORS: [(&str, f64); 4] = [("000", 0.0), ("002", 0.02), ("006", 0.06), ("010", 0.10)];
    pub const REPS: usize = 2000;

    /// Share of adjacent ladder pairs correctly ordered by label-scored counts.
    pub fn run(seed: u64, items: usize, e: f64, reps: usize) -> f64 {
        let mut rng = Rng(seed ^ (items as u64).wrapping_mul(0x9E37_79B9) ^ 0x4C43_4C ^ ((e * 1000.0).round() as u64) << 40);
        let acc: Vec<f64> = (0..MODELS).map(|m| 0.90 + 0.08 * m as f64 / (MODELS - 1) as f64).collect();
        let mut sum = 0.0;
        for _ in 0..reps {
            let mut score = [0usize; MODELS];
            for _ in 0..items {
                let bad = rng.unif() < e;
                for m in 0..MODELS {
                    let right = rng.unif() < acc[m];
                    let hit = if bad { !right && rng.unif() < 1.0 / 3.0 } else { right };
                    if hit { score[m] += 1; }
                }
            }
            for m in 1..MODELS {
                sum += match score[m].cmp(&score[m - 1]) {
                    std::cmp::Ordering::Greater => 1.0,
                    std::cmp::Ordering::Equal => 0.5,
                    std::cmp::Ordering::Less => 0.0,
                };
            }
        }
        sum / (reps * (MODELS - 1)) as f64
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        #[test]
        fn deterministic_and_proportion() {
            let a = run(7, 100, 0.06, 50);
            assert_eq!(a, run(7, 100, 0.06, 50));
            assert!((0.0..=1.0).contains(&a));
        }

        #[test]
        fn label_noise_does_not_help() {
            assert!(run(7, 1000, 0.10, 300) < run(7, 1000, 0.0, 300) + 0.02);
        }
    }
}

mod ranktier {
    use crate::coverage::Rng;

    pub const MODELS: usize = 10;
    pub const ITEMS: [usize; 3] = [200, 1000, 5000];
    pub const BOOT: usize = 200;
    pub const REPS: usize = 500;

    /// Returns (separated share of true adjacent pairs, contiguous share of
    /// tiers, mean tier count) over `reps` replications.
    pub fn run(seed: u64, items: usize, reps: usize) -> (f64, f64, f64) {
        run_boot(seed, items, reps, BOOT)
    }

    pub fn run_boot(seed: u64, items: usize, reps: usize, boot: usize) -> (f64, f64, f64) {
        let mut rng = Rng(seed ^ (items as u64).wrapping_mul(0x9E37_79B9) ^ 0x5254_4952);
        let acc: Vec<f64> = (0..MODELS).map(|m| 0.50 + 0.02 * m as f64).collect();
        let (mut sep, mut con_num, mut con_den, mut tiers) = (0.0, 0.0, 0.0, 0.0);
        for _ in 0..reps {
            let mut hit = vec![[false; MODELS]; items];
            let mut obs = [0usize; MODELS];
            for row in hit.iter_mut() {
                for m in 0..MODELS {
                    row[m] = rng.unif() < acc[m];
                    if row[m] { obs[m] += 1; }
                }
            }
            let mut ranks: Vec<Vec<f64>> = vec![Vec::with_capacity(boot); MODELS];
            for _ in 0..boot {
                let mut sc = [0usize; MODELS];
                for _ in 0..items {
                    let i = (rng.unif() * items as f64) as usize % items;
                    for m in 0..MODELS {
                        if hit[i][m] { sc[m] += 1; }
                    }
                }
                for m in 0..MODELS {
                    let greater = sc.iter().filter(|&&x| x > sc[m]).count() as f64;
                    let equal = sc.iter().filter(|&&x| x == sc[m]).count() as f64;
                    ranks[m].push(greater + 1.0 + (equal - 1.0) / 2.0);
                }
            }
            let iv: Vec<(f64, f64)> = ranks
                .iter_mut()
                .map(|r| {
                    r.sort_by(|a, b| a.partial_cmp(b).unwrap());
                    (r[(boot as f64 * 0.10) as usize], r[((boot as f64 * 0.90) as usize).min(boot - 1)])
                })
                .collect();
            let mut order: Vec<usize> = (0..MODELS).collect();
            order.sort_by(|&a, &b| obs[b].cmp(&obs[a]).then(a.cmp(&b)));
            let mut tier = [0usize; MODELS];
            let mut t = 0;
            for w in 1..MODELS {
                let (p, q) = (iv[order[w - 1]], iv[order[w]]);
                if q.0 > p.1 || p.0 > q.1 { t += 1; }
                tier[order[w]] = t;
            }
            sep += (1..MODELS).filter(|&m| tier[m] != tier[m - 1]).count() as f64 / (MODELS - 1) as f64;
            tiers += (t + 1) as f64;
            for k in 0..=t {
                let mem: Vec<usize> = (0..MODELS).filter(|&m| tier[m] == k).collect();
                con_den += 1.0;
                if mem.last().unwrap() - mem[0] + 1 == mem.len() { con_num += 1.0; }
            }
        }
        (sep / reps as f64, con_num / con_den, tiers / reps as f64)
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        #[test]
        fn deterministic_and_in_range() {
            let a = run_boot(7, 100, 5, 40);
            assert_eq!(a, run_boot(7, 100, 5, 40));
            assert!((0.0..=1.0).contains(&a.0) && (0.0..=1.0).contains(&a.1));
            assert!(a.2 >= 1.0 && a.2 <= MODELS as f64);
        }

        #[test]
        fn more_items_separate_more_pairs() {
            assert!(run_boot(7, 3000, 10, 40).0 > run_boot(7, 100, 10, 40).0);
        }
    }
}

mod adaptivealloc {
    use crate::coverage::Rng;

    pub const MODELS: usize = 10;
    pub const ITEMS: usize = 25;
    pub const BUDGETS: [usize; 3] = [250, 500, 1000];
    pub const REPS: usize = 2000;

    /// Split `total` runs over items in proportion to `w` (largest remainder).
    fn split(total: usize, w: &[f64]) -> Vec<usize> {
        let sum: f64 = w.iter().sum();
        let exact: Vec<f64> = w.iter().map(|x| x / sum * total as f64).collect();
        let mut n: Vec<usize> = exact.iter().map(|e| e.floor() as usize).collect();
        let mut left = total - n.iter().sum::<usize>();
        let mut idx: Vec<usize> = (0..w.len()).collect();
        idx.sort_by(|&a, &b| (exact[b] - n[b] as f64).partial_cmp(&(exact[a] - n[a] as f64)).unwrap().then(a.cmp(&b)));
        for &i in &idx {
            if left == 0 { break; }
            n[i] += 1;
            left -= 1;
        }
        n
    }

    fn draws(rng: &mut Rng, p: f64, n: usize) -> usize {
        (0..n).filter(|_| rng.unif() < p).count()
    }

    /// Returns (uniform, adaptive) correctly ordered share of model pairs.
    pub fn run(seed: u64, budget: usize, reps: usize) -> (f64, f64) {
        let mut rng = Rng(seed ^ (budget as u64).wrapping_mul(0x9E37_79B9) ^ 0x4144_4150);
        let total = budget;
        let per = total / ITEMS;
        let pilot = ((0.2 * per as f64).round() as usize).max(1);
        let (mut cu, mut ca, mut pairs) = (0usize, 0usize, 0usize);
        for _ in 0..reps {
            let mut truth = [0.0; MODELS];
            let mut su = [0.0; MODELS];
            let mut sa = [0.0; MODELS];
            for m in 0..MODELS {
                let acc = 0.40 + 0.30 * m as f64 / (MODELS - 1) as f64;
                let p: Vec<f64> = (0..ITEMS).map(|_| crate::passhat::beta(&mut rng, acc, 2.0)).collect();
                truth[m] = p.iter().sum::<f64>() / ITEMS as f64;
                let mut u = 0.0;
                for &pi in &p { u += draws(&mut rng, pi, per) as f64 / per as f64; }
                su[m] = u / ITEMS as f64;
                let pc: Vec<usize> = p.iter().map(|&pi| draws(&mut rng, pi, pilot)).collect();
                let w: Vec<f64> = pc.iter().map(|&c| {
                    let q = (c as f64 + 0.5) / (pilot as f64 + 1.0);
                    q * (1.0 - q)
                }).collect();
                let extra = split(total - pilot * ITEMS, &w);
                let mut a = 0.0;
                for i in 0..ITEMS {
                    let c = pc[i] + draws(&mut rng, p[i], extra[i]);
                    a += c as f64 / (pilot + extra[i]) as f64;
                }
                sa[m] = a / ITEMS as f64;
            }
            for i in 0..MODELS {
                for j in (i + 1)..MODELS {
                    pairs += 1;
                    if (truth[j] > truth[i]) == (su[j] > su[i]) { cu += 1; }
                    if (truth[j] > truth[i]) == (sa[j] > sa[i]) { ca += 1; }
                }
            }
        }
        (cu as f64 / pairs as f64, ca as f64 / pairs as f64)
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        #[test]
        fn split_sums_to_total() {
            let n = split(200, &[0.1, 0.2, 0.3, 0.25, 0.05]);
            assert_eq!(n.iter().sum::<usize>(), 200);
        }

        #[test]
        fn deterministic_and_proportions() {
            let a = run(7, 250, 50);
            assert_eq!(a, run(7, 250, 50));
            assert!((0.0..=1.0).contains(&a.0) && (0.0..=1.0).contains(&a.1));
        }

        #[test]
        fn more_budget_orders_better() {
            assert!(run(7, 1000, 200).0 > run(7, 250, 200).0);
        }
    }
}

mod seeditem {
    use crate::coverage::Rng;

    pub const ITEMS: [usize; 2] = [100, 500];
    pub const RUNS: [usize; 5] = [1, 2, 5, 10, 20];
    pub const REPS: usize = 2000;

    /// (item share, run-only sd, total sd) of the mean score, from variance
    /// components averaged over reps.
    pub fn run(seed: u64, n: usize, r: usize, reps: usize) -> (f64, f64, f64) {
        let mut rng = Rng(seed ^ ((n * 1000 + r) as u64).wrapping_mul(0x9E37_79B9));
        let (mut vi, mut vw) = (0.0, 0.0);
        for _ in 0..reps {
            let (mut tot, mut within) = (0.0, 0.0);
            let mut means = Vec::with_capacity(n);
            for _ in 0..n {
                let p = crate::passhat::beta(&mut rng, 0.6, 4.0);
                let c = (0..r).filter(|_| rng.unif() < p).count() as f64;
                let m = c / r as f64;
                tot += m;
                within += c * (1.0 - m);
                means.push(m);
            }
            let grand = tot / n as f64;
            let msb = if n > 1 { r as f64 * means.iter().map(|m| (m - grand).powi(2)).sum::<f64>() / (n - 1) as f64 } else { 0.0 };
            let msw = if r > 1 { within / (n * (r - 1)) as f64 } else { f64::NAN };
            // with r = 1 the within term is not identified from the data; use the
            // binomial value E[p(1-p)] = 0.6*0.4*(1 - 1/5) from the design.
            let msw = if msw.is_nan() { 0.24 * (1.0 - 1.0 / 5.0) } else { msw };
            vi += ((msb - msw) / r as f64).max(0.0);
            vw += msw;
        }
        let (vi, vw) = (vi / reps as f64, vw / reps as f64);
        let a = vi / n as f64;
        let b = vw / (n * r) as f64;
        (a / (a + b), b.sqrt(), (a + b).sqrt())
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        #[test]
        fn deterministic_and_share_grows_with_runs() {
            let a = run(7, 100, 5, 50);
            assert_eq!(a, run(7, 100, 5, 50));
            assert!((0.0..=1.0).contains(&a.0));
            let b = run(7, 100, 20, 50);
            assert!(b.0 > a.0);
            assert!(a.2 >= a.1);
        }
    }
}

mod varianceceiling {
    use crate::coverage::Rng;

    pub const ITEMS: usize = 100;
    pub const RUNS: [usize; 6] = [1, 2, 3, 5, 10, 50];
    pub const ICCS: [f64; 3] = [0.25, 0.5, 0.75];
    pub const REPS: usize = 2000;
    pub const BOOT: usize = 200;
    const Z975: f64 = 1.959964;

    /// 1.96 x sd of item-cluster bootstrap means of per-item values.
    fn halfwidth(rng: &mut Rng, vals: &[f64]) -> f64 {
        let n = vals.len();
        let (mut s, mut s2) = (0.0, 0.0);
        for _ in 0..BOOT {
            let m: f64 = (0..n).map(|_| vals[rng.below(n)]).sum::<f64>() / n as f64;
            s += m;
            s2 += m * m;
        }
        let b = BOOT as f64;
        Z975 * ((s2 - s * s / b) / (b - 1.0)).max(0.0).sqrt()
    }

    /// Mean half-width at each RUNS entry divided by mean half-width on the
    /// true per-item probabilities, over reps replications.
    pub fn run(seed: u64, icc: f64, reps: usize) -> Vec<f64> {
        let mut rng = Rng(seed ^ ((icc * 1000.0) as u64).wrapping_mul(0x9E37_79B9));
        let conc = 1.0 / icc - 1.0;
        let mut sums = vec![0.0; RUNS.len()];
        let mut lim = 0.0;
        for _ in 0..reps {
            let p: Vec<f64> = (0..ITEMS).map(|_| crate::passhat::beta(&mut rng, 0.5, conc)).collect();
            lim += halfwidth(&mut rng, &p);
            for (i, &r) in RUNS.iter().enumerate() {
                let m: Vec<f64> = p
                    .iter()
                    .map(|&q| (0..r).filter(|_| rng.unif() < q).count() as f64 / r as f64)
                    .collect();
                sums[i] += halfwidth(&mut rng, &m);
            }
        }
        sums.iter().map(|s| s / lim).collect()
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        #[test]
        fn deterministic() {
            assert_eq!(run(7, 0.5, 20), run(7, 0.5, 20));
        }

        #[test]
        fn ratio_falls_with_runs_and_exceeds_one_at_one_run() {
            let r = run(7, 0.5, 200);
            assert!(r[0] > r[4]);
            assert!(r[0] > 1.1);
        }

        #[test]
        fn halfwidth_of_constant_is_zero() {
            let mut rng = Rng(1);
            assert_eq!(halfwidth(&mut rng, &[0.5; 10]), 0.0);
        }
    }
}

mod subsetrank {
    use crate::coverage::Rng;

    pub const ITEMS: usize = 2000;
    pub const SIZES: [usize; 4] = [50, 100, 250, 500];
    pub const REPS: usize = 2000;
    pub const PA: f64 = 0.60;
    pub const PB: f64 = 0.58;
    pub const RHO: f64 = 0.5;

    /// Fixed full benchmark: per-item (a_correct, b_correct) with exact
    /// totals PA*ITEMS and PB*ITEMS and phi correlation close to RHO.
    pub fn benchmark() -> Vec<(bool, bool)> {
        let (qa, qb) = (1.0 - PA, 1.0 - PB);
        let p11 = PA * PB + RHO * (PA * qa * PB * qb).sqrt();
        let n11 = (p11 * ITEMS as f64).round() as usize;
        let ta = (PA * ITEMS as f64).round() as usize;
        let tb = (PB * ITEMS as f64).round() as usize;
        let (n10, n01) = (ta - n11, tb - n11);
        let mut v = Vec::with_capacity(ITEMS);
        v.extend(std::iter::repeat((true, true)).take(n11));
        v.extend(std::iter::repeat((true, false)).take(n10));
        v.extend(std::iter::repeat((false, true)).take(n01));
        v.resize(ITEMS, (false, false));
        v
    }

    /// Fraction of random without-replacement subsets of size n whose
    /// strict ordering of A over B matches the full benchmark (A ahead).
    pub fn correct_order(seed: u64, n: usize, reps: usize) -> f64 {
        let bench = benchmark();
        let mut rng = Rng(seed ^ (n as u64).wrapping_mul(0x9E37_79B9));
        let mut idx: Vec<usize> = (0..bench.len()).collect();
        let mut ok = 0usize;
        for _ in 0..reps {
            let (mut a, mut b) = (0i64, 0i64);
            for i in 0..n {
                let j = i + rng.below(idx.len() - i);
                idx.swap(i, j);
                let (x, y) = bench[idx[i]];
                a += x as i64;
                b += y as i64;
            }
            if a > b {
                ok += 1;
            }
        }
        ok as f64 / reps as f64
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        #[test]
        fn benchmark_has_exact_totals_and_gap() {
            let b = benchmark();
            assert_eq!(b.len(), ITEMS);
            assert_eq!(b.iter().filter(|x| x.0).count(), 1200);
            assert_eq!(b.iter().filter(|x| x.1).count(), 1160);
        }

        #[test]
        fn deterministic_and_improves_with_subset_size() {
            assert_eq!(correct_order(7, 250, 300), correct_order(7, 250, 300));
            assert!(correct_order(7, 500, 1000) > correct_order(7, 50, 1000));
        }

        #[test]
        fn full_size_subset_always_correct() {
            assert_eq!(correct_order(7, ITEMS, 20), 1.0);
        }
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn majority_vote_deterministic_and_grows_with_flip() {
        let a = crate::majvote::run(7, 0.2);
        assert_eq!(a.trials, crate::majvote::run(7, 0.2).trials);
        let lo = crate::majvote::run(7, 0.05).trials.unwrap();
        assert!(lo < a.trials.unwrap());
        assert!(crate::majvote::run(7, 0.4).trials.map_or(true, |t| t > a.trials.unwrap()));
        assert!(a.ci_lo <= a.agree && a.agree <= a.ci_hi);
    }
    #[test]
    fn tie_flip_deterministic_and_wider_zone_flips_less() {
        let a = super::tieflip::run(7, 0.0);
        let b = super::tieflip::run(7, 0.0);
        assert_eq!((a.flip, a.tie, a.first), (b.flip, b.tie, b.first));
        assert_eq!(a.tie, 0.0);
        let w = super::tieflip::run(7, 1.0);
        assert!(w.flip < a.flip && w.tie > 0.3);
    }

    #[test]
    fn gate_flip_deterministic_and_falls_as_threshold_drops() {
        let a = super::gateflip::run(7, 0.0);
        assert_eq!(a, super::gateflip::run(7, 0.0));
        let far = super::gateflip::run(7, 0.10);
        assert!(far.0 < a.0 && far.1 > a.1);
    }

    #[test]
    fn kappa_known_values_and_deterministic_gap() {
        // perfect agreement, balanced: kappa 1
        let (po, k) = super::kappagap::kappa(5, 5, 5, 10);
        assert_eq!((po, k), (1.0, 1.0));
        // all ones both raters: chance agreement 1, kappa defined as 0
        assert_eq!(super::kappagap::kappa(10, 10, 10, 10), (1.0, 0.0));
        let a = super::kappagap::run(7, 0.5);
        assert_eq!(a, super::kappagap::run(7, 0.5));
        let hi = super::kappagap::run(7, 0.95);
        assert!(hi.1 < a.1);
    }

    #[test]
    fn pass_hat_cross_is_deterministic_and_falls_with_k() {
        let a = super::passhatcross::run(7);
        assert_eq!(a, super::passhatcross::run(7));
        assert!(a[0] > a[7]);
    }

    #[test]
    fn pass_hat_crossgrid_default_matches_cross_and_is_deterministic() {
        assert_eq!(super::passhatcross::run_conc(7, 2), super::passhatcross::run(7));
        let a = super::passhatcross::run_conc(7, 32);
        assert_eq!(a, super::passhatcross::run_conc(7, 32));
        assert!(a[0] > a[7]);
    }

    #[test]
    fn pass_hat_runs_share_is_a_fraction_and_deterministic() {
        let a = super::passhatruns::run(7, 4);
        assert!((0.0..=1.0).contains(&a));
        assert_eq!(a, super::passhatruns::run(7, 4));
    }

    #[test]
    fn mcnemar_exact_known_values() {
        assert_eq!(super::flippower::p_value(0, 0), 1.0);
        assert!((super::flippower::p_value(0, 5) - 0.0625).abs() < 1e-12);
        assert_eq!(super::flippower::p_value(5, 5), 1.0);
    }

    #[test]
    fn flip_power_rises_with_pairs() {
        let lo = super::flippower::run(7, 200, 0.02, 0.005);
        let hi = super::flippower::run(7, 2000, 0.02, 0.005);
        assert!(hi > lo);
    }

    use super::*;
    use serde_json::json;

    #[test]
    fn swapdetect_is_deterministic_and_bias_raises_flags() {
        let a = swapdetect::run(7, 0.10, 100);
        assert_eq!(a, swapdetect::run(7, 0.10, 100));
        assert!(a > swapdetect::run(7, 0.0, 100));
    }

    #[test]
    fn swap_accuracy_is_deterministic_and_run_matches_default_q() {
        let a = swapdetect::run_acc(7, 0.10, 100, 0.99);
        assert_eq!(a, swapdetect::run_acc(7, 0.10, 100, 0.99));
        assert_eq!(swapdetect::run(7, 0.10, 100), swapdetect::run_acc(7, 0.10, 100, swapdetect::Q));
        assert!(swapdetect::run_acc(7, 0.0, 100, 0.6) > swapdetect::run_acc(7, 0.0, 100, 0.99));
    }

    #[test]
    fn coverage_is_deterministic_and_naive_undercovers_when_correlated() {
        let (n0, b0) = coverage::run(7, 0.0);
        assert_eq!((n0, b0), coverage::run(7, 0.0));
        assert!(n0 > 0.9);
        let (n5, _) = coverage::run(7, 0.75);
        assert!(n5 < n0);
    }

    #[test]
    fn judge_repeat_small_is_deterministic_and_effective_ratings_match() {
        let a = judgerepeatsmall::run(7, 10, 0.5);
        assert_eq!(a, judgerepeatsmall::run(7, 10, 0.5));
        assert!((judgerepeatsmall::effective_ratings(0.5) - 10.0 / 5.5).abs() < 1e-12);
        assert_eq!(judgerepeatsmall::effective_ratings(0.0), 10.0);
    }

    #[test]
    fn pass_rate_small_is_deterministic_and_beta_matches_known_values() {
        let a = passratesmall::run(7, 10, 0.5);
        assert_eq!(a, passratesmall::run(7, 10, 0.5));
        // Beta(1,1) with k=0, n=0 is uniform: quantiles are the probabilities.
        let (lo, hi) = passratesmall::beta_interval(0, 0);
        assert!((lo - 0.025).abs() < 1e-6 && (hi - 0.975).abs() < 1e-6);
        // k=1, n=1 gives Beta(2,1): CDF x^2.
        let (lo, _) = passratesmall::beta_interval(1, 1);
        assert!((lo - 0.025f64.sqrt()).abs() < 1e-6);
    }

    #[test]
    fn driftstop_is_deterministic_and_drift_raises_false_stops() {
        let a = driftstop::run(7, 0.0);
        assert_eq!(a, driftstop::run(7, 0.0));
        let b = driftstop::run(7, 0.3);
        assert!(b.0 > a.0);
    }

    #[test]
    fn passhat_is_deterministic_and_spread_raises_gap() {
        let a = passhat::run(7, 200.0, 4);
        assert_eq!(a, passhat::run(7, 200.0, 4));
        let b = passhat::run(7, 2.0, 4);
        assert!(b.2 > a.2);
    }

    #[test]
    fn flipsizing_is_deterministic_and_wilson_needs_fewer_pairs() {
        let a = flipsizing::run(7, 0.0064);
        assert_eq!(a, flipsizing::run(7, 0.0064));
        assert!(a.0.unwrap() < a.1.unwrap());
    }

    #[test]
    fn judgetop1_is_deterministic_and_repeats_help_more_when_independent() {
        let a = judgetop1::run(7, 0.0);
        assert_eq!(a, judgetop1::run(7, 0.0));
        let b = judgetop1::run(7, 0.75);
        assert!(a[14] - a[4] > b[14] - b[4]);
        assert!(a[14] > a[0]);
    }

    #[test]
    fn auditalloc_is_deterministic_and_rmse_is_positive() {
        let a = auditalloc::run(7);
        assert_eq!(a, auditalloc::run(7));
        assert!(a.0 > 0.0 && a.1 > 0.0);
    }

    #[test]
    fn passhatattempts_is_deterministic_and_more_attempts_lower_rmse() {
        let a = passhatattempts::run(7, 4);
        assert_eq!(a, passhatattempts::run(7, 4));
        assert!(a.1 > passhatattempts::run(7, 32).1);
    }

    #[test]
    fn passatk_unbiased_formula_and_plugin_understates() {
        assert!((passatk::unbiased(1, 5, 5) - 1.0 + 0.0).abs() < 1e-12 || passatk::unbiased(1, 5, 5) == 1.0 - 0.0);
        assert!((passatk::unbiased(2, 4, 2) - (1.0 - 1.0 / 6.0)).abs() < 1e-12);
        let a = passatk::run(7, 5, 5);
        assert_eq!(a, passatk::run(7, 5, 5));
        assert!(a.0 < 0.0 && a.0 < a.1.abs());
    }

    #[test]
    fn passhatwidth_is_deterministic_and_narrows_with_tasks() {
        let a = passhatwidth::run(7, 20, 4);
        assert_eq!(a, passhatwidth::run(7, 20, 4));
        assert!(a.0 > passhatwidth::run(7, 100, 4).0);
        assert!((passhatwidth::true_pass(0.7, 1) - 0.7).abs() < 1e-12);
    }

    #[test]
    fn pipelinecov_is_deterministic_and_single_pipeline_undercovers_at_many_items() {
        let a = pipelinecov::run(7, 3200);
        assert_eq!(a, pipelinecov::run(7, 3200));
        assert!(a.0 < pipelinecov::run(7, 50).0);
        assert!((0.0..=1.0).contains(&a.1));
    }

    #[test]
    fn passhatci_is_deterministic_and_coverages_are_proportions() {
        let a = passhatci::run(7);
        assert_eq!(a, passhatci::run(7));
        assert!(a.0.iter().chain(a.1.iter()).all(|c| (0.0..=1.0).contains(c)));
    }

    #[test]
    fn passhatfloor_is_deterministic_and_constant_stays_flat() {
        let a = passhatfloor::run(7);
        assert_eq!(a, passhatfloor::run(7));
        assert!(a.0[7] > a.1[7]);
        assert!(a.0[3] > a.1[3]);
    }

    #[test]
    fn passhatcorr_is_deterministic_and_gap_grows_with_rho() {
        let a = passhatcorr::run(7, 0.5);
        assert_eq!(a, passhatcorr::run(7, 0.5));
        assert!(a[3] > passhatcorr::run(7, 0.0)[3]);
    }

    #[test]
    fn passhatfloor_first_separation_picks_first_gap() {
        assert_eq!(passhatfloor::first_separation(&[0.4, 0.4, 0.4], &[0.4, 0.2, 0.1]), Some(2));
        assert_eq!(passhatfloor::first_separation(&[0.4], &[0.4]), None);
    }

    #[test]
    fn flipsizing_bounds_match_hand_values() {
        assert!(flipsizing::wilson_lo(1, 1000) > 0.0);
        assert!(flipsizing::wald_lo(1, 1000) < 0.0);
        assert!(flipsizing::wald_lo(4, 1000) > 0.0);
    }

    #[test]
    fn passhat_estimator_matches_hand_values() {
        // c=4 of n=4, k=2 -> 1; c=2 of n=4, k=2 -> 1/6; c=0 -> 0
        let v = passhat::pass_hat_k(&[4, 2, 0], 4, 2);
        assert!((v - (1.0 + 1.0 / 6.0) / 3.0).abs() < 1e-12);
    }

    #[test]
    fn render_table_prints_filename_then_requested_fields() {
        let rows = vec![
            ("a".into(), json!({"x": 1, "y": "yes"})),
            ("b".into(), json!({"x": 2, "y": "no"})),
        ];
        let table = render_table(&rows, &["x".into(), "y".into()]).expect("ok");
        assert!(table.contains("| file | x | y |"));
        assert!(table.contains("| a | 1 | yes |"));
        assert!(table.contains("| b | 2 | no |"));
    }

    #[test]
    fn render_table_fails_loudly_when_field_missing() {
        let rows = vec![("a".into(), json!({"x": 1}))];
        let err = render_table(&rows, &["x".into(), "y".into()]).expect_err("y missing");
        assert!(err.to_string().contains("missing field `y`"));
    }

    #[test]
    fn splice_rejects_a_readme_with_no_sentinels() {
        let dir = tempdir();
        let path = dir.join("README.md");
        std::fs::write(&path, "no sentinels here").unwrap();
        let err = splice(&path, "whatever").expect_err("no sentinels");
        assert!(err.to_string().contains("RESULTS:START"));
    }

    #[test]
    fn splice_replaces_content_between_sentinels() {
        let dir = tempdir();
        let path = dir.join("README.md");
        std::fs::write(
            &path,
            "before\n<!-- RESULTS:START -->\nold stuff\n<!-- RESULTS:END -->\nafter\n",
        )
        .unwrap();
        splice(&path, "NEW\n").expect("ok");
        let after = std::fs::read_to_string(&path).unwrap();
        assert!(after.contains("NEW"));
        assert!(!after.contains("old stuff"));
        assert!(after.contains("before"));
        assert!(after.contains("after"));
    }

    #[test]
    fn passhatfew_is_deterministic_and_coverages_are_proportions() {
        let a = passhatfew::run(7);
        assert_eq!(a, passhatfew::run(7));
        assert_eq!(a.0.len(), passhatfew::TASK_COUNTS.len());
        for c in a.0.iter().chain(a.1.iter()) {
            assert!((0.0..=1.0).contains(c));
        }
    }

    #[test]
    fn ppilabels_is_deterministic_and_coverages_are_proportions() {
        let a = ppilabels::run(7, 30);
        assert_eq!(a, ppilabels::run(7, 30));
        assert!((0.0..=1.0).contains(&a.0) && (0.0..=1.0).contains(&a.1));
        assert!(a.2 > 0.0 && a.3 > 0.0);
    }

    #[test]
    fn pairedn_power_is_deterministic_and_paired_wins_when_correlated() {
        let a = pairedn::power(7, 0.6, 500);
        assert_eq!(a, pairedn::power(7, 0.6, 500));
        assert!((0.0..=1.0).contains(&a.0) && (0.0..=1.0).contains(&a.1));
        assert!(a.1 > a.0);
    }

    fn tempdir() -> PathBuf {
        use std::sync::atomic::{AtomicU64, Ordering};
        static COUNTER: AtomicU64 = AtomicU64::new(0);
        let n = COUNTER.fetch_add(1, Ordering::SeqCst);
        let base = std::env::temp_dir().join(format!(
            "bench-report-test-{}-{}",
            std::process::id(),
            n
        ));
        let _ = std::fs::remove_dir_all(&base);
        std::fs::create_dir_all(&base).unwrap();
        base
    }
}
