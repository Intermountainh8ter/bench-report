# bench-report

Shared `make_report` for the pre-registered bench suite. Each crate's
pre-registration says "Results live in `results/*.json`; README numbers
are rendered from committed JSON by `scripts/make_report`" — this is that
renderer.

## Usage

```
bench-report list --dir <crate>/results/
bench-report render --dir <crate>/results/ --fields verdict,asr,ci_lo,ci_hi
bench-report render --dir <crate>/results/ --fields verdict,n --splice-into <crate>/README.md
```

List prints every result file's top-level keys so you can decide which
fields to render. Render emits a Markdown table — to stdout by default,
or spliced into a README between the sentinel comments
`<!-- RESULTS:START -->` and `<!-- RESULTS:END -->`.

## Coverage of repeated judge queries

`bench-report coverage --seed 7 --out results/2012-judge-repeat-coverage.json`
simulates 50 items with 10 repeated binary verdicts each (true mean 0.5,
within-item correlation rho) and compares a naive repeat-level Wald interval
with an item-clustered bootstrap interval over 2000 replications. At rho 0.5
the naive interval covers 0.712 and the clustered bootstrap 0.9415; at rho 0
they cover 0.946 and 0.9415 (`/coverage` in the results file). Synthetic data
only; it says nothing about any particular judge.

## Stopping under drift

`bench-report drift-stop --seed 7 --out results/2018-drift-false-stop.json`
simulates a binary item stream with accuracy 0.5 for the first 100 items and
a step up after that, stopped by a Wald rule (first check at item 30, stop at
a 95% half-width of at most 0.05). The stopped interval excludes the
post-drift accuracy in 0.612 of 2000 runs at step 0.20 and 0.0485 at step 0.00
(`/false_stop_rate_by_drift` in the results file). Synthetic data only.

## pass^k under unequal task difficulty

`bench-report pass-hat --seed 7 --out results/2030-pass-hat-spread.json`
draws 40 tasks with 8 trials each, per-task success Beta-distributed with mean
0.7, and compares the tau-bench pass^k estimator with p^k from the pool's
observed mean over 2000 replications. At k=4 the gap is 0.1718 for a
high-spread pool (concentration 2) and 0.0012 for a low-spread pool
(concentration 200); at k=8 it is 0.2327 and 0.0017 (`/pass_hat_k` in the
results file). Synthetic data only.

## Sizing a paired flip-rate check

`bench-report flip-sizing --seed 7 --out results/2031-flip-sizing.json`
simulates paired prompt sets at a true flip rate and finds the smallest paired
count, on a grid of step 100, at which the 95% interval lower bound is above
zero in at least 80% of 2000 draws. At rate 0.0016 a Wilson interval needs
1000 pairs and a Wald interval 3500 (`/min_pairs_at_80pct_power/0.0016` and
`/min_pairs_at_80pct_power_wald/0.0016` in the results file). Synthetic data
only.

## Top-1 recovery against judge repeats

`bench-report judge-top1 --seed 7 --out results/2032-judge-top1.json`
simulates picking the best of 10 candidates (true pass rates evenly spaced
0.30 to 0.70) from binary judge verdicts averaged over 1 to 15 repeats, over
4000 replications. Going from 5 to 15 repeats lifts top-1 recovery from 0.27025
to 0.40425 at rho 0 (gain 0.134) and from 0.1745 to 0.23725 at rho 0.75 (gain
0.06275) (`/top1_gain_n5_to_n15` and `/top1_recovery_by_repeats` in the
results file). The pre-registered ceiling of 0.05 at rho 0.75 was exceeded, so
that part of the hypothesis is refuted. Synthetic data only.

## pass^k estimator error against attempts per task

`bench-report pass-hat-attempts --seed 7 --out results/2033-pass-hat-attempts.json`
draws 40 tasks with Beta-distributed per-task success (mean 0.7,
concentration 2) and scores the combinatorial pass^4 estimate against the
pool's true mean of p^4 over 2000 replications. With 4 attempts per task the
RMSE is 0.05502 and the bias -0.00091; with 32 attempts the RMSE is 0.01702
(`/rmse_k4/n4`, `/bias_k4/n4` and `/rmse_k4/n32` in the results file). All
pre-registered bounds held. Synthetic data only.

## Why Rust

Every tool in this suite is Rust. A shell `make_report` would have
diverged by now; a shared Rust tool stays consistent across every
crate's result shape.

## What this does NOT do

- Compute metrics. The result files are produced by each crate's own
  binary; this tool just renders them.
- Validate pre-reg clauses. That is the crate's own verdict field;
  this tool prints whatever the file says.
- Silent n/a. A render that is missing any requested field exits 1
  with the missing path named — a reviewer sees drift, not a blank cell.

## License

MIT.

## pass^k floor of a constant responder

`bench-report pass-hat-floor --seed 7 --out results/2034-pass-hat-floor.json`
draws 40 tasks with 8 trials each and scores a deterministic responder that
passes a task on all trials with probability 0.4, and a stochastic responder
with per-trial success 0.4, using the tau-bench pass^k estimator over 2000
replications. At k=4 the constant responder scores 0.3989375000000002 and the
stochastic one 0.025803750000000104; the first k where they differ by more
than 0.10 is 2 (`/floor/constant/pass_hat_k4`, `/floor/stochastic/pass_hat_k4`
and `/floor/first_separation_k` in the results file). All pre-registered
bounds held. Synthetic data only.
## pass^k gap against within-task attempt correlation

`bench-report pass-hat-corr --seed 7 --out results/2035-pass-hat-corr.json`
draws 40 tasks with 8 attempts each, every task at success probability 0.7,
where each attempt copies a per-task latent bit with probability rho, and
reports the mean gap between the tau-bench pass^k estimate and p^k from the
pool's observed mean over 2000 replications. At k=4 the gap is 0.12624 at rho
0.5 and -0.00243 at rho 0 (`/gap_by_correlation/rho_0.5/k_4/mean_gap` and
`/gap_by_correlation/rho_0/k_4/mean_gap` in the results file). All
pre-registered bounds held. Synthetic data only.

## Bootstrap coverage on pass^k

`bench-report pass-hat-ci --seed 7 --out results/2036-pass-hat-ci.json`
draws 40 tasks with 8 attempts each (Beta per-task success, mean 0.7,
concentration 2) and counts how often a 95% percentile bootstrap interval
(200 resamples, 2000 replications) contains the pool's true mean of q^k. At
k=4 a run-level bootstrap that resamples the 8 attempt rounds covers 0.6325 and
a task-cluster bootstrap 0.9985; at k=8 they cover 0.4785 and 0.9935
(`/coverage/run_bootstrap/k4`, `/coverage/task_bootstrap/k4` and the k8 leaves
in the results file). Both pre-registered bounds held; the task-cluster
interval is conservative, not exact. Synthetic data only.

## Allocating a fixed audit of judge-selected answers

`bench-report audit-alloc --seed 7 --out results/2037-audit-alloc.json`
simulates 200 prompts with 4 candidates each, a noisy judge that selects one
candidate per prompt, and an audit of 40 selections drawn uniformly or
enriched toward small judge margins, scored by the RMSE of an
inverse-probability-weighted corrected success rate over 4000 replications.
Uniform allocation gives an RMSE of 0.078594983940915 and enriched allocation
0.08370974898767702, a difference of 0.005114765046762018
(`/allocation/uniform_rmse`, `/allocation/enriched_rmse` and
`/allocation/enriched_minus_uniform_rmse` in the results file). The
pre-registered direction (enriched lower) is refuted. Synthetic data only.

## Detecting a position-biased judge by swap consistency

`bench-report swap-detect --seed 7 --out results/2041-swap-detect.json`
simulates a pairwise judge that shows each pair in both orders; each verdict
is forced to the first-shown answer with probability 0.10, otherwise it picks
the better answer with probability 0.95. A judge is flagged when the
inconsistent-pair share exceeds 0.15, over 3000 replications per cell. At
bias 0.10 the flag rate is 0.6827 at 50 pairs, 0.7003 at 100 pairs and 0.918
at 400 pairs; at bias 0 it is 0.1060, 0.026 and 0 (`/detection_rate_by_bias`
in the results file). The pre-registered bound of under 0.60 at 100 pairs was
exceeded and the false-flag bound of 0.10 was exceeded at 50 pairs, so those
parts of the hypothesis are refuted; the 400-pair bound held. Synthetic data
only.

## Power of a paired flip check

`bench-report flip-power --seed 7 --out results/2043-flip-power.json`
simulates paired refusal decisions with a refuse-to-comply flip rate of 0.02
and a comply-to-refuse rate of 0.005 per prompt, and reports the share of 2000
draws in which a two-sided exact McNemar test at alpha 0.05 rejects. Power is 0.0975 at 200 pairs, 0.4605 at 500 and 0.83 at 1000 (`/power/n200_flip0.02`, `/power/n500_flip0.02` and `/power/n1000_flip0.02` in the results file). All pre-registered bounds held.
Synthetic data only.

## Pipeline-level variance against item count

`bench-report pipeline-coverage --seed 7 --out results/2052-pipeline-coverage.json`
simulates a shared pipeline-level offset (sd 0.05) on item success around a
true mean of 0.5, over 4000 replications. A Wald interval from one pipeline
covers the true mean in 0.8715 of runs at 50 items and 0.27125 at 3200 items
(`/coverage_single_pipeline/n50` and `/coverage_single_pipeline/n3200` in the
results file); a t interval over 5 pipelines covers 0.9545 at 50 items and
0.94575 at 3200 items (`/coverage_t5_pipelines/n50` and
`/coverage_t5_pipelines/n3200`). All pre-registered bounds held. Synthetic
data only.

## Width of the pass^k interval against task count

`bench-report pass-hat-width --seed 7 --out results/2092-pass-hat-width.json`
draws task pools with 8 attempts per task, Beta-distributed per-task success
(concentration 2), and reports the mean 95% task-bootstrap interval width of
pass^k over 300 replications, plus the share of draws where a model with mean
0.65 scores at least as high as one with mean 0.7. At pass^4 the width is
0.3407761904761902 at 20 tasks and 0.11186404761904754 at 200 tasks; the
misorder share is 0.36 at 20 tasks and 0.05 at 200 tasks (`/grid/0` and
`/grid/9` in the results file). The width at k=8 exceeds the width at k=1 at
every task count. The pre-registered bound of under 0.10 at 200 tasks was not
met, so that part of the hypothesis is refuted. Synthetic data only.

## pass^4 gap sign against runs per task

`bench-report pass-hat-runs --seed 7 --out results/2095-pass-hat-runs.json`
draws 50 tasks per model from independent Beta pools (concentration 2, means
0.70 and 0.65) and counts replications where the worse model's pass^4 estimate
is at least the better model's, over 2000 replications. The wrong-sign share
is 0.282 at 4 runs per task and 0.1735 at 64 (`/summary/sign_flip_share_by_runs/4`
and `/summary/sign_flip_share_by_runs/64` in the results file), a drop of
0.1085 (`/summary/drop_4_to_64`). The share at 64 runs fell in the
pre-registered 0.15 to 0.30 range, but the drop exceeded the pre-registered
0.10 bound, so that part of the hypothesis is refuted. Synthetic data only.

## pass^k against a constant-responder floor

`bench-report pass-hat-cross --seed 7 --out results/2099-pass-hat-cross.json`
draws 40 tasks with 8 trials each, per-task success Beta-distributed (mean 0.7,
concentration 2), and compares the mean tau-bench pass^k over 2000
replications with a constant responder that passes 0.38 of tasks on every
trial, so its pass^k is 0.38 at every k. The model is 0.3222 above the floor at
k=1 (`/summary/margin_at_k1`), at 0.42020089285714224 at k=4 and
0.3778866071428578 at k=5, so the first k below the floor is 5
(`/summary/first_k_model_below_floor` and `/summary/model_pass_hat_by_k` in
the results file). The pre-registered range of 5 to 6 held. Synthetic data
only.

## Constant-responder pass^k floor across spread

`bench-report pass-hat-crossgrid --seed 7 --out results/2104-pass-hat-crossgrid.json`
repeats the constant-responder floor comparison (floor 0.38, per-task mean
0.7, 40 tasks, 8 trials, 2000 replications) at Beta concentrations 2, 8 and
32. The first k at which the model's mean pass^k falls below the floor is 5,
4 and 3 respectively, a gap of 2 between concentration 2 and 32
(`/summary/first_k_below_floor` and `/summary/crossover_gap_c2_minus_c32` in
the results file). The pre-registered prediction held. Synthetic data only.

## Raw agreement against Cohen's kappa

`bench-report kappa-gap --seed 7 --out results/2141-kappa-gap.json`
simulates two independent binary raters, each with accuracy 0.9 against the
true label, over 1000 items and 2000 replications. Mean raw agreement is
0.8198894999999992 at base rate 0.95 and 0.819751999999999 at base rate 0.5,
while mean kappa falls from 0.6392799431405017 to 0.2523328971629138 (gap
0.5675566028370853 at base rate 0.95; `/kappa_by_base_rate` in the results
file). All pre-registered bounds held. Synthetic data only.

## Tie zone and the flip rate

`bench-report tie-flip --seed 7 --out results/2142-tie-flip.json` simulates
a pairwise judge with fixed position bias 0.5 and noise sd 0.5 on 100000 pairs
per width, with a tie when the score magnitude is within the tie width. The
flip rate, counted only where both order verdicts are decisive, falls from
0.36353 at width 0 to 0.0088 at width 1.0, while the tie rate rises from 0.0
to 0.58237 and the first-position pick rate among decisive verdicts rises from
0.672455 to 0.7823551947896463 (`/summary/flip_rate_by_tie_width`,
`/summary/tie_rate_by_tie_width` and
`/summary/first_position_pick_rate_by_tie_width` in the results file). All
pre-registered bounds held; the width-0 flip rate was above the 0.15 to 0.35
range guessed in the proposal. Synthetic data only.

## False separation under interval-overlap rules

`bench-report overlap-rule --seed 7 --out results/2152-overlap-rule.json`
draws two equal systems (40 tasks, Beta-distributed per-task success with mean
0.7 and concentration 2, independent task draws) and calls them different when
their 95% intervals do not overlap, over 2000 replications. A pooled
Beta-posterior interval that ignores task clustering falsely separates them in
0.0265 of runs at 3 trials per task, 0.0675 at 5, 0.1665 at 10 and 0.314 at
20; an item-clustered bootstrap interval does so in 0.0045, 0.0075, 0.0115 and
0.009 (`/summary/false_separation_rate_by_rule` in the results file). The
pre-registered bound of at least 0.10 for the pooled rule at 5 trials was not
met (0.0675), so that part of the hypothesis is refuted; the clustered
bootstrap stayed at or below 0.05. Non-overlap is a conservative rule, so the
pooled rule's error grows with trials per task rather than shrinking.
Synthetic data only.

## Release-gate verdict flips under re-judging

`bench-report gate-flip --seed 7 --out results/2159-gate-flip.json`
simulates 200 items with true pass rate 0.7, re-judged twice with an
independent per-item flip probability of 0.064, and reports the share of 2000
pools whose pass/fail gate verdict differs between the two re-judgings. With
the threshold at the pool pass rate the gate flips in 0.159 of pools
(`/gate_verdict/flip_fraction_at_threshold`), below the pre-registered floor of
0.30; with the threshold 0.05 lower it still flips in 0.1125, above the
pre-registered 0.05 ceiling (`/gate_verdict/flip_fraction_by_threshold_offset`).
Both parts of the hypothesis are refuted. The worst case in the grid is a
threshold 0.025 below the pool pass rate, at 0.5. Synthetic data only.
## Release-gate flips against whole-agent runs

`bench-report run-gate-flip --seed 7 --out results/2163-run-gate-flip.json`
draws 100 tasks with Beta-distributed per-task success (mean 0.7,
concentration 2) and a gate that passes when the k-run average pass rate is at
least the pool mean minus 0.02. Two independent k-run averages on the same pool
give opposite verdicts in 0.4175 of 2000 pools at k=1, 0.104 at k=9 and 0.027
at k=16 (`/verdict_flip/share_at_k` in the results file). All pre-registered
bounds held. Synthetic data only.

## Coverage of repeated judge verdicts at few items

`bench-report judge-repeat-small --seed 7 --out results/2175-judge-repeat-small.json`
repeats the judge-repeat design (10 verdicts per item, true mean 0.5, 2000
replications) at 10, 20 and 50 items and compares an item-clustered percentile
bootstrap (200 resamples) with a t interval on per-item means. At 10 items and
rho 0.5 the t interval covers 0.945 and the bootstrap 0.9125 (`/coverage/by_items/n10/rho_0.5/item_t`
and `/coverage/by_items/n10/rho_0.5/percentile_bootstrap` in the results
file). The design effect gives 1.8181818181818181 effective ratings per 10
repeats at rho 0.5 (`/coverage/by_items/n10/rho_0.5/effective_ratings_per_10_repeats`).
Both pre-registered bounds held. Synthetic data only.

## Pass-rate intervals at few items

`bench-report pass-rate-small --seed 7 --out results/2179-pass-rate-small.json`
scores a Beta(1,1) equal-tailed credible interval, a Wilson interval and a
200-resample percentile bootstrap for one binary pass rate over 2000
replications. At 20 items and true rate 0.9 the Beta interval covers 0.957, the
Wilson interval 0.957 and the percentile bootstrap 0.8735
(`/coverage/beta_posterior_at_n20_p0_9`, `/coverage/wilson_at_n20_p0_9` and
`/coverage/percentile_bootstrap_at_n20_p0_9` in the results file). The
pre-registered claim that Beta and Wilson differ by at least 0.01 there is
refuted; the Beta and bootstrap parts held. Synthetic data only.

## Majority-vote trial count against flip probability

`bench-report majority-vote --seed 7 --out results/2180-majority-vote.json`
simulates 2000 items per cell with binary judge trials that each return the
item's minority verdict with a given flip probability, and finds the smallest
odd trial count (grid 1 to 31) whose majority vote matches the 51-trial
majority in at least 95% of items. At flip 0.05 the count is 3, at flip 0.2 it
is 7 (agreement 0.97, interval 0.962 to 0.978), and at flip 0.4 the threshold
is not reached on the grid (agreement 0.896 at 31 trials)
(`/majority_vote/trials_at_95pct_flip0_05`, `/majority_vote/trials_at_95pct_flip0_2`,
`/majority_vote/agreement_at_that_count`, `/majority_vote/agreement_ci_lo` and
`/majority_vote/agreement_ci_hi` in the results file). All pre-registered
bounds held. Synthetic data only.

## Swap-consistency test against judge accuracy

`bench-report swap-accuracy --seed 7 --out results/2182-swap-accuracy.json`
sweeps the pairwise judge's base accuracy at 100 pairs and flags a judge when
its inconsistent-pair share exceeds 0.15, over 3000 replications. At position
bias 0.10 the flag rate is 0.7003333333333334 at accuracy 0.95 and
0.11533333333333333 at accuracy 0.99 (`/detection_rate_by_accuracy/0.95` and
`/detection_rate_by_accuracy/0.99` in the results file); at bias 0 the
false-flag rate is 1.0 at accuracy 0.60 (`/false_flag_rate_by_accuracy/0.60`).
All pre-registered bounds held. Synthetic data only.

## pass^4 interval coverage at few tasks

`bench-report pass-hat-few --seed 7 --out results/2183-pass-hat-few.json`
draws pools of 5, 10 and 20 tasks with 8 attempts each (Beta per-task success,
mean 0.7, concentration 2) and scores 95% percentile bootstrap intervals on
pass^4 against the pool's true mean of q^4 over 2000 replications. At 10 tasks
the task-cluster bootstrap covers 0.9905 and the run-level bootstrap 0.7645
(`/coverage/task_bootstrap/t10_k4` and `/coverage/run_bootstrap/t10_k4` in the
results file); at 5 tasks they cover 0.951 and 0.7465. The pre-registered
expectation that task-cluster coverage at 10 tasks falls below 0.95 is
refuted (it is conservative there); the run-level bound held. Synthetic data
only.

## Jury size under shared errors

`bench-report jury-vote --seed 7 --out results/2185-jury-vote.json`
simulates majority votes of judges with independent accuracy 0.7 over 20000
replications, where with probability rho all judges copy one common verdict.
The smallest odd jury size on the grid 1 to 31 that reaches 0.9 accuracy is 9
at rho 0, 11 at rho 0.1 and 27 at rho 0.3 (`/jury_vote/min_n_rho0`,
`/jury_vote/min_n_rho0_1` and `/jury_vote/min_n_rho0_3` in the results file).
The pre-registered expectation of 9 at rho 0 held; the expectation that no
size reaches 0.9 at rho 0.3 is refuted. Synthetic data only.

## Rogan-Gladen correction of a judge-measured rate

`bench-report rogan-gladen --seed 7 --out results/2186-rogan-gladen.json`
simulates a judge with sensitivity 0.9 and specificity 0.8 scoring 500 items,
with sensitivity and specificity re-estimated each draw from a calibration set
of 100 items per class, over 2000 replications. At true prevalence 0.05 the
delta-method interval around the Rogan-Gladen estimate covers 0.958 and the
raw Wald interval 0.0 (`/coverage/corrected/n_cal100_prev0.05` and
`/coverage/raw/n_cal100_prev0.05` in the results file); the raw rate's bias is
0.185 there. The estimate leaves [0,1] in 0.2025 of draws at that cell
(`/out_of_range_share/n_cal100_prev0.05`). The pre-registered range of 0.80 to
0.93 was exceeded, so the hypothesis is refuted: clipping did not pull coverage
below nominal. Synthetic data only.

## Winner's curse when picking the top model

`bench-report winner-curse --seed 7 --out results/2187-winner-curse.json`
scores N models with true accuracies 0.60 + 0.01 i once each on a fixed item
count, selects the highest observed score, and reports the winner's mean
observed-minus-true accuracy over 4000 replications. At N=10 and 200 items the
bias is 0.03959625 and the winner is the true best in 0.35175 of replications;
at 1000 items the bias is 0.01110525 (`/winner_bias_mean_n10`,
`/winner_is_true_best_n10` and `/winner_bias_mean_n10_items1000` in the
results file). All pre-registered bounds held. Synthetic data only.

## pass@k estimator bias against samples per task

`bench-report pass-at-k --seed 7 --out results/2189-pass-at-k-bias.json`
draws 100 tasks with Beta-distributed per-task success (mean 0.3,
concentration 2) and compares the plug-in 1-(1-c/n)^k with the Chen et al.
unbiased estimator against the pool's true mean of 1-(1-p)^k over 4000
replications. At n=5 samples per task the plug-in pass@5 bias is -0.08152; at
n=40 it is -0.01021 (`/bias_plugin_n5_k5` and `/bias_plugin_n40_k5` in the
results file). The unbiased estimator's largest absolute bias on the grid is
0.00057 (`/max_abs_bias_unbiased`). All pre-registered bounds held. Synthetic
data only.

## Prediction-powered interval against gold labels alone

`bench-report ppi-labels --seed 7 --out results/2191-ppi-labels.json`
simulates a judge with sensitivity 0.9 and specificity 0.8 scoring 2000 items
(true pass rate 0.5) and compares a normal-approximation prediction-powered 95%
interval with a Wilson interval on the gold labels alone, over 4000
replications. At 30 gold labels the prediction-powered interval covers 0.935
and the Wilson interval 0.96225 (`/coverage_by_labels/30/ppi` and
`/coverage_by_labels/30/wilson` in the results file). The pre-registered claim
that prediction-powered coverage at 30 labels is below 0.93 is refuted; the
Wilson bound of at least 0.93 held. Synthetic data only.

## Top-1 correctness against item count

`bench-report top1-items --seed 7 --out results/2192-top1-items.json`
scores 8 models (true accuracies 0.60 to 0.67, gap 0.01) on 50, 200 and 1000
items over 2000 replications. The observed top model is the true best in 0.204
of runs at 50 items, 0.339 at 200 and 0.565 at 1000
(`/top1_correct_by_items`), while the mean bootstrap rank-1 probability of the
observed top model is 0.4726 at 50 items, 0.5264 at 200 and 0.6377 at 1000
(`/mean_bootstrap_rank1_prob_by_items`). The pre-registered floor of 0.60 at
1000 items was not met, so that part of the hypothesis is refuted; the other
two bounds held. Synthetic data only.

## Family-wise false claims across all model pairs

`bench-report pairs-fwer --seed 7 --out results/2193-pairs-fwer.json`
scores M models with identical true accuracy 0.7 on 200 items and tests every
pair with a two-sided McNemar z test at alpha 0.05, over 2000 replications.
The uncorrected false-claim rate is 0.5335 at M=8 and 0.848 at M=16; with Holm
correction it is 0.0305 at M=8 (`/false_claim_rate/uncorrected/m8`,
`/false_claim_rate/uncorrected/m16` and `/false_claim_rate/holm/m8` in the
results file). All pre-registered bounds held. Synthetic data only.

## Items needed, unpaired versus paired

`bench-report paired-n --seed 7 --out results/2194-paired-n.json` finds, for
two models at accuracy 0.60 and 0.57, the smallest item count on a grid of
step 50 at which an unpaired two-proportion z test and a paired McNemar z test
each reach 80% power over 2000 draws per point. At item-level correlation 0.6
the unpaired test needs 3400 items and the paired test 1700, a ratio of 2.0;
at correlation 0 both need 4200 (ratio 1.0)
(`/min_n_unpaired/rho_0_6`, `/min_n_paired/rho_0_6` and
`/n_ratio_unpaired_over_paired/rho_0_6` in the results file). All
pre-registered bounds held. Synthetic data only.

## Single-run gains between equal systems

`bench-report single-run-gain --seed 7 --out results/2197-single-run-gain.json`
scores two systems of identical true accuracy 0.6 once each on shared tasks
(per-task success Beta-distributed, concentration 2) and counts how often
system A is ahead by at least 2 points over 4000 replications. The false-win
rate is 0.214 at 500 tasks and 0.00775 at 5000 tasks
(`/false_win_rate_by_tasks/500` and `/false_win_rate_by_tasks/5000` in the
results file). All pre-registered bounds held. Synthetic data only.

## Rank agreement of random item subsets

`bench-report subset-rank --seed 7 --out results/2198-subset-rank.json`
fixes one 2000-item benchmark where model A scores 0.60 and model B 0.58
(item-level correlation 0.5) and draws 2000 random subsets per size. A strictly
ahead of B on the subset, matching the full benchmark, happens in 0.729 of
draws at 250 items and 0.833 at 500 items, against 0.5555 at 50 items
(`/subset_rank/correct_order_n250_gap2`, `/subset_rank/correct_order_n500_gap2`
and `/subset_rank/correct_order_n50_gap2` in the results file). All
pre-registered bounds held. Synthetic data only.

## False gains from serving-config flips

`bench-report serving-flip --seed 7 --out results/2199-serving-flip.json`
simulates one model with accuracy 0.6 under two serving configs, each item
discordant between them with probability 0.1 in a random direction, so config
A has no true advantage. Over 4000 replications at 500 items, A shows a gain
of at least 2 points in 0.0855 of runs and the exact McNemar test flags a
difference in 0.03775; at 5000 items the gain rate is 0 (`/summary/false_gain_rate_2pt`,
`/summary/mcnemar_flag_rate_n500` and `/false_gain_rate_by_items/5000` in the
results file). All pre-registered bounds held. Synthetic data only.

## Winner-set size under a paired bootstrap

`bench-report winner-set --seed 7 --out results/2200-winner-set.json`
simulates 10 models with true accuracy 0.60 to 0.69 in steps of 0.01 on shared
items (pairwise outcome correlation about 0.5) and builds a 95% paired-bootstrap
max-statistic winner set over 1000 replications. The mean set size is 9.106 at
200 items, 5.192 at 1000 items and 2.972 at 4000 items
(`/winner_set/mean_set_size_n200`, `/winner_set/mean_set_size_n1000` and
`/winner_set/mean_set_size_n4000` in the results file). The true best model was
in the set in 1.0 of replications at every item count
(`/best_inclusion/best_inclusion_n1000`). All pre-registered bounds held.
Synthetic data only.

## Model-specific leakage and leaderboard rank

`bench-report contam-rank --seed 7 --out results/2201-contam-rank.json`
simulates 10 models on an accuracy ladder (0.55 to 0.82 in steps of 0.03)
over 2000 items, where two lower-half models each answer a leaked fraction of
items correctly, over 2000 replications. At a 10% leak Kendall tau between the
clean and contaminated ranking is 0.9401 and the top-1 change rate 0.0; with
two upper-half leakers at 20% tau is 0.9071 and the top-1 change rate 0.163
(`/contam_rank` in the results file). The pre-registered floor of 0.80 held.
Synthetic data only.

## Repetition ceiling against intraclass correlation

`bench-report variance-ceiling --seed 7 --out results/2202-variance-ceiling.json`
simulates 100 items with Beta-distributed per-item success (mean 0.5) and R
repeated binary runs each, and divides the item-cluster bootstrap half-width
by the half-width computed on the true per-item probabilities, over 2000
replications. At intraclass correlation 0.5 the ratio is 1.0493480627023972
at R=10 and 1.4157521177537504 at R=1 (`/variance_ceiling/halfwidth_ratio_r10_icc050`
and `/variance_ceiling/halfwidth_ratio_r1_icc050` in the results file). All
pre-registered bounds held. Synthetic data only.

## Seed noise against item noise

`bench-report seed-item --seed 7 --out results/2203-seed-item.json` draws N
items with Beta-distributed success probability (mean 0.6, concentration 4)
and R binary runs per item, then splits the variance of the mean score into an
item term and a run term with one-way ANOVA mean squares, averaged over 2000
replications. At 500 items the item share is 0.5549 at 5 runs per item, 0.2001
at 1 run and 0.8334 at 20 runs (`/seed_item/item_share_n500_r5`,
`/seed_item/item_share_n500_r1` and `/seed_item/item_share_n500_r20` in the
results file). The pre-registered floor of 0.80 at 5 runs was not met, so the
hypothesis is refuted: at that run count the run term is the larger part. At
1 run the run term is design-fixed, not estimated. Synthetic data only.

## Rank reversals across prompt variants

`bench-report prompt-rank --seed 7 --out results/2204-prompt-rank.json`
simulates 10 models on an accuracy ladder (0.60 to 0.78, steps of 0.02), each
with an independent per-variant accuracy shift, over 20000 replications. At a
shift SD of 2 points, scoring on one prompt variant reverses 0.24099 of
adjacent model pairs and the mean of 16 variants reverses 0.00257
(`/prompt_rank/reversal_share_v1_sd2` and `/prompt_rank/reversal_share_v16_sd2`
in the results file). All pre-registered bounds held. Synthetic data only.

## Adaptive allocation against rank recovery

`bench-report adaptive-alloc --seed 7 --out results/2206-adaptive-alloc.json`
simulates 10 models on an accuracy ladder (0.40 to 0.70) over 25 items with
Beta-distributed per-item success (concentration 2) and compares the correctly
ordered share of the 45 model pairs under uniform allocation and under a 20%
pilot then variance-proportional allocation at equal total runs, over 2000
replications. At 250 runs per model the shares are 0.9377 uniform and 0.9378667
adaptive, a gain of 0.0001667 (`/adaptive_alloc/correct_order_gain_n250`); at
1000 runs the gain is -0.000889 (`/adaptive_alloc/correct_order_gain_n1000`).
The pre-registered range of -0.01 to 0.03 held. Synthetic data only.

## Ranking near the accuracy ceiling under label error

`bench-report label-ceiling --seed 7 --out results/2207-label-ceiling.json`
simulates 10 models at true accuracies evenly spaced from 0.90 to 0.98 on 1000
items with four-option answers, where a share e of labels is wrong, over 2000
replications. The correctly ordered share of the 9 adjacent pairs is 0.80794
at e=0 and 0.79247 at e=0.06, a drop of 0.01547 (`/rank_accuracy_at_ceiling_margin/correct_order_n1000_e000`,
`/correct_order_n1000_e006` and `/drop_n1000_e006` in the results file). The
pre-registered range of 0.005 to 0.05 held. Synthetic data only.

## Tiers from overlapping bootstrap rank intervals

`bench-report rank-tier --seed 7 --out results/2208-rank-tier.json` simulates
10 models at true accuracies 0.50 to 0.68 in steps of 0.02, builds 80%
bootstrap rank intervals (200 resamples), chains overlapping intervals into
tiers, and averages over 500 replications. The share of the 9 true adjacent
pairs placed in different tiers is 0.04333 at 200 items and 0.77267 at 5000
items (`/tier_separated_true_pair_share/n200` and `/n5000` in the results
file); the share of tiers whose members are contiguous in the true order is
0.93893 at 200 items and 1 at 5000 items (`/tier_contiguous_share/n200` and
`/n5000`). The pre-registered bounds (at most 0.25 at 200 items, at least 0.60
at 5000 items) held. Synthetic data only.

## Rank reversal under a wrong-answer penalty

`bench-report penalty-rank --seed 7 --out results/2211-penalty-rank.json`
simulates 10 models on 500 items, with accuracy-when-answering rising from 0.70
to 0.88 and answer rate falling from 1.00 to 0.55 down the ladder, scored as
correct minus lambda times wrong over 2000 replications. The share of the 45
model pairs whose order reverses against lambda 0 is 0.04879 at lambda 0.25,
0.14343 at lambda 0.5, 0.47259 at lambda 1 and 0.78754 at lambda 2
(`/reversal_share_by_lambda/lambda_0_25` through `/lambda_2` in the results
file). The pre-registered bounds (at least 0.30 at lambda 1, non-decreasing
across the grid) held. Synthetic data only.
