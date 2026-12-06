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
