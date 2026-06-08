// 13 gennaio 2025

//? La struct DelayedExecutor permette di eseguire funzioni in modo asincrono, dopo un certo intervallo di tempo. Essa offre tre metodi:

//? new() -> Self crea un nuovo DelayedExecutor

//? execute<F: FnOnce()+Send+'static>(f:F, delay: Duration) -> bool
//?     se il DelayedExecutor è aperto, accoda la funzione f che dovrà essere eseguita non prima che sia
//?     trascorso un intervallo pari a delay e restituisce true; se invece il DelayedExecutor è chiuso, restituisce false.

//? close(drop_pending_tasks: bool) chiude il DelayedExecutor;
//?     se drop_pending_tasks è true, le funzioni in attesa di essere eseguite vengono eliminate, altrimenti vengono eseguite a tempo debito.
//? DelayedExecutor è thread-safe e può essere utilizzato da più thread contemporaneamente. 
//? I task sottomessi al DelayedExecutor devono essere eseguiti in ordine di scadenza. All'atto della distruzione di un DelayedExecutor, 
//? tutti i task in attesa sono eliminati, 
//? ma se è in corso un'esecuzione questa viene portata a termine evitando di creare corse critiche. Si implementi questa struct in linguaggio Rust.

//* Considerazioni */
// Task deve essere una struct, sottomessa al Delayed executor, e devono essere eseguiti in oridne di scadenza.
// per far ciò , dobbiamo implementare la collezione binaryTree (coda prioritaria), che però è un max heap,
// quindi dobbiamo ottenre un min heap attraverso il tratto Ord

use std::{collections::BinaryHeap, sync::{Arc, Condvar, Mutex}, thread::{self, JoinHandle}, time::{Duration, Instant}};

// ======= Task ============
struct Task {
    f: Box<dyn FnOnce() + Send + 'static>,
    expiration: Instant,
}

impl PartialEq for Task{
    fn eq(&self, other: &Self) -> bool {
        self.expiration == other.expiration
    }
}

impl Eq for Task {}

impl PartialOrd for Task{
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for Task {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        other.expiration.cmp(&self.expiration)  // Invertiamo l´ordine per avere min heap 
    }
}

//=============== Delayed Executor 
struct SharedState{
    tasks: BinaryHeap<Task>,
    is_closed: bool
}
pub struct DelayedExecutor {
    state: Arc<(Mutex<SharedState>, Condvar)>,
    worker: Option<JoinHandle<()>>
}

impl DelayedExecutor{
    pub fn new() -> Self {
        let state = Arc::new(
            (Mutex::new(SharedState{
                tasks: BinaryHeap::new(),
                is_closed: false
            }), Condvar::new())
        );

        let state_clone = Arc::clone(&state);
        let worker = thread::spawn(move || {
            let (lock, cvar) = &*state_clone;

            loop {
                let mut shared_state = lock.lock().unwrap();

                // verifico che sia chiuso
                if shared_state.is_closed && shared_state.tasks.is_empty(){
                    break;
                }

                // se non è chiuso aspetto
                if shared_state.tasks.is_empty(){
                    shared_state = cvar.wait(shared_state).unwrap();
                    continue;
                }

                let now = Instant::now();
                let expiration = shared_state.tasks.peek().unwrap().expiration; // ritorna il primo elemento (minore qui)

                if now > expiration{ //task scaduto quindi rilascio
                    let task = shared_state.tasks.pop().unwrap();
                    drop(shared_state);
                    (task.f)()
                }else {
                        // task futuro
                        let duration = expiration - now;
                        let _ = cvar.wait_timeout(shared_state,duration).unwrap();
                } 
            }
        });

        DelayedExecutor { state, worker: Some(worker) }
    }

    pub fn execute<F: FnOnce() + Send + 'static>(&self, f: F, delay: Duration) -> bool{
        let (lock, cvar) = &*self.state;
        let mut shared_state = lock.lock().unwrap();

        if shared_state.is_closed {
            return false;
        }

        let task = Task {
            f: Box::new(f),
            expiration: Instant::now() + delay,
        };

        shared_state.tasks.push(task);
        cvar.notify_all();
        true
    }

    pub fn close(&mut self, drop_pending_tasks: bool) {
        let (lock, cvar) = &*self.state;
        let mut shared_state = lock.lock().unwrap();

        shared_state.is_closed = true;
        if drop_pending_tasks {
            shared_state.tasks.clear();
        }
        cvar.notify_all();
    }
    
}
 
impl Drop for DelayedExecutor {
    fn drop(&mut self) {
        // Chiude l'esecutore eliminando i task pendenti come richiesto dal testo
        self.close(true); 
        
        if let Some(handle) = self.worker.take() {
            let _ = handle.join(); // wait dei thread
        }
    }
}

