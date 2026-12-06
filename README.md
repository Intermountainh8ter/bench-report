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
