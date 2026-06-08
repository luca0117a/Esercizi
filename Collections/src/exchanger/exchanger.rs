//?  15 febbraio 2021
//? La classe generica Exchanger permette a due thread di scambiarsi un valore di tipo T. 
//? Essa offre esclusivamente il metodo pubblico T exchange( T t) che blocca il thread chiamante senza consumare CPU fino a che un altro thread 
//? non invoca lo stesso metodo, sulla stessa istanza. Quando questo avviene, 
//? il metodo restituisce l’oggetto passato come parametro dal thread opposto. 

use std::sync::{Condvar, Mutex};

struct Exchanger<T>{
    couple : Mutex<(Option<T>,Option<T>)>,
    cvar: Condvar
}

impl <T: Send> Exchanger<T>{
    pub fn new() -> Self{
        Exchanger { couple: Mutex::new((None, None)), cvar: Condvar::new() }
    }

    pub fn exchange(&self, t:T) -> T {
        // questo metodo blocca il thread chiamante in attesa che venga scambiato il valre 
        let mut lock = self.couple.lock().unwrap();

        // aspetto nel caso in cui la coppia precedente non abbia finito lo scambio
        lock = self.cvar.wait_while(lock, |l| l.1.is_some()).unwrap(); // il secondo thread della coppia che si unisce scrive sempre sulla posizione 1,
            //quindi a quel punto si può iniziare una nuova coppia 
        let value_returned;
        // metto il mio valore
        if lock.0.is_none(){ // il primo thread della coppia scrive nella posizione 0 e poi sveglia
            lock.0 = Some(t);

            //notifica
            self.cvar.notify_one();

            // aspetto il secondo thread
            lock = self.cvar.wait_while(lock, |l|  l.1.is_some()).unwrap();

            // assegno il valore di ritorno
            value_returned = lock.1.take().unwrap();

            //sveglio prossimo thread
            self.cvar.notify_one();

        }
        else{ // qui arriva il secondo thread della coppia che scrive sulla posizione 1, Dando la possibilità ad un nuovo thread di aprire una nuova coppia
            lock.1 = Some(t);

            value_returned = lock.0.take().unwrap();

            self.cvar.notify_all();
        }
        value_returned
    }
}