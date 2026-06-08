use std::{collections::VecDeque, sync::{Arc, Condvar, Mutex}, thread::{self, JoinHandle}};



struct  LooperState <Message: Send +'static>{
    veq_deq: VecDeque<Message>,
    active: bool // indica se posso droppare una volta finito, se la coda è vuota ma attiva, posso comunque aspettare messagggi,
    // viceversa, chiudo
}

struct Looper <Message: Send +'static>{
    state: Arc<Mutex<LooperState<Message>>>,
    cvar: Arc<Condvar>,
    worker_thread: Option<JoinHandle<()>>,
}

impl <Message: Send +'static> Looper <Message> {
    pub fn new<P,C>(process: P, cleanup: C) -> Self
    where P: Fn(Message) + Send + 'static, C: FnOnce() +Send + 'static {

        //inizializzo lo stato
        let state = Arc::new(Mutex::new(LooperState{
            veq_deq: VecDeque::new(),
            active:true
        }));
        //inizializzo condvar
        let cvar = Arc::new(Condvar::new());

        // clono
        let state_cloned = Arc::clone(&state);
        let cvar_cloned =Arc::clone(&cvar);

        // spawn thread
        let handle = thread::spawn(move || {

            loop{

                //lock
                let mut state_lock = state_cloned.lock().unwrap();

                // attesa delle condizioni
                state_lock = cvar_cloned.wait_while(state_lock, |s| s.veq_deq.is_empty() && s.active ).unwrap();
                // condizione uscita
                if !state_lock.active && state_lock.veq_deq.is_empty(){
                    break;
                }

                // estraggo messaggio FIFO
                if let Some(msg) = state_lock.veq_deq.pop_front(){
                    drop(state_lock); // adesso non mi serve più e lo rilascio subito per altri thread

                    process(msg);
                } 
            }
            // eseguo cleanup
            cleanup();            
        });

        // ritorno il Looper
        Looper { state, cvar, worker_thread: Some(handle) }

    }

    pub fn send(&self, msg: Message) {
        // lock
        let mut state_lock = self.state.lock().unwrap();

        // accetto messaggi solo se il looper non è in chiusura
        if state_lock.active {
            state_lock.veq_deq.push_back(msg);
            // notifichiamo il thread del nuovo messaggio
            self.cvar.notify_one();
        }
    }
}

// devo gestire la chiusura
impl <Message: Send + 'static> Drop for Looper<Message> {
    fn drop(&mut self) {
        // per droppare devo settare active a false
        let mut  lock = self.state.lock().unwrap();
        lock.active = false;
        // notifico del cambiamento 
        self.cvar.notify_all();

        // attendo il rilascio di tutte le risorse e terminazione thread
        if let Some(handle) = self.worker_thread.take() {
            handle.join().unwrap();
        } 
    }


}