<div style="background-color: rgba(162, 114, 171, 0.4); padding: 20px; border-radius: 10px;">

## 0. Perplexity

After looking over at the README file and the code, it doesn’t seem TOO challenging, but because I am still not the best with Rust, I will have to use resources to help me finish this final. But overall, this final shouldn’t be too difficult since the main idea is already implemented! We’re just helping out our clients with the finished project by fixing its errors and making this program more efficient and easier to use. I am also looking forward to seeing how my other peers work on this assignment, their struggles, and their thought processes. 

## 1. Comprehension

My understanding is that the code uses a first come, first served approach to distribute jobs among 8 workers while respecting a shared budget. Although the program currently runs and passes its tests, there are potential issues with worker efficiency, budget management, and handling pauses between incoming jobs. My job is to review and improve the scheduling system so that all jobs are processed efficiently without violating the client's requirements!

## 2. Engagement

### CYCLE 1

<span style="color: pink;"> **Attempt:** </span>

I opened and reviewed the engine to understand how jobs arrive, get dispatched, and finish. During this process, I noticed that the CPU budget was being reserved too late, which could potentially cause the resource limit to be exceeded. I attempted to fix this by making jobs reserve their CPU budget at dispatch time instead of when they start running.

Additionally, I reviewed the shutdown behavior and tried to correct the stopping condition so that temporary pauses in incoming jobs would not cause the manager to stop prematurely. In tests.rs, I added tests for budget management, temporarily empty queues, and resource cleanup.

<span style="color: pink;">**Consultation:**</span>

Since I was having trouble understanding some of the engine's behavior, I decided to use AI for guidance, similar to the activity we completed in class.

Hint 1: Think about when resources should be reserved. If a job has been dispatched but has not started running yet, should its CPU budget already be counted? What could happen if multiple jobs are dispatched before their resource usage is recorded?

Hint 2: Consider the difference between an empty queue and a finished workload. If the queue is temporarily empty, does that necessarily mean no more jobs will arrive? How should the manager know when it is actually safe to stop?

Hint 3: Look at how the engine tracks reserved workers and CPU budget. Make sure resources are released when jobs finish so that other jobs can use them.

<span style="color: pink;">**Implementation:** </span>

After considering the hints, I updated the resource accounting so that CPU budget is reserved when a job is dispatched. This helps prevent the system from exceeding the available CPU budget when multiple jobs are waiting to start.

I also adjusted the shutdown condition so the manager only stops when the waiting queue is empty and all job arrivals have been closed. This prevents temporary pauses in incoming jobs from prematurely ending the program.

Finally, I added tests to check that resource limits are respected, temporary empty queues do not stop the manager, and resources are properly released after jobs finish.

### CYCLE 2

<span style="color: pink;"> **Attempt:** </span>

Where I got stuck next was improving the scheduling strategy. The original implementation used First Come, First Served (FIFO), meaning that the oldest job had to be dispatched first. However, if that job did not fit the available CPU budget, the scheduler would refuse to dispatch any other jobs, even if smaller jobs could run.

I was unsure whether allowing smaller jobs to move ahead would violate the client's fairness expectations.

Another area where I got stuck was worker synchronization. All workers shared a mutex-protected receiver. Although I understood that workers could execute jobs concurrently, I was unsure whether contention around receiving jobs affected the overall performance.

<span style="color: pink;">**Consultation:**</span>

I used AI again to get a few hints about the scheduling and synchronization problems.

Hint 1: Suppose there are only 20 CPU budget points available: Job 1 cannot run, Job 2 could run, and Job 3 could run. The current FIFO approach refuses to dispatch anything because Job 1 is at the front.
Questions to consider: Does the oldest job always have to run first? Could you search the queue for another job that fits? What happens to fairness if smaller jobs repeatedly skip ahead of larger jobs?

Hint 2: Since the scheduler uses a VecDeque, look into these methods:
- .iter()
- .position()
- .remove()
These methods could help find and remove a job that fits without removing the jobs before it.

Hint 3: Look at this line in run_worker: while let 0k(job) = rx.lock().unwrap().recv(). Consider the following questions:
- When does the worker acquire the mutex?
- How long does it hold the mutex?
- Does it release the mutex before executing task.run()?
- Can another worker receive a job while the first worker is executing?
- Pay special attention to the fact that recv() is a blocking operation.

Hint 4: Research these Rust concepts to better understand how the workers communicate:
- std::sync::mpsc
- std::sync::Mutex
- std::sync::Condvar
- Work distribution among multiple threads
One important question is whether the mutex protects the actual job execution or just access to the receiver.

Hint 5: Don't automatically assume that using a mutex means workers are running sequentially. Try comparing:
- How many workers actually receive jobs?
- How many jobs overlap in execution?
- How much time is spent waiting?
- Does changing the scheduling strategy improve the overall makespan?

<span style="color: pink;">**Implementation:** </span>

After using the hints, I was able to address both problems.

For the scheduling optimization, I used: let index = self.q.iter().position(|job| free.fits(job))?; self.q.remove(index).
This searches the queue for the first job that fits the available resources and removes only that job. As a result, smaller jobs can run instead of leaving available workers and CPU budget unused while waiting for a larger job.

For worker synchronization, I separated the receiving operation from job execution:
let job = { let receiver = rx.lock().unwrap(); receiver.recv() };
The mutex is released after the receiving operation finishes. The worker can then execute the task without holding the receiver lock. This allows multiple workers to execute their jobs concurrently, even though access to the shared receiver is still synchronized.

Overall, these changes helped improve resource management, scheduling efficiency, and worker coordination.

## 3. Discourse

<span style="color: #BF77F6;">**Moises Martinez:** </span>

Moises' fork that leads to his CYCLES.md:
https://github.com/legallyadopted/rust_concurrency_final/blob/main/CYCLES.md

<span style="color: purple;">**Feedback:**</span>

His Step 2 was very simple and easy to understand! It was pretty much straight to the point, no further explanation and no massive paragraphs that look like word vomit (mostly referring to him putting bullet points under “Implementation”). To my surprise, he really knew what he was doing and was doing it well; he knew what to fix and how to fix it, so that impressed me when I read his explanations and how he needed less resources to figure out the problem. Overall, I like his explanation and how he solved the problem.

<hr style="border: 0; border-top: 2px solid #3e2244; width: 95%; margin: 20px auto;">


<span style="color: #77b2f6;">**Armando Sanchez:**</span>

Armando's fork that leads to his CYCLES.md:        
https://github.com/mxndo-man/rust_concurrency_final/blob/main/CYCLES.md 

<span style="color: blue;">**Feedback:**</span>

I really liked  Armando’s step 2 as well! He thoroughly explained his thought processes and what exactly he was fixing up! It was very helpful, as well, for him to add in the results for every time he tested his program. It gave him an opportunity to document the errors and what his next cycle will be. For the consultations, he also used a couple other files in the repository to help him figure out and understand the code/problem better. When I did that with src/engine.rs and others, it helped me understand the code/problem well. Even though he wrote a lot of paragraphs, he managed to write the important processes down and didn’t feel like he was blabbing. Overall, I liked his interpretation and how he added the results to him testing his code!

## 4. Reflections

Personally, this final was a little challenging, but it was very doable! Being able to use resources helped me a lot to complete the program. It was a lot of studying the code and trying to understand every single line before I can get started. I also liked the idea of having our thought processes being put in cycles. It allows us to see what we attacked first and how we move on from fixing an error to fixing the next! Moreover, it was interesting to see how many cycles my peers took and how they managed their workload while completing this final. 


</div>