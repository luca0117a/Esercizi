//?Immagina un sistema che gestisce una coda di lavori.
//?Ogni lavoro è rappresentato da una struct e deve essere elaborato da più thread.
//TODO PARTE A : ANALISI DELLA MEMORIA
#[derive(PartialEq, Clone, Debug)]
enum Priority {
    Low,
    High(u64), // 8 byte
}

struct Job {
    id: u16, // 2 byte
    priority: Priority, // enum occupa 8 byte + 1 tag
    description: String, // 24 byte
}


// guida allineament priority con 8 byte
// id --> 2 byte
// padding --> 6 byte
// priority --> 8 byte
// priority tag --> 1 byte
// padding --> 7 byte
// description --> 24 byte

//totale --> 48 byte nello stack

// il contenuto della Stringa description si trova nell'heap. Non ci troviamo di fronte ad una &str, 
// il cui contenuto sarebbe salvato immutabile sullo stack, ma ad un oggetto di tipo String (che contiene un puntatore ad 8 byte,
// la lunghezzza della stringa 8 byte e la capacità 8 byte nello stack), ma il dato effettivo si trova nell heap //! Sono un coglione perchè &str non viene salvato mello stack ma è un fat pointer ,ma nello statico dell'eseguibile o nello stack

//TODO PARTE B : CONCORRENZA
//? Vogliamo che il Job venga condiviso tra 4 thread "Operai".
//? I thread devono poter leggere la description contemporaneamente (molte letture).
//? Solo un thread "Supervisore" può cambiare la priority da Low a High.
//? Il Supervisore deve notificare gli Operai quando una priorità viene alzata, e gli Operai devono attendere questa notifica senza consumare CPU.

use std::collections::btree_map::Range;
use std::ptr::eq;
use std::sync::{Arc, Condvar, Mutex, RwLock};
use std::thread;
// commento : dice che il supervisore deve notificare, quindi dovrò aggiungere una condvar alla struct
struct Job_Real {
    id: u16,
    priority: Mutex<Priority>, 
    description: String,
    condv : Condvar
}

fn main(){
    

    // let job_shared = Arc::new(RwLock::new(Job_Real{ //! Errore --> in questo caso specifico, seppur sia solitamente giusto avere un RwLock fuori,
    // //! è meglio avvolgere solamente con Arc, e dentro usare un Mutex per gestire la compatibilità con la condvar !!
    //     id: 1,
    //     description: String::from(""),
    //     priority: Mutex::new(Priority::Low),
    //     condv: Condvar::new() 
    // }));

    let job_shared = Arc::new(Job_Real{
        id: 1,
        description: String::from("Descrizione del lavoro abbastanza lunga"),
        priority: Mutex::new(Priority::Low),
        condv: Condvar::new() 
    });

    // THREAD OPERAI
    let num_operai = 4;
    let mut handles = Vec::new();
    for operaio in 0..num_operai {
        let job_operai = Arc::clone(&job_shared);
        let handle_operaio = thread::spawn(move || {
           println!("[Operaio {}] leggo la descrizione: {}", operaio, job_operai.description);
        
            // l'operaio deve aspettare che la priorità diventi alta
            let mut priority = job_operai.priority.lock().unwrap();

            while let Priority::Low = *priority{
                println!("[Operaio {}] La priorità è ancora bassa, resto in attesa ...", operaio);
                priority = job_operai.condv.wait(priority).unwrap(); // Operaio attende che cambi stato
            }

            // Da qui, priorità alta
            if let Priority::High(val) = *priority{
                println!("[Operaio {}] La priorità adesso è alta : {}", operaio, val);
            }
        });

        handles.push(handle_operaio);
    }

    // THREAD SUPERVISOR
    let job_supervisor = Arc::clone(&job_shared);
    handles.push(thread::spawn(move || {
        // Dopo tot secondi cambio la priorità
        thread::sleep(std::time::Duration::from_secs(2));
        let mut priority = job_supervisor.priority.lock().unwrap(); 
        println!("[Supervisore] la priorità adesso è {:?}: ", priority);
        println!("[Supervisore] Cambio la priorità e avverto gli operai");
        *priority = Priority::High(10);
        job_supervisor.condv.notify_all();
        })
    );


    for h in handles{
        h.join().unwrap();
    }
    println!("Fine Programma: priority {:?}", job_shared.priority.lock().unwrap());
    thread::sleep(std::time::Duration::from_secs(5));
}