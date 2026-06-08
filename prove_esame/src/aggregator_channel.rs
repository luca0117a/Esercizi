
//? 2025-07-03 Aggregatore di misure

//? Un sistema di monitoraggio all'interno di uno stabilimento industriale raccoglie misure di temperatura da più sensori.
//? Le misure vengono raccolte in modo asincrono, sono automaticamente etichettate con l'istante temporale in cui sono comunicate 
//? e possono essere inviate da più thread contemporaneamente. Compito del sistema è quello di aggregare le misure ricevute,
//? calcolando la temperatura media e il numero di misurazioni ricevute da ciascun sensore, operando un campionamento ad intervalli regolari
//? indicati dal parametro passato alla funzione di costruzione. In tale periodo, un sensore può inviare più misure,
//? che devono essere tutte considerate nel calcolo della media. 
//?Un thread interno alla struttura si occupa di calcolare la media delle temperature per ciascun sensore,
//? aggiornandola secondo il periodo di campionamento indicato. All'atto della distruzione della struttura,
//? il thread interno deve essere terminato in modo sicuro. Per implementare tale sistema, 
//?si richiede di realizzare la struct Aggregator che offre i seguenti metodi thread-safe

//* */ use std::time::Instant
//* */ pub struct Aggregator { .. }
//* */ pub struct Average { pub sensor_id: usize, pub reference_time: Instant, //indica l'istante temporale in cui è stata calcolata la media pub average_temperature: f64, }
//*/ impl Aggregator { pub fn new(sample_time_millis: u64) -> Self { // implementazione del costruttore todo!() } 

use::std::time::Instant;
use std::sync::{mpsc,Mutex,RwLock,Arc};
use std::thread;

struct Measurement {
    sensor_id: usize, // può non servire
    timnestamp: Instant,
    measure: f64,
}

#[derive(Debug, Clone)]
pub struct Average {
    pub sensor_id: usize,
    pub reference_time: Instant,
    pub average_temperature: f64,
}

pub struct Aggregator {
    // Il Sender è dentro Mutex+Option per poter essere rimosso (drop) 
    // esplicitamente durante la distruzione della struct principale.
    tx: Mutex<Option<mpsc::Sender<Measurement>>>,
    
    // Contenitore protetto dove il thread memorizza le ultime medie pronte
    averages: Arc<Mutex<Vec<Average>>>,
    
    // Handle del thread interno per effettuarne il join sicuro
    handle: Option<thread::JoinHandle<()>>,
}

impl Aggregator {
    pub fn new(sample_time_millis: u64) -> Self {
        let (tx, rx) = mpsc::channel::<Measurement>();
        let averages = Arc::new(Mutex::new(Vec::new()));
        let averages_clone = Arc::clone(&averages);

        let handle = thread::spawn(move || {
            loop {
                // Il thread attende regolarmente per la durata del periodo di campionamento
                thread::sleep(Duration::from_millis(sample_time_millis));

                let mut map: HashMap<usize, (f64, usize)> = HashMap::new(); // sensor_id -> (somma_temp, conteggio)
                let mut channel_closed = false;

                // Svuota completamente il canale raccogliendo tutte le misure arrivate nel periodo
                loop {
                    match rx.try_recv() {
                        Ok(msg) => {
                            let entry = map.entry(msg.sensor_id).or_insert((0.0, 0));
                            entry.0 += msg.temperature;
                            entry.1 += 1;
                        }
                        Err(mpsc::TryRecvError::Empty) => {
                            // Canale momentaneamente vuoto, procediamo al calcolo
                            break;
                        }
                        Err(mpsc::TryRecvError::Disconnected) => {
                            // L'Aggregator è in fase di drop, non arriveranno più messaggi
                            channel_closed = true;
                            break;
                        }
                    }
                }

                // Calcolo della media solo per i sensori che hanno inviato almeno una misura
                let now = Instant::now();
                let new_averages: Vec<Average> = map
                    .into_iter()
                    .map(|(sensor_id, (sum, count))| Average {
                        sensor_id,
                        reference_time: now,
                        average_temperature: sum / (count as f64),
                    })
                    .collect();

                // Sovrascrive la bacheca delle medie con i nuovi dati freschi
                {
                    let mut lock = averages_clone.lock().unwrap();
                    *lock = new_averages;
                }

                // Se l'aggregatore è stato distrutto, usciamo dal loop in modo sicuro
                if channel_closed {
                    break;
                }
            }
        });

        Self {
            tx: Mutex::new(Some(tx)),
            averages,
            handle: Some(handle),
        }
    }

pub fn add_measure(&self, sensor_id: usize, temperature: f64) {
        let tx_lock = self.tx.lock().unwrap();
        if let Some(ref tx) = *tx_lock {
            let msg = Measurement {
                sensor_id,
                timestamp: Instant::now(),
                temperature,
            };
            // Se l'invio fallisce (es. thread interno già chiuso), ignoriamo l'errore senza panico
            let _ = tx.send(msg);
        }
    }

    pub fn get_averages(&self) -> Vec<Average> {
        let lock = self.averages.lock().unwrap();
        // Restituisce una copia locale del vettore delle medie correnti
        lock.clone()
    }
}

// Gestione della terminazione sicura (Graceful Shutdown)
impl Drop for Aggregator {
    fn drop(&mut self) {
        // 1. Rimuoviamo il Sender dall'Option e lo distruggiamo.
        // Questo chiude il canale e notifica il thread interno (rx.try_recv() darà Disconnected)
        let _ = self.tx.lock().unwrap().take();

        // 2. Attendiamo che il thread finisca di elaborare gli ultimi messaggi residui
        if let Some(handle) = self.handle.take() {
            let _ = handle.join();
        }
    }
}

fn main(){


}