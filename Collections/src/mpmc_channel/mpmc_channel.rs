use std::{collections::VecDeque, sync::{Condvar, Mutex}};


// buffer circolare di n elementi 
struct ChannelState<E: Send>{
    ved_deque: VecDeque<E>, // buffer circolare di 'capacity' elementi
    capacity: usize,
    closed: bool
}
// in questo genere di esercizi è meglio incapsulare tutto ciò che riguarda lo stato in una struct da passare al wrapper esterno come variabile
// per controllarne campi interni tramite mutex avvolto attorno e cvar dedicate
struct MpMcChannel<E: Send>{
    state: Mutex<ChannelState<E>>,
    cv_is_full: Condvar,
    cv_is_empty: Condvar
}

impl <E: Send> MpMcChannel<E> {
    pub fn new(n:usize) -> Self{
        // creo istanza di channel con buffer n elementi
        MpMcChannel { state: Mutex::new(ChannelState { ved_deque: VecDeque::new(), capacity: n, closed: false }), 
                    cv_is_full: Condvar::new(), cv_is_empty: Condvar::new() }
    }

    pub fn send(&self, e: E) -> Option<()> {

        let mut guard = self.state.lock().ok()?;

        // se il canale è già chiuso
        if guard.closed{
            return None;
        } 

        while guard.ved_deque.len() == guard.capacity  && !guard.closed{
            guard = self.cv_is_full.wait(guard).ok()?;
        }

        if guard.closed {
            return None;
        }

        guard.ved_deque.push_back(e);

        self.cv_is_empty.notify_one();

        Some(())


    }

    // Incompleto : Mancano recv() e shutdown()
}

