<div style="background-color: rgba(162, 114, 171, 0.4); padding: 20px; border-radius: 10px;">

## 0. Perplexity

After looking over at the README file and the code, it doesn’t seem TOO challenging, but because I am still not the best with Rust, I will have to use resources to help me finish this final. But overall, this final shouldn’t be too difficult since the main idea is already implemented! We’re just helping out our clients with the finished project by fixing its errors and making this program more efficient and easier to use. I am also looking forward to seeing how my other peers work on this assignment, their struggles, and their thought processes. 

## 1. Comprehension

My understanding is that the code uses a first come, first served approach to distribute jobs among 8 workers while respecting a shared budget. Although the program currently runs and passes its tests, there are potential issues with worker efficiency, budget management, and handling pauses between incoming jobs. My job is to review and improve the scheduling system so that all jobs are processed efficiently without violating the client's requirements!

## 2. Engagement

<span style="color: pink;"> **Attempt:** </span>

I opened and reviewed the engine to understand the code: how the jobs arrive, get dispatched, and finish. I noticed that the budget was being reserved too late that it was creating a potential resource-limit violation. So, I tried to correct the resource accounting part so jobs reserve their budget at a dispatched time. Additionally, I reviewed the shutdown behavior and attempted to correct the condition so temporary pauses don't stop the manager. For tests.rs, I added the tests for budget management, temporary empty queues, and resource cleanup! 

Where I got STUCK was the Scheduling optimization. The current FIFO approach refuses to skip a job that doesn't fit the available budget... so I wasn't sure whether changing this to allow smaller jobs to move ahead would violate the client's fairness expectations. Another part that I got STUCK on was worker synchronization. All the workers share a mutex protected receiver. Although workers can execute jobs concurrently, I wasn't able to establish whether contention around receiving jobs affects the overall performance.

<span style="color: pink;">**Consultation:**</span>

Just like the assignment we did during class that mocked this Final, I’m going to assume we do the same thing where we input our information into an ai machine and ask for a couple hints on how to complete the code.

Hint 1: Your current implementation uses First Come, First Served (FIFO). Suppose you have only 20 budget points available.: Job 1 cannot run, Job 2 could run, Job 3 could run. But your current implementation refuses to dispatch anything because Job 1 is at the front. Questions to think about:
1. Does the oldest job always have to run first?
2. Could you search the queue for another job that fits?
3. What happens to fairness if smaller jobs repeatedly skip ahead of larger 
jobs?

Hint 2: You currently use a VecDeque. Look into these methods: .iter(), .position(), .remove(). They might help you find and remove a job that fits without removing everything before it.

Hint 3: Find this line in run_worker: while let Ok(job) = rx.lock().unwrap().recv() {
Ask yourself:
- When does the worker acquire the mutex?
- How long does it hold the mutex?
- Does it release the mutex before executing task.run()?
- Can another worker receive a job while the first worker is executing?
Pay special attention to the fact that recv() is a blocking operation.

Hint 4: Research these Rust concurrency concepts: std::sync::mpsc, std::sync::Mutex, std::sync::Condvar, work distribution among multiple threads.
One important question: Is the mutex protecting the actual job execution, or just access to the receiver? That distinction will help you understand whether the mutex is actually your performance bottleneck.

Hint 5: Don't automatically assume that using a mutex means your workers are running sequentially. Try comparing:
- How many workers actually receive jobs?
- How many jobs overlap in execution?
- How much time is spent waiting?
- Does changing the scheduling strategy improve the makespan?


<span style="color: pink;">**Implementation:** </span>

After using the hints, I managed to, hopefully, complete the project well and checked all the checkboxes. 

For what I was first stuck on, I fixed the scheduling optimization by using let index = self.q.iter().position(|job| free.fits(job))?; self.q.remove(index) because it searches for the first  job that fits the available resources and removes only that job. Smaller jobs can run instead of leaving available workers and budget unused while waiting for a larger job.

For what I was next stuck on, I fixed the worker synchronization making the receiving operation explicitly separate from job execution by doing: let job = { let receiver = rx.lock().unwrap(); receiver.recv()}; After receiving a job, the mutex is released. The worker can then execute the task without holding the receiver lock. Now, Multiple workers can execute their jobs concurrently instead of holding the shared receiver mutex throughout execution.

## 3. Discourse

<span style="color: purple;">**Moises Martinez:** </span>

<span style="color: #BF77F6;">**Feedback:**</span>

<span style="color: blue;">**Armando Sanchez:**</span>

<span style="color: #77b2f6;">**Feedback:**</span>

## 4. Reflections



</div>