//? Un impianto industriale ha un sensore di pressione e una valvola di sicurezza.
//? Dobbiamo creare una struttura Impianto condivisa.
//? Il Thread Sensore incrementa la pressione di 20 unità ogni mezzo secondo. Quando la pressione raggiunge o supera 100, invia una notifica.
//? Il Thread Valvola deve attendere senza consumare CPU che la pressione arrivi ad almeno 100. Appena riceve la notifica, azzera la pressione (ritorna a 0) e stampa un messaggio di allarme.

use std::sync::{Arc, Condvar, Mutex};
use std::thread;
use std::time::Duration;

struct Impianto {
    pressione: Mutex<u32>,
    cvar : Condvar // quando si lavora con variabili globali devi inserire la variabile di stato condvar nella struct, come un flag 
}

impl Impianto {
    fn new () -> Self{
        Self{
            pressione: Mutex::new(0),
            cvar: Condvar::new()
        }
    }
}

fn main () {

    // inizializziamo l'impianto 
    let impianto = Arc::new(Impianto{
        pressione: Mutex::new(0),
        cvar: Condvar::new()
    });

    //Oppure
    // let impianto_alt = Arc::new(Impianto::new());

    // THREAD VALVOLA
    let impianto_valvola = Arc::clone(&impianto);
    let handle_valvola = thread::spawn(move || {
        println!("[Valvola] in attesa di segnale ...");

        // Prendo possesso del lock
        let mut pressione = impianto_valvola.pressione.lock().unwrap();

        // quando si lavora con le condvar, si rischiano risvegli spuri, per questo non usiamo un if ma un while
        while *pressione < 100 { // è importante riassegnare il valore alla stessa variabile perchè viene mossa quando si usa la condvar
            println!(" La pressione è sotto la criticità ... mi metto a dormire ");

            // dovrei usare la condvar per svegliarmi
            pressione = impianto_valvola.cvar.wait(pressione).unwrap(); // il wait di condvare, vuole passato come argomento un Mutex Guard, esattamente la pressione nel nostro caso
            
        }

        // Se esco dal ciclo la pressione è arriata sopra 100
        print!("[Valvola] , Mi accendo e riduco la pressione ...");
        *pressione = 0;
        println!("[Valvola], Ho ridotto la pressione fino a {}", *pressione);
    });

    // THREAD SENSORE
    let impianto_sensore = Arc::clone(&impianto);
    let handle_sensore = thread::spawn(move || {
        println!("[Sensore] monitoro il valore della presione ... ");
        // let mut p = impianto_sensore.pressione.lock().unwrap(); //! Errore. Acquisisci il lock dentro al for così da rilasciarlo una volta fuori
        for _ in 0..6{ // ogni mezzo secondo si aumenta la pressione di 20 fino ad arrivare a 100, una volta arrivato a 100 comunica alla valvola
            { //! questo blocco safe mi aiuta a gestire lo scope di p, che viene rilasciato subilto dopo averlo incrementato
                let mut p = impianto_sensore.pressione.lock().unwrap();
                thread::sleep(Duration::from_millis(500));
                println!("[Sensore] il valore della pressione è {}", *p);
                *p = *p + 20; 
                println!("[Sensore] Aumento valore pressione a : {}", *p);
                
                if *p >100{
                    println!("[Sensore] allarmo la ventola");
                    impianto_sensore.cvar.notify_one();
                }
            }
        }
        
    });

    handle_valvola.join().unwrap();
    handle_sensore.join().unwrap();
    println!("[Main] Sistema terminato in sicurezza con pressione a : {} .", impianto.pressione.lock().unwrap() );
}