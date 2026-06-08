use std::collections::BinaryHeap;
use std::sync::{Condvar, Mutex};
use std::time::{Duration, Instant};

use std::cmp::Ordering;

#[derive(PartialEq, Eq)]
struct MinInstant(Instant);

impl PartialOrd for MinInstant {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for MinInstant {
    fn cmp(&self, other: &Self) -> Ordering {
        other.0.cmp(&self.0) // inverso l'ordine estraendo il minore
    }
}

pub struct ExecutionLimiter{
    max_slots: usize,
    window: Duration,
    active_slots: Mutex<BinaryHeap<MinInstant>>,
    cvar: Condvar
}

impl ExecutionLimiter{

    pub fn new(max_slots: usize, window: Duration, ) -> Self {
        ExecutionLimiter { max_slots , window, active_slots: Mutex::new(BinaryHeap::new()), cvar: Condvar::new() }
    }

    // esegue F e restituisce il risultato R rispettando il limite temporale
    // Se il numero di esecuzioni avviate nell'ultimo intervallo pari a window ha raggiunto max_slots,
    // il thread chiamante si blocca finché lo   scorrere del tempo non libera uno slot permettendone l'esecuzione.
    pub fn run <F,R> (&self, f:F,) -> R
    where  F:FnOnce() -> R{
        let mut guard = self.active_slots.lock().unwrap();

        loop {
            let now= Instant::now();

            while let Some(oldest) = guard.peek(){
                if oldest.0 + self.window <= now{
                    guard.pop();
                }
                else{
                    break;
                } 
            }
            // se ci sono posti liberi
            if guard.len() < self.max_slots{
                break;
            }

            // se è pieno 
            if let Some(oldest) = guard.peek(){
                let expire_time = oldest.0 + self.window;
                if expire_time > now{
                    let remaining = expire_time - now;

                    guard = self.cvar.wait_timeout(guard, remaining).unwrap().0;
                } 
            }
        }

        guard.push(MinInstant(Instant::now()));

        drop(guard);

        // eseguo
        let result = f();
        
        // Sveglia eventuali altri thread (il tempo che passa potrebbe aver liberato slot)
        self.cvar.notify_all();
        
        result
    }
}