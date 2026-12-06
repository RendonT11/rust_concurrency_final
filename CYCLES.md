# Step 0: Perplexity

When I first started this project, I needed to figure out why the original program was having issues completing the jobs correctly. I ran the original tests and noticed that 7 tests were failing. I wanted to understand why only one worker was running at a time, why the budget was going over 100, and why the scheduler was stopping before all the jobs arrived. My main goal was to fix these problems and improve the overall time it takes to complete all 1,000 jobs.

# Step 1: Comprehension

After looking through the solution.rs file, I started understanding how the workers, mutexes, budget, and scheduler worked together. The program had 1,000 jobs, 8 available workers, and a total budget of 100. Each IO job costs 10, and each CPU job costs 35. I needed to make sure my solution followed these constraints while improving performance. I was only allowed to change solution.rs and add my own tests to tests.rs without changing the original client tests or Baseline.

# Step 2: Engagement

## Cycle 1: Fixing Worker Locking

Attempt: I started by looking at why multiple workers were not able to run jobs at the same time.

Consultation: With the help of ChatGPT, I understood that the mutex was being held while a worker was processing a job, which prevented other workers from receiving jobs.

Implementation: I changed the code so the mutex releases before the worker starts processing the job. This allowed multiple workers to run at the same time.

## Cycle 2: Fixing Budget Reservation

Attempt: I worked on figuring out why the program was going over the budget limit of 100.

Consultation: I learned that the budget was being reserved when a job started instead of when it was dispatched.

Implementation: I changed the budget reservation so the budget is counted as soon as a job is dispatched. This helped prevent the program from exceeding the budget limit.

## Cycle 3: Fixing Early Shutdown

Attempt: I looked at why the scheduler was stopping even though more jobs were still coming.

Consultation: I understood that an empty queue does not always mean that all the jobs have arrived.

Implementation: I changed the stopping condition so the scheduler waits until the producer is finished and the queue is empty before stopping. After fixing these three bugs, all 17 active original tests passed.

## Cycle 4: Improving Scheduling

Attempt: I changed the pop function from FIFO scheduling to first-fit scheduling. Instead of waiting for the first job in the queue, the scheduler looks for another job that fits the available capacity. However, my first benchmark showed that this method was slower than Baseline.

Consultation: After reviewing the results with ChatGPT, I noticed that smaller IO jobs were using the available budget and leaving a lot of CPU jobs waiting toward the end. I tried prioritizing CPU jobs and then prioritizing longer CPU jobs, but both methods were still slower than Baseline in the benchmarks.

Implementation: I changed the pop function again to prioritize longer CPU jobs and reserve budget space for expensive jobs when needed. This allowed CPU jobs to start sooner instead of constantly being delayed by smaller jobs. My final benchmark showed an improvement of 5.65%.

## Performance Experiments

| Method | Baseline | Solution | Time Saved |
| --- | --- | --- | --- |
| First fit | 42.946s | 44.963s | -4.70% |
| CPU priority | 40.465s | 41.909s | -3.57% |
| Longest CPU jobs first | 41.557s | 43.661s | -5.06% |
| Reserved CPU capacity | 38.324s | 36.159s | +5.65% |

The first three methods were slower than Baseline. My final method showed an improvement of 5.65%. Each comparison used matching workloads, but the workloads varied between experiments.

## Cycle 5: Testing My Solution

Attempt: I wanted to make sure my changes worked correctly and did not cause any new problems.

Consultation: I reviewed what needed to be tested, including worker concurrency, budget reservation, scheduling, and making sure all jobs completed correctly.

Implementation: I added five of my own tests without changing the original client tests. After running all the tests with my final solution, I got 22 passed and 0 failed.

## Tests Added

| Test | Purpose |
| --- | --- |
| smaller_job_can_run_first | Checks if a smaller job can run when a bigger job does not fit. |
| manager_waits_for_more_jobs | Checks if the manager waits for more jobs. |
| workers_can_run_together | Checks if multiple workers can run at the same time. |
| budget_reserved_once | Checks if the budget is only reserved once. |
| mixed_jobs_finish_correctly | Checks if different types of jobs complete within the limits. |

## Test Results

| Stage | Passed | Failed | Ignored |
| --- | --- | --- | --- |
| Before fixes | 10 | 7 | 1 |
| After fixing bugs | 17 | 0 | 1 |
| Final solution | 22 | 0 | 1 |

# Step 3: Discourse

## Joel:

I compared my solution with Joels solution. We both fixed the same three problems involving worker locking, budget reservation, and early shutdown. However, we had different approaches to improving performance. I prioritized longer CPU jobs and reserved budget space for bigger jobs, while Joel switched between combinations of 2 CPU and 3 IO jobs or 1 CPU and 6 IO jobs depending on the workload. His solution averaged around a 9% improvement across five benchmarks.

## Bruno:

I also compared my solution with Brunos solution. His approach was to combine longest first, FIFO, and cheapest first scheduling. Similar to my experience, some of his earlier scheduling methods were slower than Baseline. His final method averaged a 3.13% improvement across four benchmark runs. I found his approach interesting because he combined different scheduling methods instead of relying on just one.

## Comparison Results

| Solution | Scheduling Method | Improvement |
| --- | --- | --- |
| My solution | Reserved CPU capacity | 5.65% |
| Joel | Switching CPU and IO combinations | Around 9% average |
| Bruno | Longest first, FIFO, and cheapest first | 3.13% average |

After comparing our solutions, I learned that there are multiple ways to improve scheduling and manage the available budget. We all had the same goal but approached the problem differently. Since we used different randomized workloads, our results cannot be directly compared to determine which solution is better.

# Step 4: Reflections

Throughout this project I learned how threads, mutexes, budget reservation, and scheduling work together in Rust. I also learned that fixing bugs and improving performance are two different things. Not every change I made improved the program, and some of my attempts actually made it slower. Testing different methods helped me understand what was causing the extra waiting and how to improve it.
In the end my solution completed all 1,000 jobs while following the worker and budget limits. My final benchmark went from 38.324 seconds to 36.159 seconds, saving 2.165 seconds and showing a 5.65% improvement. If I were to continue working on this project, I would test more scheduling methods and run more benchmarks to see how consistent my results are.