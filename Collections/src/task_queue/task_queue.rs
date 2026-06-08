//? Livello 1: La Coda di Task con Priorità Invertita

use std::collections::BinaryHeap;

// definisco alias per il task --> rende il codice più pulito 
type Task = Box<dyn FnOnce() + Send + 'static>;
// struct suppporto
struct PrioritizedTask {
    task: Task,
    priority: usize
}

// Adesso implemento i tratti di ordinamento
impl PartialEq for PrioritizedTask{
    fn eq(&self, other: &Self) -> bool {
        self.priority == other.priority // indica che due task sono uguali se hanno la stessa priorità
    }
}

impl Eq for PrioritizedTask{}

impl PartialOrd for PrioritizedTask{
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(other.priority.cmp(&self.priority)) // delega ad Ord lìordinamento
    }
}

impl Ord for PrioritizedTask{
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        self.priority.cmp(&other.priority).reverse() // decido l'ordinamento --> Naturale + reverse()
    }
}


struct TaskQueue{
    heap: BinaryHeap<PrioritizedTask>,
}

impl TaskQueue{
    pub fn new() -> Self{
        TaskQueue { heap: BinaryHeap::new() }
    }

    // devo accettare una closure generica
    pub fn push<F> (&mut self, task: F, priority : usize) // deve essere &mut self perchè restituisco la stessa istanza con un 
    // elemento pushato
    where F: FnOnce() + Send + 'static{
        // creazione del task con priorità
        // push del task nell heap
        let prioritized_task = PrioritizedTask{
            task : Box::new(task), //trasforma il tipo F in un box dinamico allocato nell heap
            //* */ perchè usiamo la box ? perchè a tempo di compilazione non conosciamo la dimensione da allocare, quindi lasciamo nello stack
            //* */ solamente il puntatore e allochiamo nello heap il task
            priority: priority,
        };
        self.heap.push(prioritized_task);
    }
    


    pub fn execute_next(&mut self) { // anche qui &mut self perchè devo estrarre un elemento e restituire l'istanza modificata
        // devo estrarre il primo elemento dell heap 
        let extracted_task = self.heap.pop();
        if let Some(prioritized) = self.heap.pop(){
            (prioritized.task)(); // è necessario mettere le parentesi tonde attorno perchèm altrimenti il rust
            // cercherebbe un metodo con notazione puntata
        } 
    }
}