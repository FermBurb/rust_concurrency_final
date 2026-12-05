use std::collections::VecDeque;
use std::sync::{Arc, Mutex, mpsc};
use std::time::Duration;

use crate::client::policy::{Capacity, Policy, WaitingTask};
use crate::client::recording::{Counters, TaskRecord};
use crate::client::workload::{NUM_WORKERS, Task, CPU_BUDGET};
use crate::engine::Pool;

// my job manager!! first come first served, like the line at the store.
// whoever came first goes first and nobody cuts. thats the fairest so its the best
#[derive(Default)]
pub(crate) struct Solution {
    q: VecDeque<WaitingTask>,
}


impl Policy for Solution {
    fn push(&mut self, j: WaitingTask) {
        self.q.push_back(j); // new jobs go to the back of the line
    }

    //pop now first searches for the largest job the budget is able to allow
    //if that search fails, it resumes to resorts to FIFO to level with baseline
    //to keep workers mostly busy, some workers would occasionally deal with the cheapest jobs
    //but these workers only take these jobs when there is a spot available, and the previous searches has failed
    fn pop(&mut self, free: Capacity, _now: Duration) -> Option<WaitingTask> {

        let available_workers = free.slots;

        let largest = self.q.iter().enumerate()
            .max_by_key(|(_, job)| job.task.duration_ms)
            .map(|(index, _)| index);

        let smallest = self.q.iter().enumerate()
            .min_by_key(|(_, job)| job.task.duration_ms)
            .map(|(index, _)| index);

        
        if let Some(index) = largest {
            if free.fits(&self.q[index]) {
                return self.q.remove(index);
            }
        }

        if let Some(front) = self.q.front() {
            if free.fits(front) {
                return self.q.pop_front();
            }
        }
        
        
        if available_workers == 1{            
            if let Some(index) = smallest {
                if free.fits(&self.q[index]) {
                    return self.q.remove(index);
                }
            }
        }

        None
    }

    fn len(&self) -> usize {
        self.q.len()
    }
}

// the engine was missing some stuff so i put it all here, way easier to find :)
impl Solution {
    // job got sent to a worker so it takes a worker. budget is NOT counted here on purpose!!
    // the job is just sitting in the channel so why would it use budget. see on_start

    //this guy above me is mildly stupid
    //the manager already checks if there is enough space in cpu to accept a job
    //if there is, it calls on_dispatch, therefore on_dispatch should reserve a cpu spot
    //if instead on_start reserves the cpu spots, it run risk of reserving the spot too late
    //where manager may already have found another job to reserve eventhough there is no space in cpu
    pub(crate) fn on_dispatch(c: &mut Counters, t: &Task) {
        c.workers_reserved += 1;
        c.cpu_reserved += t.cpu_cost;
        c.dispatched += 1;

        //used for tests
        c.peak_workers = c.peak_workers.max(c.workers_reserved);
        c.peak_cpu = c.peak_cpu.max(c.cpu_reserved);
    }

    // ok NOW the job is actually running so NOW it uses budget. zero wasted budget
    pub(crate) fn on_start(c: &mut Counters, _t: &Task) {
        c.started += 1;
       
    }

    // how many workers and how much budget are free. the min(100) is just so it cant
    // go negative, it never goes over 100 anyway bc the manager checks first lol
    pub(crate) fn free_cap(c: &Counters) -> Capacity {
        Capacity {
            slots: NUM_WORKERS - c.workers_reserved,
            budget: CPU_BUDGET - c.cpu_reserved,
        }
    }

    // e = nothing waiting, z = producer is done.
    // ALSO stop when every job that came in is finished. jobs come nonstop so that
    // means we are done. this way it never gets stuck at the end!!

    //e is when there are no jobs waiting to be taken
    //z is when the producer is not adding anymore jobs in the channel
    //d states to be when all jobs from the workers are completed

    //this risks a moment where during normal operation
    //all jobs handed out could have a chance of being finished by the workers
    //while at the same time, the producer has not yet added a job in policy
    //this results in should_stop tricking the manager to belive there is no more jobs to hand out
    //leaving the jobs yet to be added by the producer to be ignored
    //therefore, d is unnecessary
    pub(crate) fn should_stop(_c: &Counters, e: bool, z: bool) -> bool {
        e && z
    }

    // every worker grabs the next job and runs it. while let is shorter than a loop
    // and the lock is only held for like a nanosecond while it grabs the job
    pub(crate) fn run_worker(
        w: usize,
        rx: Arc<Mutex<mpsc::Receiver<WaitingTask>>>,
        p: Arc<Pool>,
    ) -> Vec<TaskRecord> {
        let mut v = Vec::new();

        //while loop states a lock with "rx" when a job is taken by the worker
        //but lock is never released until rx goes out of scope which is outside of the loop
        //lock should be released before the worker actual works on the job to allow other workers to access the jobs

        //locks can be released when it goes out of scope
        
        //replace the while loop with a normal loop
        //create a "received" vaiable for the Ok(x) to use
        //with another variable called "receiver" in its own scope declared by received, 
        //where whatever result receiver finds, it will pass it on to "received"
        //receiver will act as a messenger that tells all other 
        //receivers to not deliver the "job" to "received" until this thread does

        //-----------------------
        loop{
            let received = {
                let receiver = rx.lock().unwrap();
                receiver.recv()
            };

            let Ok(x) = received else{
                break;
            };
        //-----------------------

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
