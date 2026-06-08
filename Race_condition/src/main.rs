pub mod contatore_condiviso;
pub mod canale_mpsc;
pub mod config_struct;
pub mod impianto;
pub mod simulazione_Job_Dispatcher;
pub mod exam_08_07_2022;
use std::{sync::{Arc, Condvar, Mutex, RwLock, atomic::AtomicU32}, thread, vec};
//? "Devi implementare un sistema di monitoraggio per una caldaia.
//? Hai un f32 che rappresenta la temperatura (aggiornata da un sensore) e una struct Allarmi
//? che contiene una lista di stringhe con i log degli errori. 
//? Molti thread devono poter leggere la temperatura, ma solo un thread 'gestore' può aggiungere errori alla lista."


struct Allarmi{
    log_errori : Vec<String>
}

impl Allarmi{
    // costruttore
    pub fn new() -> Self{
        Self { log_errori : Vec::new() }
    }

    // per aggiungere un elemento
    fn add_log(&mut self, msg: String) {
        self.log_errori.push(msg);
    }
}

// Soluzione 2 - mia


struct Caldaia {
    temperatura : AtomicU32,
    allarmi : RwLock<Allarmi>,
    // io avrei usato solo le prime due variabili , sono sufficienti per lo scopo dell'esercizio, 
    // ma se si presentasse la situazione che un thread si dovesse occupare di segnalare l'allarme, dovrebbe usare un loop che consuma CPU
    cvar_pair: (Mutex<bool>, Condvar), // per la condivisione dello stato, per non ricadere nel polling
}

impl Caldaia{
    pub fn new() -> Self{
        Self{
            temperatura : AtomicU32::new(0),
            allarmi : RwLock::new(Allarmi::new()),
            // usiamo il mutex per la protezione in scrittura del booleano
            cvar_pair: (Mutex::new(false), Condvar::new())
        }
    }
}
fn main (){
    // Soluzione 1 - Gemini
    let temperatura = Arc::new(AtomicU32::new(0));
    let allarmi = Arc::new(RwLock::new(Allarmi::new()));

    // clono una variabile alla volta singolarmente e la passo al thread spawnato
    let t_clone = Arc::clone(&temperatura);
    let a_clone = Arc::clone(&allarmi);

    // thread::spawn(move || { 
    //     let temp = t_clone.load(std::sync::atomic::Ordering::SeqCst);
    //     println!("Temperatura : {} ", temp);
    //  });
    
    // Soluzione 2 - Mia 
    let caldaia_shared = Arc::new(Caldaia::new()); // Ricorda di avvolgere le strutture in un Arc in ambienti Thread Safe, altrimenti si hanno problemi di lifetime
    let caldaia_clone  = Arc::clone(&caldaia_shared);
        thread::spawn(move || {
            let temp = caldaia_clone.temperatura.load(std::sync::atomic::Ordering::SeqCst);
        println!("Temperatura monitorata: {}°C", temp);
    });
    
    
    
}