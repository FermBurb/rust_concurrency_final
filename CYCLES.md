# Optimization cycles

## Cycle 1: Try a duration-based dispatch order

- **Goal:** Reduce waiting caused by an older job that does not fit the free
  capacity.
- **Policy:** Try the longest-duration waiting job first. If it does not fit,
  try the FIFO-front job. If neither fits and exactly one worker slot is free,
  try the shortest-duration job. Otherwise, wait for a capacity update.
- **Test:** Added a policy test covering longest-first selection, FIFO fallback,
  shortest-job fallback with one free slot, and no shortest-job fallback with
  two free slots.
- **Validation:** `cargo test --all-targets` passed: 19 passed, 1 ignored.
- **Benchmark:** `cargo test --release compare_solution_with_baseline -- --ignored --nocapture`
  ran both policies on the same randomly generated 1,000-job workload. Baseline
  makespan was 39.170 s; solution makespan was 38.636 s (1.36% faster in this
  run). This is one randomized comparison, so it does not establish a
  repeatable improvement.

## Cycle 2: Repeat the baseline comparison

Ran the same comparison command four times sequentially. Each run compares both
policies on the same generated workload; each run uses a different randomized
workload.

| Run | Baseline makespan | Solution makespan | Time saved |
| --- | ---: | ---: | ---: |
| 1 | 42.461 s | 40.975 s | 3.50% |
| 2 | 40.665 s | 39.337 s | 3.26% |
| 3 | 38.127 s | 36.951 s | 3.08% |
| 4 | 38.408 s | 37.401 s | 2.62% |

The solution was faster in all four runs. Mean makespan was 39.915 s for the
baseline and 38.666 s for the solution, a mean reduction of 1.249 s (3.13%).
All four comparison tests passed. These results are encouraging, but the
workloads and machine timings are variable, so they are not a guarantee of the
same improvement on every run.
