# Pre-registration additions

## 2026-12-06T03:37:31Z judge-repeat-coverage proposal:483f1f0bc3f572392590c2ff9423ae92966048b577c86f317488f884259dc26b

Hypothesis: with 50 items, 10 repeats per item and intra-item correlation
rho = 0.5 on binary judge verdicts (true mean 0.5), the empirical coverage of
a nominal 95% naive repeat-level Wald interval for the mean verdict is below
0.85, while the item-clustered percentile bootstrap interval (200 resamples of
items) covers at least 0.92, over 2000 seeded replications.

Data: synthetic, in-process splitmix64 generator, seed 7. Each item draws a
latent bit; each repeat copies it with probability rho, else draws a fresh
Bernoulli(0.5) verdict, so the within-item correlation equals rho.

Metric: /coverage/naive_at_rho_0.5. Expected direction: below 0.85.

Falsifier: naive coverage at rho 0.5 of at least 0.90, or clustered bootstrap
coverage at rho 0.5 below 0.90.

## 2026-12-06T04:00:52Z drift-false-stop proposal:8b8db5005f3487acec51fd895e3b63644c7368b9dc38b563f22bbd325e7ce580

Hypothesis: with true accuracy 0.5 for the first 100 items then 0.5 plus a
step (0.20 gives 0.7), a Wald-interval stopping rule (checked from item 30,
stop when the 95% half-width is at most 0.05) stops with an interval
excluding the post-drift accuracy in at least 30% of 2000 seeded runs, while
with no drift (step 0.00, target 0.5) it excludes the target in at most 10%
of runs.

Metric: /false_stop_rate_by_drift/0.20. Expected direction: at least 0.30.
Step 0.00 at most 0.10.

Falsifier: false-stop rate at step 0.20 below 0.20, or at step 0.00 above 0.15.

## 2026-12-06T04:50:30Z pass-hat-spread proposal:9816114b5a33f04e38edf5729e38f8a2013feffc8a52498c1258f8220dc65953

Hypothesis: with mean per-task success fixed at 0.7, 40 tasks and 8 trials
each, a high-spread Beta pool (concentration 2) gives a tau-bench pass^k
estimate at k=4 at least 0.10 above the i.i.d. p^k value computed from the
pool's observed mean, while a low-spread pool (concentration 200) stays
within 0.03 of it, averaged over 2000 seeded replications.

Metric: /pass_hat_k/gap_k4_high_spread. Expected direction: positive, at
least 0.10.

Falsifier: high-spread gap at k=4 below 0.10, or low-spread gap above 0.03.

## 2026-12-06T04:54:38Z flip-sizing proposal:74f794f080a76e25231f406a5176e1cafb62be77fadb7454f313df09093bf0cf

Hypothesis: at a true paired flip rate of 0.0016, a 95% Wilson interval lower
bound exceeds zero in at least 80% of 2000 seeded draws only at 1000 to 1200
paired prompts on a grid of step 100, while a Wald interval needs at least
twice as many.

Metric: /min_pairs_at_80pct_power/0.0016. Expected direction: Wilson minimum
paired count between 1000 and 1200.

Falsifier: Wilson minimum paired count at rate 0.0016 below 1000 or above 1200
on the grid, or the Wald count under twice the Wilson count.

## 2026-12-06T04:58:18Z judge-top1 proposal:5c8c379c30230f685e352dcbf9cf65dafa261e4b33abe526fee58fd311cbd9fb

Hypothesis: with 10 candidates whose true pass rates are evenly spaced from
0.30 to 0.70 and a judge verdict equal to a persistent per-candidate draw with
probability rho and a fresh draw otherwise, raising repeats from 5 to 15 lifts
top-1 recovery by at least 0.08 at rho 0 but by at most 0.05 at rho 0.75, over
4000 seeded replications.

Metric: /top1_gain_n5_to_n15/rho_0.75. Expected direction: positive, at most
0.05.

Falsifier: gain at rho 0.75 above 0.05, or gain at rho 0 below 0.08.

## 2026-12-06T05:02:40Z pass-hat-attempts proposal:ad7ed48d7a5f30ba7237118a954e1877f6cfa7f8cc769cb4ebf87c00c790cea5

Hypothesis: with 40 tasks, per-task success Beta-distributed with mean 0.7 and
concentration 2, and k=4, the combinatorial pass^k estimator has absolute mean
bias below 0.01 at n=4 attempts per task, and its RMSE against the pool's true
mean of p^4 at n=4 is between 0.04 and 0.07 and at least 1.4 times its RMSE at
n=32, over 2000 seeded replications.

Metric: /rmse_k4/n4. Expected direction: RMSE between 0.04 and 0.07.

Falsifier: RMSE at n=4 outside 0.04 to 0.07, absolute bias at n=4 of 0.01 or
more, or RMSE at n=4 below 1.4 times RMSE at n=32.

## 2026-12-06T05:20:08Z pass-hat-floor proposal:893db22d8f8ad3a8524b43773510903758ddbe63623e3da180ef6f0d0f0abe19

Hypothesis: with 40 tasks, 8 trials per task and a constant responder that
passes each task deterministically (all 8 trials) with task-inclusion
probability 0.4, mean pass^k of the constant responder stays within 0.02 of
0.4 at k=4 (and at every k in 1..8), while a stochastic responder with
per-trial success 0.4 falls to at most 0.05 at k=4; the separation margin of
0.10 is first exceeded at k=2, over 2000 seeded replications.

Metric: /floor/constant/pass_hat_k4. Expected direction: stays between 0.38
and 0.42.

Falsifier: mean constant-responder pass^4 outside 0.38 to 0.42, the stochastic
responder's pass^4 above 0.05, or first separation k other than 2.

## 2026-12-06T05:24:05Z pass-hat-corr proposal:88f67732694f036db0944d4ba0d35bdbecc625b620555b1c6d2bb9037b742f5a

Hypothesis: with 40 tasks, 8 attempts per task, every task at success
probability 0.7 and attempts copying a per-task latent bit with probability
rho, the mean gap between the tau-bench pass^k estimate and p^k from the
pool's observed mean at k=4 is between 0.10 and 0.16 at rho 0.5 and within
0.02 of zero at rho 0, over 2000 seeded replications.

Metric: /gap_by_correlation/rho_0.5/k_4/mean_gap. Expected direction: mean
gap between 0.10 and 0.16.

Falsifier: gap at rho 0.5, k=4 outside 0.10 to 0.16, or absolute gap at rho 0,
k=4 of 0.02 or more.

## 2026-12-06T05:28:13Z pass-hat-ci proposal:1f7dd8c3bf6930b35f378921abffada992d1aa5d746abec583ea45412fda743b

Hypothesis: with 40 tasks, 8 attempts per task and Beta task success (mean 0.7,
concentration 2), a run-level bootstrap (resampling the 8 attempt rounds, 200
resamples, percentile interval) covers the pool's true mean p^4 in less than
0.85 of 2000 seeded replications at k=4, while a task-cluster bootstrap
(resampling tasks) covers it in at least 0.90.

Metric: /coverage/run_bootstrap/k4. Expected direction: below 0.85 (range
0.30 to 0.85); task-cluster coverage at k=4 at least 0.90.

Falsifier: run-level bootstrap coverage at k=4 of 0.85 or higher, or
task-cluster bootstrap coverage at k=4 below 0.90, at seed 7.

## 2026-12-06T05:32:47Z audit-alloc proposal:f4da2cae4a2d70735c578bfe353aca09591c66a9fffc39409d06fbbf967b3596

Hypothesis: with 200 prompts of 4 candidates each, a noisy judge selecting one
candidate per prompt and a fixed audit of 40 selections (drawn with
replacement), a difference estimator (judge-implied rate plus
inverse-probability-weighted audit residual) has lower RMSE against the
realised selected-success rate under close-margin-enriched allocation
(probability proportional to 1 minus judge margin, floored at 0.1) than under
uniform allocation, over 4000 seeded replications.

Metric: /allocation/enriched_minus_uniform_rmse. Expected direction: negative,
between -0.02 and -0.0005.

Falsifier: enriched_minus_uniform_rmse of -0.0005 or higher at seed 7.

## 2026-12-06T05:50:52Z swap-detect proposal:79171b64e0c59c860bea89d65d10865872b40a49ad0973fdfc59a3455e687f84

Hypothesis: for a simulated pairwise judge that prefers the first-shown answer
with extra probability 0.10 (true quality gap fixed, 3000 replications per
cell), a swap-inconsistency rule flagging the judge when the inconsistent-pair
share exceeds 0.15 flags it in at least 0.80 of runs at 400 pairs but in under
0.60 of runs at 100 pairs, and flags an unbiased judge (bias 0) in at most 0.10
of runs at every pair count (50, 100, 400).

Metric: /detection_rate_by_bias/0.10/n100/rate. Expected direction: below 0.60
(range 0.0 to 0.60).

Falsifier: detection rate of 0.60 or higher at bias 0.10 with 100 pairs, or
below 0.80 at 400 pairs, or a false-flag rate above 0.10 for bias 0 at any
pair count, at seed 7.

## 2026-12-06T06:00:00Z flip-power proposal:c789caac830bc829f029f24253d77d110c22ae939c8c098da6b5ff1620607c9a

Hypothesis: with planted flip rates of 0.02 (refuse to comply) and 0.005
(comply to refuse) per prompt, a two-sided exact McNemar test at alpha 0.05
over 2000 seeded draws has power at most 0.30 at 200 pairs and at least 0.80
at 1000 pairs.

Metric: /power/n200_flip0.02. Expected direction: below 0.30 (range 0.02 to
0.30).

Falsifier: power at 200 pairs above 0.30, or power at 1000 pairs below 0.80,
at seed 7.

## 2026-12-06T06:46:01Z pipeline-coverage proposal:cb0f2a47744d22f1b6e23ccee8842b693607f986b1de9b1ef3a38ac26b3112ef

Hypothesis: with a pipeline-level random effect of sd 0.05 around a true mean
of 0.5, the 95% item-level Wald interval from one pipeline covers the
pipeline-averaged mean in at most 0.40 of 4000 replications at 3200 items and
in at least 0.85 at 50 items, while a t interval over 5 independent pipelines
covers in at least 0.92 at every item count.

Metric: /coverage_single_pipeline/n3200. Expected direction: at most 0.40
(range 0.10 to 0.40; analytic expectation near 0.27).

Falsifier: single-pipeline coverage at 3200 items above 0.40, or 5-pipeline
t-interval coverage below 0.92 at any item count, at seed 7.

## 2026-12-06T09:57:26Z pass-hat-width proposal:fc2309d09860e279ebaddae9340921654129d66a169a140ca5a0915fee51483e

Hypothesis: with 8 attempts per task and per-task success Beta-distributed
(mean 0.7, concentration 2), the mean task-bootstrap 95% interval width of
pass^4 at 20 tasks (grid row 0) is at least 0.30 and falls below 0.10 at 200
tasks, and the width is larger at k=8 than at k=1 at every task count.

Metric: /grid/0/interval_width. Expected direction: at least 0.30 (range 0.30
to 1.0).

Falsifier: a mean interval width below 0.30 at 20 tasks (row 0, k=4), or a
width of 0.10 or more at 200 tasks, or a width at k=8 not larger than at k=1
at any task count.

## 2026-12-06T10:19:30Z pass-hat-runs proposal:373cf6f2a9bb57d9f4688ebacea4622b31c93279453747a7babf682dbc366099

Hypothesis: with 50 tasks per model drawn from independent Beta pools
(concentration 2, means 0.70 and 0.65), the share of replications where the
pass^4 gap between the two models has the wrong sign falls as runs per task
rise from 4 to 64 but by less than 0.10, because task sampling rather than
run count sets the floor; the share at 64 runs stays between 0.15 and 0.30.

Metric: /summary/sign_flip_share_by_runs/64. Expected direction: between 0.15
and 0.30.

Falsifier: a wrong-sign share at 64 runs below 0.15, or a drop of 0.10 or
more from 4 runs to 64 runs, at seed 7.

## 2026-12-06T10:41:14Z pass-hat-cross proposal:39e03c989141d9041a316e15e25a5536b80c7e6fd511fbf0a519a09d1f875f3f

Hypothesis: with 40 tasks, 8 trials, per-task success Beta-distributed (mean
0.7, concentration 2) and a constant floor passing 0.38 of tasks on all
trials, the mean estimated pass^k of the model falls below the floor at k=5
or k=6 over 2000 replications, although it exceeds the floor by more than
0.30 at k=1.

Metric: /summary/first_k_model_below_floor. Expected direction: 5 or 6
(range 5 to 6).

Falsifier: first_k_model_below_floor of 4 or lower, or 7 or higher or
absent, at seed 7.

## 2026-12-06T11:12:14Z pass-hat-crossgrid proposal:1b6d15638cd24931fb1c32bf875515d3a571ca52a4b391ff01c9864aa5f0388d

Hypothesis: with the constant-responder floor fixed at 0.38 and per-task mean
success 0.7 (40 tasks, 8 trials, 2000 replications), the first k at which
mean pass^k falls below the floor is 5 at concentration 2, 4 at concentration
8 and 3 at concentration 32, so the crossover k is non-increasing in
concentration and the high-spread pool crosses two k later than the
low-spread pool.

Metric: /summary/first_k_below_floor/c32. Expected: 3.

Falsifier: first k below the floor at concentration 32 is not 3, or the
crossover k at concentration 2 is less than 2 above that at concentration 32,
at seed 7.

## 2026-12-06T14:57:42Z kappa-gap proposal:054582fca21ff071e20881d316f6b2b672829ca494455034568f7c2b28b7dbd6

Hypothesis: two independent binary raters, each with accuracy 0.9 against the
true label, 1000 items per replication and 2000 replications: mean raw
agreement stays within 0.02 of 0.82 at every base rate from 0.5 to 0.95,
while mean Cohen's kappa falls from at least 0.60 at base rate 0.5 to at most
0.30 at base rate 0.95.

Metric: /kappa_by_base_rate/0.95/mean_kappa. Expected: about 0.25 (range 0.20
to 0.30).

Falsifier: mean kappa at base rate 0.95 above 0.30, or mean kappa at base rate
0.5 below 0.60, or raw agreement moving more than 0.02 across base rates, at
seed 7.

## 2026-12-06T15:02:44Z tie-flip proposal:28ca8c25dd30c0c593184f5e736b5e926a75c5b6869dd50ec06306695ae5a902

Hypothesis: with position bias held fixed, widening the judge's tie zone from
0 to 1.0 latent-score units cuts the decisive-disagreement flip rate to under
half its width-0 value while the tie rate rises above 0.30, so a low flip rate
alone does not show order-invariance.

Metric: /summary/flip_rate_by_tie_width/1.0. Expected: below 0.15 (range 0.0
to 0.15), and below half the width-0 flip rate.

Falsifier: flip rate at tie width 1.0 at least half of the width-0 flip rate,
or tie rate at width 1.0 of 0.30 or lower, at seed 7.

## 2026-12-06T15:39:41Z overlap-rule proposal:64df83675248f4b04546b998502e13277d73c5d7854e049bda9716e6acf912a3

Hypothesis: with two systems drawn from the same Beta task-difficulty
distribution (40 tasks, mean 0.7, concentration 2), a pooled Beta-posterior
95% credible-interval non-overlap rule that ignores task clustering calls the
systems different in at least 0.10 of 2000 replications at 5 trials per task,
while a 95% item-clustered bootstrap non-overlap rule stays at or below 0.05
at the same setting.

Metric: /summary/false_separation_rate_by_rule/pooled_beta/trials_5. Expected:
at least 0.10 (range 0.10 to 0.6), versus at most 0.05 for the clustered
bootstrap.

Falsifier: pooled Beta false-separation rate at 5 trials below 0.10, or
clustered bootstrap rate at 5 trials above 0.05, at seed 7.

## 2026-12-06T16:06:31Z gate-flip proposal:6564bc29621cf54f7675d68b8fed13bee45a2f221b6b54a62420b681200b9486

Hypothesis: with 200 items, true pass rate 0.70 and an independent per-item
judge flip probability of 0.064, a gate that passes when the judged pass rate
is at least 0.70 changes verdict between two independent re-judgings in at
least 0.30 of 2000 simulated pools, far above the 0.064 per-item flip rate,
and the gate flip fraction falls below 0.05 once the threshold is 0.05 or more
below the pool pass rate.

Metric: /gate_verdict/flip_fraction_at_threshold. Expected: at least 0.30
(range 0.30 to 0.55).

Falsifier: gate flip fraction at the threshold equal to the pool pass rate
below 0.064, or still at or above 0.05 with the threshold 0.05 below the pool
pass rate, at seed 7.

## 2026-12-06T16:19:30Z run-gate-flip proposal:9b99df7636af869a15cea84bab5a6e9b7fc5992988d547b68157d5630cc4d295

Hypothesis: with 100 tasks, per-task success Beta-distributed (mean 0.70,
concentration 2) and a gate threshold 0.02 below the pool mean, two
independent single-run scorings give opposite gate verdicts in at least 0.30
of 2000 pools, and two independent 9-run averages in at most 0.25.

Metric: /verdict_flip/share_at_k/9. Expected: at most 0.25 (range 0.05 to
0.25), falling monotonically in k.

Falsifier: the flip share at k=9 exceeds 0.25, or the share at k=1 is below
0.30, or the share is not non-increasing in k beyond 0.02 of seeded noise.

## 2026-12-06T17:16:09Z judge-repeat-small proposal:0bdb040aa11a8f89dabc43330c9620e4dd3522f6ba6c67bc2c8408b72468d7d9

Hypothesis: at 10 items, 10 repeats and within-item correlation rho 0.5, the
item-clustered percentile bootstrap (200 resamples) covers the true mean in at
most 0.92 of 2000 replications, while an item-level t interval (t quantile, 9
df) covers at least 0.93.

Metric: /coverage/by_items/n10/rho_0.5/item_t. Expected: at least 0.93 (range
0.93 to 1.0); percentile bootstrap at most 0.92.

Falsifier: item-level t coverage below 0.93, or percentile bootstrap coverage
above 0.92, at 10 items and rho 0.5, at seed 7.

## 2026-12-06T17:34:28Z pass-rate-small proposal:3930d023337e5c44efe7a28d09e7a3e0c5529d417103c6f03e8002d583f8818f

Hypothesis: at 20 items and true pass rate 0.9, the Beta(1,1) equal-tailed
credible interval covers between 0.90 and 0.99 of 2000 replications, its
coverage differs from the Wilson interval's by at least 0.01 at that cell, and
the percentile bootstrap (200 resamples) covers below 0.90 there.

Metric: /coverage/beta_posterior_at_n20_p0_9. Expected: within 0.90 to 0.99;
percentile bootstrap below 0.90.

Falsifier: Beta coverage at n=20, p=0.9 outside 0.90 to 0.99, or percentile
bootstrap coverage at or above 0.90 at that cell, or Wilson and Beta coverage
within 0.01 of each other, at seed 7.

## 2026-12-06T17:40:10Z majority-vote proposal:f0ec85639903203b9d53a6656aef03316efd013cbfb1f4c6daee82c0760cb117

Hypothesis: with 2000 simulated items per cell, each trial independently
returning the item's minority verdict with probability 0.2, the smallest odd
trial count on the grid 1,3,...,31 at which majority-of-n agrees with the
majority-of-51 verdict in at least 95% of items is between 5 and 9, and the
count at flip probability 0.4 is strictly larger than at 0.2 (or not reached
on the grid).

Metric: /majority_vote/trials_at_95pct_flip0_2. Expected: 7 (range 5 to 9);
the count at flip 0.4 exceeds the count at flip 0.2.

Falsifier: a smallest qualifying odd trial count at flip 0.2 below 5 or above
9, or a count at flip 0.4 not larger than at 0.2, at seed 7.

## 2026-12-06T17:47:12Z swap-accuracy proposal:1b25f591c4c9734cfbea18fbc4e52837e131cbf83035dbeca9781e0bf091c4a0

Hypothesis: at fixed position bias 0.10, 100 pairs and threshold 0.15, a
judge with base accuracy 0.99 is flagged in at most 0.30 of 3000 replications
(0.7003 at accuracy 0.95 in result 2041), so the swap test misses a real bias
at high accuracy; at accuracy 0.60 the bias-0 false-flag rate is at least 0.90.

Metric: /detection_rate_by_accuracy/0.99. Expected: about 0.14 (range 0.05 to
0.30).

Falsifier: a detection rate above 0.30 at accuracy 0.99 (bias 0.10, 100
pairs), or a bias-0 false-flag rate below 0.90 at accuracy 0.60, at seed 7.

## 2026-12-06T17:52:07Z pass-hat-few proposal:85ec94b50ba901d0b0df16e15313ebb19725517489d372ebc25ea1c58f9e0728

Hypothesis: with Beta per-task success (mean 0.7, concentration 2) and 8
attempts per task, the 95% task-cluster percentile bootstrap interval for
pass^4 covers the pool's true mean of q^4 in under 0.95 of 2000 replications
at 10 tasks, while the run-level bootstrap covers under 0.80 there.

Metric: /coverage/task_bootstrap/t10_k4. Expected: about 0.88 (range 0.70 to
0.95).

Falsifier: task-cluster coverage at 10 tasks of 0.95 or higher, or run-level
coverage at 10 tasks of 0.80 or higher, at seed 7.

## 2026-12-06T18:02:30Z jury-vote proposal:aadb5949c2f196bb93dd6ca60360896cb862207107eda9199f213f05914a7eee

Hypothesis: with per-judge accuracy 0.7 and a shared-error model (with
probability rho all judges copy one common verdict that is correct with
probability 0.7, otherwise they vote independently), a jury needs 9 judges
(range 7 to 13) to reach 0.9 majority accuracy at rho 0, and no odd jury size
on the grid 1 to 31 reaches 0.9 at rho 0.3.

Metric: /jury_vote/min_n_rho0. Expected: 9 (range 7 to 13); min_n at rho 0.3
is 0 (unreachable on grid).

Falsifier: min_n_rho0 outside 7 to 13, or a jury size on the grid reaching 0.9
accuracy at rho 0.3 (/jury_vote/min_n_rho0_3 not equal to 0), at seed 7.

## 2026-12-06T18:09:50Z rogan-gladen proposal:cf98990de0787d7ba634f08326ccf642a142e0fe46dd88bbf8fe69ddc114f6a6

Hypothesis: with judge sensitivity 0.9 and specificity 0.8, 500 test items and
100 calibration items per class, the delta-method interval around the
Rogan-Gladen estimate covers true prevalence 0.05 in 0.80 to 0.93 of 2000
draws, while the raw judge rate has coverage below 0.05 at that prevalence.

Metric: /coverage/corrected/n_cal100_prev0.05. Expected: between 0.80 and 0.93.

Falsifier: corrected coverage at n_cal100_prev0.05 of at least 0.94 or below
0.80, or raw-rate coverage at that cell of 0.05 or more, at seed 7.

## 2026-12-06T18:15:30Z winner-curse proposal:014b5464c4dd21c6d9f7a6be9b89a3b5da8b65f71d7b0578a59c94eb24f847fc

Hypothesis: with 10 models of true accuracy spaced 0.60 to 0.69 and 200 items
each scored once, the selected top model's observed accuracy exceeds its true
accuracy by a mean of 0.02 to 0.05 over 4000 replications, and the winner is
the true best in fewer than 40% of replications; at 1000 items the mean bias
falls below 0.02.

Metric: /winner_bias_mean_n10. Expected: positive, between 0.02 and 0.05.

Falsifier: mean winner bias below 0.02 or above 0.05 at N=10 and 200 items, or
the winner being the true best in 40% or more of replications, at seed 7.

## 2026-12-06T18:25:00Z pass-at-k proposal:457f47f4425d0b43a2456bea436bb942bf9f1e356721345c534077ae687d9916

Hypothesis: with per-task success Beta-distributed (mean 0.3, concentration 2),
100 tasks and 4000 replications, the plug-in pass@5 at n=5 samples per task has
a mean bias below -0.03 (understates), shrinking in magnitude as n grows to 40,
while the Chen et al. unbiased estimator has absolute mean bias at most 0.01 at
every n >= k.

Metric: /bias_plugin_n5_k5. Expected: negative, between -0.25 and -0.03.

Falsifier: bias_plugin_n5_k5 at or above -0.03, or the unbiased estimator's
absolute bias above 0.01 at any n >= k, at seed 7.

## 2026-12-06T18:34:16Z ppi-labels proposal:acbaa5ba9fc2c6fe6b03095032105e3ccc0206351bdb3c8b615a3c840bbfac6f

Hypothesis: with a judge of sensitivity 0.9 and specificity 0.8 on 2000 items
(true pass rate 0.5), a normal-approximation prediction-powered 95% interval
has coverage below 0.93 at 30 gold labels, and the labelled-only Wilson
interval has coverage of at least 0.93 at 30 labels, over 4000 replications.

Metric: /coverage_by_labels/30/ppi. Expected: below 0.93, between 0.85 and 0.93.

Falsifier: PPI coverage at 30 labels of 0.93 or higher, or Wilson coverage
below 0.93 at 30 labels, at seed 7.

## 2026-12-06T18:39:05Z top1-items proposal:2473b1a80214fce599a13b34ab01204c81d93c888a16571ce21ebe883472a872

Hypothesis: with 8 models at true accuracies evenly spaced 0.60 to 0.67 (gap
0.01) and independent items, the observed top model is the true best in at
least 0.60 of 2000 replications at 1000 items but at most 0.35 at 200 items,
and the mean bootstrap rank-1 probability of the observed top model exceeds
its realised correctness at 50 items by at least 0.05. (Bootstrap draws use
a normal approximation to the per-model binomial resample, 200 draws.)

Metric: /top1_correct_by_items/200. Expected: at most 0.35, between 0.10 and 0.35.

Falsifier: top-1 correctness at 200 items above 0.35, or at 1000 items below
0.60, at seed 7.

## 2026-12-06T18:43:44Z pairs-fwer proposal:4fa306b337cbbc6f490c4202a2fb9806f0295b66715292e68056bcf59b213da4

Hypothesis: with 200 shared items and true accuracy 0.7 for all models
(independent items per model), an uncorrected all-pairs paired McNemar-style
test at alpha 0.05 yields at least one false separation in at least 0.50 of
2000 replications at M=8, while Holm correction keeps it at or below 0.08.

Metric: /false_claim_rate/uncorrected/m8. Expected: at least 0.50, between 0.50 and 1.0.

Falsifier: uncorrected false-claim rate at M=8 below 0.50, or Holm rate at
M=8 above 0.08, at seed 7.

## 2026-12-06T18:48:41Z paired-n proposal:8a09deb5cbed0d57ee0ea126aa6012d7034c5afb50f8adf77ac73236a0cbf154

Hypothesis: at rho 0.6 and a true accuracy gap of 0.03 (0.60 vs 0.57), an
unpaired two-proportion z test needs at least 1.8 and at most 3.0 times the
items of a paired McNemar z test for 80% power on a grid of step 50 over 2000
draws per point; at rho 0 the ratio is within 0.8 to 1.25.

Metric: /n_ratio_unpaired_over_paired/rho_0_6. Expected: between 1.8 and 3.0.

Falsifier: a ratio at rho 0.6 below 1.8 or above 3.0, or a ratio at rho 0
outside 0.8 to 1.25, at seed 7.

## 2026-12-06T19:01:39Z single-run-gain proposal:c39c3115b763247cf59ad7417f6bcc19193f152b0fe318d8f344a24ba6c29a25

Hypothesis: with two systems of identical true accuracy 0.6 on 500 shared
tasks (per-task success Beta, concentration 2), a single run per system shows
system A ahead of system B by at least 2 percentage points in 15 to 30 percent
of 4000 replications, and the rate falls below 5 percent at 5000 tasks.

Metric: /false_win_rate_by_tasks/500. Expected: about 0.22, between 0.15 and 0.30.

Falsifier: a false-win rate at 500 tasks outside 0.15 to 0.30, or a rate at
5000 tasks of 0.05 or more, at seed 7.

## 2026-12-06T19:09:14Z subset-rank proposal:895f3ba3f619b299c6645bf288df5843e27ad0cac3205b96c5f59fd6aa448f8b

Hypothesis: with item-level correlation 0.5 between two models whose true
accuracies differ by 2 points on a 2000-item benchmark, random subsets of 250
items keep the correct ordering in 0.65 to 0.85 of 2000 draws, and subsets of
500 keep it in a higher fraction than subsets of 250.

Metric: /subset_rank/correct_order_n250_gap2. Expected: between 0.65 and 0.85.

Falsifier: the n=250 fraction below 0.65 or above 0.85, or the n=500 fraction
not higher than the n=250 fraction, at seed 7.

## 2026-12-06T19:14:50Z serving-flip proposal:700bc940d8f667c74a04bbfe4de42a255640b17a2e44ccd34acd642504338072

Hypothesis: one model with true accuracy 0.6 under both serving configs, each
item independently discordant between configs with probability 0.10 (direction
symmetric), shows a measured gain of at least 2 points for config A over B in
0.04 to 0.14 of 4000 replications at 500 items and below 0.01 at 5000 items;
the exact McNemar test at alpha 0.05 flags a difference in no more than 0.06
of replications at 500 items.

Metric: /summary/false_gain_rate_2pt. Expected: between 0.04 and 0.14.

Falsifier: the rate at 500 items outside 0.04 to 0.14, or the 5000-item rate
at least 0.01, or the McNemar flag rate above 0.06, at seed 7.

## 2026-12-06T19:19:44Z winner-set proposal:c12450353615358b7c0888daa39f74252c53b63e82b44ce3bf52d2293f1c32cb

Hypothesis: with 10 models at true accuracy 0.60 to 0.69 in steps of 0.01 on
shared items with pairwise outcome correlation 0.5, a 95% paired-bootstrap
max-statistic winner set has a mean size of 3 to 7 models at 1000 items, falls
with item count, holds the true best model in at least 0.93 of 1000
replications at every item count, and has a mean size of at least 8 at 200
items.

Metric: /winner_set/mean_set_size_n1000. Expected: between 3 and 7, larger
than at 4000 items.

Falsifier: mean set size at 1000 items outside 3 to 7, or inclusion of the
true best below 0.93 at any item count, or set size at 200 items below 8, at
seed 7.

## 2026-12-06T19:25:11Z contam-rank proposal:d347e4e97b3ea5572df94844fd51aa44b80cdd7b688df59dc0dc74ba3e8dbf36

Hypothesis: with 10 models on an evenly spaced accuracy ladder over 2000
shared items, two model-specific leakers each leaking 10% of items (leaked
items answered correctly) leave Kendall tau against the clean ranking at or
above 0.80 averaged over 2000 replications, while the top-1 change rate rises
when the leakers sit in the lower half of the ladder with larger leak
fractions.

Metric: /contam_rank/kendall_tau_two_leakers_frac10. Expected: at or above
0.80, range 0.80 to 1.0.

Falsifier: mean Kendall tau at two leakers and 10% leak below 0.80, at seed 7.

## 2026-12-06T19:31:18Z variance-ceiling proposal:f1d1c32d55d9313068994045d71a3eef0d7d22bcfe9015d5789b25afa2ed737f

Hypothesis: with 100 items, per-item success probabilities Beta-distributed
with mean 0.5 and intraclass correlation 0.5, the item-cluster bootstrap
half-width of the mean at R=10 runs per item is within 10% of the half-width
at infinite runs (ratio at most 1.10, analytic expectation about 1.05), while
at R=1 the ratio is at least 1.30; averaged over 2000 replications. The
infinite-run half-width is the cluster bootstrap on the true per-item
probabilities.

Metric: /variance_ceiling/halfwidth_ratio_r10_icc050. Expected: between 1.00
and 1.10.

Falsifier: mean half-width ratio at R=10 and intraclass correlation 0.5 above
1.10, at seed 7.

## 2026-12-06T19:37:00Z seed-item proposal:e471812b9d53b6e22974fb2d1c69de0571c67c7baaba9b0663f830c7b6cc5892

Hypothesis: with per-item success probabilities Beta-distributed with mean
0.6 and concentration 4 (Beta(2.4,1.6)), at 500 items and 5 runs per item the
item-sampling share of the variance of the mean score, from a two-way
(item x run) variance-component decomposition averaged over 2000
replications, is at least 0.80; at 500 items and 1 run the share is lower
than at 5 runs by under 0.15, so a seed-only standard deviation omits the
larger term.

Metric: /seed_item/item_share_n500_r5. Expected: at or above 0.80, range
0.80 to 1.0.

Falsifier: mean item share at 500 items and 5 runs below 0.80, at seed 7.

## 2026-12-06T19:43:37Z prompt-rank proposal:ecec49450b42ba2fcb64506f32fbb0ef20b6df1b3947bacf3c8e1d3c4f603f86

Hypothesis: with 10 models spaced 2 accuracy points apart and a per-model
per-variant shift of SD 2 points, scoring on a single prompt variant reverses
the order of 0.20 to 0.28 of adjacent pairs (theory 0.24 for a pair difference
SD of 2.83 points), and averaging over 16 variants cuts the share below 0.08.

Metric: /prompt_rank/reversal_share_v1_sd2. Expected: about 0.24, range 0.20
to 0.28.

Falsifier: a single-variant adjacent reversal share outside 0.20 to 0.28 at SD
2 points, or a 16-variant share of 0.08 or more at SD 2 points, at seed 7.

## 2026-12-06T19:55:10Z adaptive-alloc proposal:913a8f682c5013ce2e2ee70605921bc65281dfb495d436c2ea4650ac32839ef5

Hypothesis: with 10 models on an accuracy ladder (0.40 to 0.70) over 25 items
with Beta-distributed per-item success (concentration 2, drawn per model and
item), a 20% pilot then variance-proportional allocation raises the share of
correctly ordered model pairs over uniform allocation by less than 0.03 at a
total budget of 250 runs per model, over 2000 replications, so
accuracy-measured allocation gains do not carry to rank recovery.

Metric: /adaptive_alloc/correct_order_gain_n250 (adaptive minus uniform
correct-order share). Expected: between -0.01 and 0.03.

Falsifier: a gain of 0.03 or more, or a loss below -0.01, at 250 runs per
model at seed 7.

## 2026-12-06T20:01:59Z label-ceiling proposal:c51cf2d5efe795ff6899f3bc404e4de1d429db8f76c7f795d9c41e6d0e129076

Hypothesis: with 10 models at true accuracies evenly spaced from 0.90 to 0.98,
1000 independent items, four-option answers (a wrong model answer matches a
wrong label with probability 1/3) and a label wrong on a share e of items, the
correctly ordered share of the 9 adjacent model pairs at e=0.06 is lower than
at e=0 by 0.005 to 0.05, over 2000 replications at seed 7.

Metric: /rank_accuracy_at_ceiling_margin/drop_n1000_e006. Expected: positive
drop, between 0.005 and 0.05.

Falsifier: a drop below 0.005 or above 0.05 at 1000 items, e=0.06, at seed 7.

## 2026-12-06T20:07:49Z rank-tier proposal:d2fbd5b575e25de73d92ad23cfaaf81db877a0c30039d98948afb1c0fe7382a6

Hypothesis: with 10 models spaced 0.02 apart in true accuracy (0.50 to 0.68),
80% bootstrap rank intervals, and tiers made by chaining models whose rank
intervals overlap, the mean share of the 9 true adjacent pairs placed in
different tiers is at most 0.25 at n=200 items and at least 0.60 at n=5000,
over 500 replications at seed 7.

Metric: /tier_separated_true_pair_share/n200. Expected: between 0.0 and 0.25
(and the n5000 value at least 0.60).

Falsifier: a separated share above 0.25 at n=200, or below 0.60 at n=5000, at
seed 7.

## 2026-12-06T20:24:30Z penalty-rank proposal:66318a343f5f0bf6245f2fecb1e94598beefd8cf7f630ae0d835a6fcde6c57dd

Hypothesis: with 10 models on 500 items whose accuracy-when-answering rises
from 0.70 to 0.88 while answer rate falls from 1.00 to 0.55 down the ladder,
the share of the 45 model pairs whose order under correct minus lambda times
wrong differs from the order at lambda 0 is at least 0.30 at lambda 1 (mean
over 2000 replications, seed 7), and is non-decreasing across the lambda grid
0, 0.25, 0.5, 1, 2.

Metric: /reversal_share_by_lambda/lambda_1. Expected: at least 0.30; at
lambda 0 it is 0 by construction.

Falsifier: a mean reversal share below 0.30 at lambda 1, or a share that
decreases between two adjacent lambda grid points, at seed 7.
