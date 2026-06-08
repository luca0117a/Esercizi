use std::{collections::HashMap, mem::transmute, sync::{Arc, Condvar, Mutex}, thread::{self, JoinHandle}, time::{Duration, Instant}};


pub struct AggregatorState{
    raw_measures: HashMap<usize, (Vec<f64>, Instant)>, // qui i thread legati ai sensori aggiungono le misurazioni
    last_computed_avg: Vec<Average>,
    is_terminated: bool,
}

pub struct Aggregator{
    state: Arc<Mutex<AggregatorState>>,
    cvar: Arc<Condvar>,
    sample_duration: Duration,
    jhandle: Option<JoinHandle<()>>,

}

pub struct Average {
    pub sensor_id:usize,
    pub reference_time : Instant, //indica l'istante temporale in cui è stata calcolata la media
    pub average_temperature : f64,
}

impl Aggregator{
    pub fn new(sample_time_millis: u64) -> Self{
        // implementazione del costruttore
        // conversione della durata
        let dur = Duration::from_millis(sample_time_millis); // Duration implementa già Clone

        //inizializzo stato interno
        let state= Arc::new(
            Mutex::new(
                AggregatorState{
                    is_terminated:false,
                    raw_measures:HashMap::new(),
                    last_computed_avg: Vec::new(),
                }
            )
        );
        // inizializzo condvar
        let cvar = Arc::new(Condvar::new());

        // preparazione dei clone
        let state_clone = Arc::clone(&state);
        let cvar_clone= Arc::clone(&cvar);

        // thread Spawn
        let jh = thread::spawn(move || {
            //acquisisco lock
            let mut state_lock= state_clone.lock().unwrap();
            
            loop {
                let timeout;
                (state_lock, timeout) = cvar_clone.wait_timeout(state_lock, dur).unwrap();

                if state_lock.is_terminated{
                    break;
                }

                if timeout.timed_out(){
                    // Svuoto le misure
                    let measure_to_process = std::mem::take(&mut state_lock.raw_measures);

                    let mut new_averages = Vec::new();

                    let calculation_time = Instant::now();

                    for (sensor_id, measures) in measure_to_process{
                        if !measures.0.is_empty() {
                            let count = measures.0.len() as f64;

                            // let sum : f64 = measures.0.iter().map(|(temp, _timestamp)| temp).sum();
                        }
                    }
                }
            }
            todo!()
        });

        // Aggregator {
        //     state,
        //     cvar,
        //     sample_duration,
        //     jh: Some(jh), // Salviamo l'handle del thread per poter fare il join nel Drop
        // }
    }

    pub fn add_measure(&self, sensor_id: usize, temperature: f64 ) {
        // aggiunge una misura di temperatura per il sensore con id `sensor_id`
        // e temperatura `temperature`. Le misure sono automaticamente etichettate
        // con l'istante temporale in cui sono comunicate.
        todo!()
    } 

    pub fn get_average(&self)-> Vec<Average>{
        // restituisce un vettore che riporta la temperatura media di ciascun sensore,
        // calcolata durante l'ultimo periodo di campionamento.
        // Sono presenti solo i sensori che hanno inviato almeno una misura.
        todo!()
    }
}