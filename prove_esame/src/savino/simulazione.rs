//? Domanda 1
// Q1: "Si scriva un programma in cui una funzione generica (generateVector da scrivere a sua volta) 
// generi un vettore accettando in ingresso il numero di elementi, facendo in modo che il programma principale
//  ne usi il risultato per stamparlo a video, minimizzando il contributo di memoria usata."

use std::sync::Mutex;



pub fn generate_vector<T: Clone + Default>(n: usize) -> Vec<T> {
    vec![T::default(); n]
} 

//? Domanda 2
// Q2: "a) Si scriva una struttura con implementazioni o Tratti (o classe generica se C++) (chiamata MinEvaluator) 
// che consenta di calcolare il minimo tra due vettori di interi, 
// dove il minimo si intende il vettore con la somma degli elementi più piccola



struct MinEvaluator{
    vec1: Vec<i32>,
    vec2: Vec<i32>,
}

impl  MinEvaluator{
    pub fn min(&self) -> Vec<i32>{
        if self.vec1.iter().sum::<i32>() < self.vec2.iter().sum::<i32>(){
            return self.vec1.clone();
        }
        else {
            return self.vec2.clone();
        }
    }
}

//?Domanda 3
// Q3: "Si definisca il modello esecutivo delle condition variables. Si illustri con un esempio di codice le situazioni
// in cui sia necessario introdurre tale costrutto, sviluppando due funzioni thread"

/*
Le condition variables sono delle variabili, spesso a predicati booleani e mutex, che bloccano,
lo stato di un thread, senza creare situazioni di Polling (ovvero evitando il consumo a vuoto di CPU).
*/

//Esempio
use std::sync::{Arc,Condvar};
use std::thread::{self, JoinHandle};
struct Monitor{
    state: Mutex<i32>,
    cvar: Condvar,
}

fn main(){
    let monitor_shared = Arc::new(Monitor{
        state: Mutex::new(0),
        cvar: Condvar::new(),
    });

    let mut handles : Vec<JoinHandle<()>> = vec![];
        let monitor_clone1 = monitor_shared.clone();
        //thread che aspetta variazione dello state
        handles.push(thread::spawn(move || {
            let mut lock = monitor_clone1.state.lock().unwrap();
            // fino a che il valore è 0, dormo
            while *lock == 0 {
                lock = monitor_clone1.cvar.wait(lock).unwrap();
            }

            // da qui in poi mi sono svegliato
            println!("Il nuovo valore dello stato è {}", *lock);
        }));

        let monitor_clone2 = monitor_shared.clone();

        handles.push( thread::spawn(move || {
            let mut lock = monitor_clone2.state.lock().unwrap();
            
            *lock += 1;
            // notifica l'altro thread
            monitor_clone2.cvar.notify_one();
            
        }));

        for h in  handles{
            h.join().unwrap();
        }
}

//? Domanda 4
/*
Q4: "Si definisca il concetto di smart pointer e l'insieme degli smart pointers disponibili nel linguaggio C++ e Rust. 
Si descriva, usando un esempio, cosa avviene quando uno smart pointer è affetto dalla fine improvvisa del programma a seguito di un eccezione."
*/

/*
uno smart pointer, come suggerisce la parola, è un tipo che permette di sfruttare le proprietà dei puntatori nativi ed aggiungere peculiarità utili.
Tra i più utili: Garantire inizializzazione e rilascio delle risorse, gestire i casi di weak pointer , per evitare ciclicità indefinite,
conteggio dei riferimenti o accesso esclusivo.

Smart Pointer in rust:
Box, Rc, Refcell, Cell, Weak, Mutex, Rwlock, Cow, Rc, Arc
*/

//? Domanda 5

/*
    Q5: "Si definiscano le caratteristiche esecutive di un processo, distinguendo un processo singolo ed uno in cui vi sia duplicazione (SO windows e Linux).
    Si definiscano inoltre i principi che legano il singolo processo ai thread in entrambe le situazioni (dalla prospettiva del SO linux)".
*/