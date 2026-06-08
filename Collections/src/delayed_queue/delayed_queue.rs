use std::{collections::BinaryHeap, time::Instant};
use std::sync::{Condvar, Mutex, WaitTimeoutResult};
struct DelayedItem<T>{
    item: T,
    expiration: Instant,
}

// implemento l'ordinamento dell'elemento della coda
// implemento sull'attributo che viene usato per ordinare, quindi expiration e non item che è generico

impl <T> PartialEq for DelayedItem <T> {
    fn eq(&self, other: &Self) -> bool {
        self.expiration == other.expiration
    }
}

impl <T> Eq for DelayedItem<T> {}

impl <T> PartialOrd for DelayedItem<T> {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        self.expiration.partial_cmp(&other.expiration)
    }
}

impl <T> Ord for DelayedItem<T> {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        self.expiration.cmp(&other.expiration).reverse()
    }
}

// struct principale
// Adesso questa è una coda di Delayed Item
struct DelayedQueue <T> { // questa Struct così com'è non è Thread safe / condivisibile
    heap: Mutex<BinaryHeap<DelayedItem<T>>>,
    cvar : Condvar, // associato all'istante di tempo determinante nell'ordinamento e nell expiration
}

impl <T: Send> DelayedQueue<T> { // così si indica che si aggiunge il Tratto Send per T
    pub fn new() -> Self {
        DelayedQueue { heap:Mutex::new(BinaryHeap::new()), cvar: Condvar::new() }
    }

    // Inserisce un elemento che non potrà essere estratto prima dell'istante di scadenza i.
    pub fn offer(&self, t:T, i: Instant) {
        let mut guard = self.heap.lock().unwrap();

        // costruisco l'item da inserire
        let item = DelayedItem{
            item: t, expiration: i
        };

        // devo inserire l'elemento nel binaryheap
        guard.push(item);
        // notifico tutti del cambiamento
        self.cvar.notify_all();
    }

    // Cerca l'elemento t con scadenza più ravvicinata: se tale scadenza è già stata oltrepassata, 
    // restituisce Some(t); se la scadenza non è ancora stata superata, attende senza consumare cicli di CPU,
    // che tale tempo trascorra, per poi restituire Some(t); se non è presente nessun elemento in coda,
    // restituisce None. Se, durante l'attesa, avviene un cambiamento qualsiasi al contenuto della coda, 
    // ripete il procedimento suddetto con il nuovo elemento a scadenza più ravvicinata (ammesso che ci sia ancora).
    pub fn take(&self) -> Option<T> {
        
        let mut guard = self.heap.lock().unwrap();

        loop {
            match guard.peek() {
                Some(oldest) => {
                    let now = Instant::now();

                    if oldest.expiration <= now{ // se la scadenza è passata estrai item
                        let popped = guard.pop().unwrap();
                        return Some(popped.item);
                    }else{ // altrimenti aspetta notifica
                        // quanto aspettare??
                        let duration_wait = oldest.expiration - now;
                        // aspetto
                        let (new_guard, _time_result) = self.cvar.wait_timeout(guard, duration_wait).unwrap();
                        guard = new_guard;
                        
                    }
                }
                None => {return None;}
            }
        }
    }

    // restituisce il numero di elementi in coda indipendentemente dal fatto che siano scaduti o meno.
    fn size(&self) -> usize{
        self.heap.lock().unwrap().len()
    }
}
