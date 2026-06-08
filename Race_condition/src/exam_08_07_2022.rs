//? Domanda 4
//? Q4: "All'interno di un programma è necessario garantire che non vengano eseguite
//? CONTEMPORANEAMENTE più di N invocazioni di operazioni potenzialmente lente.

//? A questo scopo, è stata definita la struttura dati ExecutionLimiter che viene inizializzata con il
//? valore N del limite. Tale struttura è thread-safe e offre solo il metodo pubblico generico execute( f ),
//? che accetta come unico parametro una funzione f, priva di parametri che ritorna il tipo generico
//? R. Il metodo execute(...) ha, come tipo di ritorno, lo stesso tipo R restituito da f ed ha il compito di
//? mantere il conteggio di quante invocazioni sono in corso. Se tale numero è già pari al valore N
//? definito all'atto della costruzione della struttura dati, attende, senza provocare consumo di CPU,
//? che scenda sotto soglia, dopodiché invoca la funzione f ricevuta come parametro e ne restituisce il
//? valore. Poiché l'esecuzione della funzione f potrebbe fallire, in tale caso, si preveda di
//? decrementare il conteggio correttamente.

use std::sync::{Arc, Condvar, Mutex, atomic::AtomicI32};

struct Limiter {
    counter: Mutex<i32>,
    max : i32,
    condvar: Condvar
}

impl Limiter {
    pub fn new () -> Self{
        Self{
            counter: Mutex::new(0),
            max: 10, 
            condvar:Condvar::new()
        }
    }

    pub fn execute <F, R> (&self, fun: F ) -> R
    where F : Fn() -> R {
        let mut counter = self.counter.lock().unwrap();
        println!("[Thread] il counter è {}", *counter);

        while *counter  >= self.max // condizione
        {
            counter = self.condvar.wait(counter).unwrap();
        }

        *counter += 1;
        println!("[Thread] ho aggioranto il counter :{}", *counter);
        drop(counter);
        
        let _guard = LimitGuard { limiter: self }; // Adesso sia in caso di esecuzione normale
        // sia in caso di panic, l' unwinding in caso di panic permetterà di rilasciare tutte le risorse e decrementare il counter correttamente

        let result = fun();

        result
        
        
        }
}

//*  Questa Struct mi consente di istanziare un riferimento alla struct Limiter, così che,
//* implementando il tratto drop, possa essere gestito il rilascio delle risorse e il 
//* decremento del contatore "counter" quando viene eseguita la fun() generica

struct LimitGuard <'a> { 
    limiter : &'a Limiter,
}

impl <'a> Drop for LimitGuard<'a> {
    fn drop(&mut self) {
        let mut counter = self.limiter.counter.lock().unwrap();
        *counter -= 1;

        // devo notificare ad un altro thread che adesso può operare
        self.limiter.condvar.notify_one();

    }
}
fn main () {
   
   
}