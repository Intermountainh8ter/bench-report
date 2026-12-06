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
