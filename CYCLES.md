Step 0: Perplexity

- So at first I was completletly lost, it has been a very long time since I have dealt with anything github related so it took a bit of reviewing to get a hang of that. While that I locked through both READMEs, from the client and whoever was it that talks like they been at the internet too long, and from there I would attempt to solve the problems that the previous programmer states "aren't" problems since they seem the most obvious.

- while that I would attempt to understand what the code is truly meant to do from the client's README, which seems to be a sort of producer - manager - worker relationship, where the real work for this code seems to be from how the manager descides to hand out the jobs given the limits set by the code.

Step 1: Comprehension

  - After a bit of reviewing, I have come to understand quite a bit of the code, but of course not all of it. I used AI to explain some of the parts I was still unsure about, especially where certain pointers were going and what the declared functions and structures were supposed to represent. I also used it to help me understand how to read and create the tests.
  - From there, I looked at the parts inside Solution where the previous programmer said certain problems were not really problems. Before changing anything, I ran all the tests to see which ones were failing. Several failures pointed toward the complaints that were being ignored, so that gave me a place to start making corrections.

Step 2: Engagement

Cycle 1: Correcting Worker and Capacity Accounting

- Attempt:
  I looked at when the code was taking up a worker and reserving its CPU budget.

- Consultation:
  After following the dispatch and start parts through solution.rs and engine.rs, I saw that a job starts taking capacity as soon as it is sent to a worker. It should not wait until the worker thread actually begins running it.

- Implementation:
  I moved the worker and CPU reservation into on_dispatch. That function now adds one worker, adds the job's CPU cost, and updates the peak worker and CPU counts. on_start now only records that the job has started.

Cycle 2: Preventing Premature Shutdown

- Attempt:
  I checked what happened when the manager thought there were no more jobs left.

- Consultation:
  I learned that an empty queue does not always mean the whole workload is done. The producer might simply have not sent the next job yet.

- Implementation:
  I changed should_stop so it only stops when the queue is empty and the producer is also finished. This keeps the manager from ending while more jobs could still arrive.

Cycle 3: Verifying Existing Behavior

- Attempt:
  I ran tests to make sure the capacity and shutdown fixes did not cause more problems.

- Consultation:
  I looked at the worker concurrency, budget, burst, and completed-job checks already in the project.

- Implementation:
  I kept the changes small and used the project tests to see whether workers, jobs, and limits were still working together. The all-target test run passed 19 tests and left 1 test ignored.

Cycle 4: Testing a Different Dispatch Policy

- Attempt:
  I replaced the First In First Out (FIFO) policy with other different types (Longest first, Shortest-first, Random, Last in First Out (LIFO))

- Consultation:
  I considered that an old job may run a risk of holding up the workers from obtaining a cheaper job, and so a easy solution would be to instead focus on one of the 4 types of searches mentioned above.

- Implementation:
  After many trials it seems that when FIFO is completley removed, the solution code plummets in time effeciency and is much slower than baseline, and not even AI was reliable for it keep referring the (Longest first) search to be the best option, so the next logical step is instead replace Solution policy's POP with a mixture of these searches.

  Since FIFO seems to be the only search that can keep up with Baseline, It is found best if the other searches were paired with FIFO, where (Longest first) will have POP be focusing on finding the longest jobs, and FIFO acting as a balance to keep the code up to speed with baseline incase (longest first) fails, and with extra precaution if both searches fail, the code would choose the cheapest job, but only if 1 spot is open, no more or less, because the AI was right. (longest first) does make the code go faster than baseline, and so to make sure (cheapest first) dosen't overtake the qunatity of workers dealing with longer jobs, it is limited to only when there is a single opening and after the 2 previous searches failes.

Cycle 5: Covering the Dispatch Branches

- Attempt:
  I wanted to make sure each part of the new pop policy actually chose the right job.

- Consultation:
  I looked at WaitingTask and Capacity to understand what the queue and available resources contained.

- Implementation:
  I added a policy test for longest-first selection, FIFO fallback, shortest-first selection with one free worker slot, and the rule that shortest-first should not be used with two free slots.

Cycle 6: Comparing Policy Performance

- Attempt:
  I wanted to see whether the final policy really finished faster than Baseline.

- Consultation:
  I used the ignored comparison test because it runs the same generated jobs and arrival times through both implementations.

- Implementation:
  I ran the benchmark several times and recorded the result for each policy.

  The benchmark command was:

  cargo test --release compare_solution_with_baseline -- --ignored --nocapture

  In the first comparison, Baseline finished in 39.170 seconds and my solution finished in 38.636 seconds, which came out to a 1.36% improvement.

  Four later runs used a new randomly generated workload for each comparison:

  Run 1: Baseline 42.461 seconds, solution 40.975 seconds, time saved 3.50%.
  Run 2: Baseline 40.665 seconds, solution 39.337 seconds, time saved 3.26%.
  Run 3: Baseline 38.127 seconds, solution 36.951 seconds, time saved 3.08%.
  Run 4: Baseline 38.408 seconds, solution 37.401 seconds, time saved 2.62%.

  My solution was faster in all four runs. The average Baseline makespan was 39.915 seconds, while the average solution makespan was 38.666 seconds. That is an average reduction of 1.249 seconds, or 3.13%.

Step 3: Discourse

  I compared my solution with Joel's solution. We both fixed the same three problems with worker locking, CPU budget reservation, and the scheduler stopping too early. His approach and mine handled scheduling differently.

  Joel first tried first-fit scheduling instead of FIFO. The first-fit attempt was slower than Baseline. After that, he tried prioritizing CPU jobs and longer CPU jobs, but those attempts were also slower. His final solution prioritized longer CPU jobs while reserving enough room for expensive jobs.

  Joel's final reserved-CPU-capacity method went from 38.324 seconds to 36.159 seconds, a 5.65% improvement. He also tried first-fit at 42.946 seconds versus 44.963 seconds for the solution, CPU priority at 40.465 seconds versus 41.909 seconds, and longest CPU jobs first at 41.557 seconds versus 43.661 seconds. Those three attempts were slower than Baseline.

  His result is not directly comparable to my result because we used separate workloads. My final benchmark improved from 39.170 seconds to 38.636 seconds, saving 1.36%, and my four later runs saved between 2.62% and 3.50%. Joel reported around a 9% improvement across five benchmarks with his 2 CPU and 3 IO or 1 CPU and 6 IO switching approach.

  Comparing the solutions showed me that there is more than one way to keep the workers and CPU budget balanced.

Step 4: Reflections

  This project taught me that a scheduler cannot be judged on performance alone. It also has to get the workers and budget right and stop at the right time. These parts are separate problems, but they affect each other.

  I also learned that one benchmark is not enough. The first run improved by 1.36%, while the four later runs averaged to a 3.13% improvement. The solution won every one of those runs, but the exact amount kept changing.

  The finished policy is more flexible than strict FIFO but still uses FIFO as a fallback. If I kept working on this, I would run more benchmarks on both the same and different workloads. I would also try reserve or CPU-and-IO balancing ideas to see whether they could give a more reliable improvement.
