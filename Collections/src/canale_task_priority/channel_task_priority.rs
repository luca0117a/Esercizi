

// Struttura condivisa Thread Safe
use std::sync::{Mutex, Condvar};
use std::collections::BinaryHeap;
use std::cmp::Ordering;

type Task = Box<dyn FnOnce() + Send + 'static>;

struct PrioritizedTask {
    task: Task,
    priority: usize,
}

impl PartialEq for PrioritizedTask {
    fn eq(&self, other: &Self) -> bool { self.priority == other.priority }
}
impl Eq for PrioritizedTask {}
impl PartialOrd for PrioritizedTask {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> { Some(self.cmp(other)) }
}
impl Ord for PrioritizedTask {
    fn cmp(&self, other: &Self) -> Ordering { other.priority.cmp(&self.priority) } // Min-Heap
}

pub struct PriorityChannel {
    // Inserisci qui i campi: un Mutex che protegge il BinaryHeap e una Condvar
    heap: Mutex<BinaryHeap<PrioritizedTask>>,
    cvar: Condvar,
}

impl PriorityChannel {
    pub fn new() -> Self {
        PriorityChannel { heap: Mutex::new(BinaryHeap::new()), cvar: Condvar::new() }
    }

    pub fn push<F>(&self, task: F, priority: usize)
    where
        F: FnOnce() + Send + 'static,
    {
        //acquisisco lock sul mutex
        let mut guard = self.heap.lock().unwrap();

        // pusho task nell heap
        guard.push(PrioritizedTask {
            task: Box::new(task),
            priority: priority}
        );

        // Notifichiamo che è stato inserito un elemento
        self.cvar.notify_one();
    }

    pub fn pop_wait(&self) -> Task {
        let mut guard = self.heap.lock().unwrap();
        // devo controllare se la coda è vuota e in caso sto in wait
        while guard.is_empty() {
            guard = self.cvar.wait(guard).unwrap();
        }
        let prioritized_task = guard.pop().unwrap();
        prioritized_task.task
    }

}