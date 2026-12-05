
use std::collections::VecDeque;
use std::sync::{Arc, Mutex, mpsc};
use std::time::Duration;

use crate::client::policy::{Capacity, Policy, WaitingTask};
use crate::client::recording::{Counters, TaskRecord};
use crate::client::workload::{CPU_BUDGET, NUM_WORKERS, Task};
use crate::engine::Pool;

#[derive(Default)]
pub(crate) struct Solution {
    q: VecDeque<WaitingTask>,
}

impl Policy for Solution {
    fn push(&mut self, job: WaitingTask) {
        self.q.push_back(job);
    }

    // Find the first job that fits instead of always checking
    // only the oldest job.
    fn pop(&mut self, free: Capacity, _now: Duration) -> Option<WaitingTask> {
        let index = self.q.iter().position(|job| free.fits(job))?;

        self.q.remove(index)
    }

    fn len(&self) -> usize {
        self.q.len()
    }
}

impl Solution {
    // Reserve worker slots and CPU budget immediately upon dispatch.
    pub(crate) fn on_dispatch(c: &mut Counters, t: &Task) {
        c.workers_reserved += 1;
        c.cpu_reserved += t.cpu_cost;
        c.dispatched += 1;

        c.peak_workers = c.peak_workers.max(c.workers_reserved);
        c.peak_cpu = c.peak_cpu.max(c.cpu_reserved);
    }

    // The budget is already reserved, so only record the start.
    pub(crate) fn on_start(c: &mut Counters, _t: &Task) {
        c.started += 1;
    }

    // Calculate remaining available resources.
    pub(crate) fn free_cap(c: &Counters) -> Capacity {
        Capacity {
            slots: NUM_WORKERS.saturating_sub(c.workers_reserved),
            budget: CPU_BUDGET.saturating_sub(c.cpu_reserved),
        }
    }

    // Do not stop simply because the queue is temporarily empty.
    pub(crate) fn should_stop(
        _c: &Counters,
        empty: bool,
        arrivals_closed: bool,
    ) -> bool {
        empty && arrivals_closed
    }

    // Execute jobs using the worker pool.
    pub(crate) fn run_worker(
        worker_id: usize,
        rx: Arc<Mutex<mpsc::Receiver<WaitingTask>>>,
        pool: Arc<Pool>,
    ) -> Vec<TaskRecord> {
        let mut records = Vec::new();

        loop {
            // Keep the mutex locked only while receiving a job.
            // Release it before executing the actual task.
            let job = {
                let receiver = rx.lock().unwrap();
                receiver.recv()
            };

            let Ok(job) = job else {
                break;
            };

            let task = job.task;

            let started = pool.start_task(worker_id, &task);

            task.run();

            let finished = pool.finish_task(worker_id, &task);

            records.push(TaskRecord {
                id: task.id,
                kind: task.kind,
                worker_id,
                cpu_cost: task.cpu_cost,
                requested_duration_ms: task.duration_ms,
                arrival: job.arrived_at,
                start: started - pool.origin(),
                finish: finished - pool.origin(),
            });
        }

        records
    }
}
