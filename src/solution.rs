use std::collections::VecDeque;
use std::sync::{Arc, Mutex, mpsc};
use std::time::Duration;

use crate::client::policy::{Capacity, Policy, WaitingTask};
use crate::client::recording::{Counters, TaskRecord};
use crate::client::workload::{CPU_BUDGET, NUM_WORKERS, Task};
use crate::engine::Pool;

// Firstfit scheduling to reduce waiting time.
#[derive(Default)]
pub(crate) struct Solution {
    q: VecDeque<WaitingTask>,
}

impl Policy for Solution {
    fn push(&mut self, j: WaitingTask) {
        self.q.push_back(j); // new jobs go to the back of the line
    }

    fn pop(&mut self, f: Capacity, _t: Duration) -> Option<WaitingTask> {
        // No workers available.
        if f.slots == 0 {
            return None;
        }

        // Find the longest CPU job waiting.
        let cpu = self
            .q
            .iter()
            .enumerate()
            .filter(|(_, job)| job.task.cpu_cost == 35)
            .max_by_key(|(_, job)| job.task.duration_ms)
            .map(|(i, _)| i);

        if let Some(i) = cpu {
            if f.fits(&self.q[i]) {
                return self.q.remove(i);
            }

            // Leave room for another CPU job.
            if f.budget < 35 && f.budget > 30 {
                return None;
            }
        }

        // Find another job that fits.
        let index = self.q.iter().position(|job| f.fits(job))?;
        self.q.remove(index)
    }

    fn len(&self) -> usize {
        self.q.len()
    }
}

// the engine was missing some stuff so i put it all here, way easier to find :)
impl Solution {
    // Reserve the worker and budget when a job is dispatched.
    pub(crate) fn on_dispatch(c: &mut Counters, t: &Task) {
        c.workers_reserved += 1;
        c.cpu_reserved += t.cpu_cost;
        c.dispatched += 1;

        if c.workers_reserved > c.peak_workers {
            c.peak_workers = c.workers_reserved;
        }

        if c.cpu_reserved > c.peak_cpu {
            c.peak_cpu = c.cpu_reserved;
        }
    }

    // Budget is already reserved, so only count the started job.
    pub(crate) fn on_start(c: &mut Counters, _t: &Task) {
        c.started += 1;
    }

    // Calculate how much capacity is still available.
    pub(crate) fn free_cap(c: &Counters) -> Capacity {
        Capacity {
            slots: NUM_WORKERS - c.workers_reserved,
            budget: CPU_BUDGET - c.cpu_reserved,
        }
    }

    // Only stop when the producer is done and no jobs are waiting.
    pub(crate) fn should_stop(_c: &Counters, e: bool, z: bool) -> bool {
        e && z
    }

    // Release the lock so multiple workers can run jobs.
    pub(crate) fn run_worker(
        w: usize,
        rx: Arc<Mutex<mpsc::Receiver<WaitingTask>>>,
        p: Arc<Pool>,
    ) -> Vec<TaskRecord> {
        let mut v = Vec::new();
        loop {
            let received = {
                let receiver = rx.lock().unwrap();
                receiver.recv()
            };

            let x = match received {
                Ok(job) => job,
                Err(_) => break,
            };
            let t = x.task;
            let a = p.start_task(w, &t);
            t.run();
            let b = p.finish_task(w, &t);
            v.push(TaskRecord {
                id: t.id,
                kind: t.kind,
                worker_id: w,
                cpu_cost: t.cpu_cost,
                requested_duration_ms: t.duration_ms,
                arrival: x.arrived_at,
                start: a - p.origin(),
                finish: b - p.origin(),
            });
        }
        v
    }
}
