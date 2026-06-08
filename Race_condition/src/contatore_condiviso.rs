use std::thread::JoinHandle;
//? Creare 10 thread che incrementano tutti lo stesso intero.
use::std::{thread, sync::{Arc,Mutex}};

fn main (){
    // 1. Inizializzazione
     let counter = Arc::new(Mutex::new(0)); // Mutex per consentire la modifica, Arc per la conidvisione thread safe

     let mut handles = Vec::new(); // per salvare i join handle

     for i in 0..10 {
        // 2 Clona fuori dal thread da spawnare
        let c_clone = Arc::clone(&counter);

        // 3 Trasferimento del clone del dato
        let handle = thread::spawn(move || {
            // 4 Accesso al dato 
            let mut val = c_clone.lock().unwrap();
            * val += 1; // modifica del valore tramite dereferenziazione
            println!("[Thread N{}] --> ho modificato il contatore a : {}", i , *val);
            // rilascio del lock
        });
        handles.push(handle);
     }

     // 5 Sincronizzazione --> aspettiamo il termine di tutti
     for i in handles{
        i.join().unwrap();
    }

    println!("Risultato finale : {}", *counter.lock().unwrap());
}