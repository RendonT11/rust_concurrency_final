# Changes Made

    1. Fixed worker locking. I released the mutex before running a job so multiple workers could work at the same time.
    
    2. Fixed budget reservation. The budget is now reserved when a job is dispatched instead of when it starts.
    
    3. Fixed early shutdown. The scheduler now waits until the producer is finished and the queue is empty before stopping.

    4. Removed FIFO blocking. Instead of waiting for the first job in the queue the scheduler looks for another job that fits the available capacity.

    5. Improved scheduling by prioritizing longer CPU jobs and reserving budget space for expensive jobs.

# Tests Added
- smaller_job_can_run_first
- manager_waits_for_more_jobs
- workers_can_run_together
- budget_reserved_once
- mixed_jobs_finish_correctly

# Test Results
- Before fixes: 10 passed, 7 failed
- After fixes: 17 passed, 0 failed
- Final results: 22 passed, 0 failed, 1 ignored

# Performance Experiments
I tested different scheduling methods to see which one would complete all 1,000 jobs faster.

| Method | Baseline | Solution | Time Saved |
| --- | --- | --- | --- |
| First fit | 42.946s | 44.963s | -4.70% |
| CPU priority | 40.465s | 41.909s | -3.57% |
| Longest CPU jobs first | 41.557s | 43.661s | -5.06% |
| Reserved CPU capacity | 38.324s | 36.159s | +5.65% |

The first three methods were slower than the baseline. My final method showed an improvement of 5.65% in the latest benchmark. Each comparison used matching workloads, but the workloads varied between experiments.

the first three methods were slower than the baseline. My final method showed an improvement of 5.65% in the latest benchmark. Each comparison used matching workloads but the workloads varied between experiments

# Effect
My solution completed all 1,000 jobs while following the worker and budget limits. The final benchmark saved 2.165 seconds compared to baseline. All original client tests and my additional tests passed.

# What I Learned 
I learned how threads, mutexes and scheduling work together. I also learned that not every change makes a program faster and that testing different solutions is important 