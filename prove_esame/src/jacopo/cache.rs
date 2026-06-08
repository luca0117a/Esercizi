use std::io::SeekFrom::Current;
use std::thread::{self, JoinHandle};
use std::time::Instant;
use std::{collections::HashMap, time::Duration};

pub trait ConcurrentCache {
    fn new(dur : Duration) -> Self where Self: Sized;
    fn insert(&self,k: &str, v: &str); // &self perchè non vogliamo che la chiamata della funzione sia bloccante per altri thread che vogliono
    // accedere. Si gestirà l'accesso esclusivo successivamente , quando si definirà la struct che implementerà il tratto.
    fn get(&self,k:&str) -> Option<Arc<String>>; // Si gestirà la validità dell'item in modo specifico successivamente, per questo dichiariamo
    // di ritornare un option
    // Uso L'unica possibilità che ho per condividere il valore, senza passare il riferimento è facendo una deep clone, che risulterebbe pesante,
    // e non potrebbe neanche muovere il valore restituito.
    // per cui wrappo la string in un Arc, così da resituire la lettura a tutti i thread che provano a leggere
}
use std::sync::{Arc, Condvar, Mutex};
struct CacheSharedData{
    cache: HashMap<String, (Arc<String>, Instant)>,
    is_terminated: bool,
}

impl CacheSharedData{
    pub fn new() -> Self{
        CacheSharedData {
            is_terminated: false,
            cache: HashMap::new(),
        }
}
}

struct ConcurrentCacheImpl{
    state_shared : Arc<Mutex<CacheSharedData>>,
    dur : Duration,
    jhandle: Option<JoinHandle<()>>,
}

impl ConcurrentCache for ConcurrentCacheImpl{
    fn new(dur : Duration) -> Self where Self:Sized{
        // Istanziare la cache
        let cache = Arc::new(Mutex::new(CacheSharedData::new()));
        let cache_clone = Arc::clone(&cache);
        // istanziare il timestamp
        let dur = dur.clone();
        // spawnare il thread
        
        
        ConcurrentCacheImpl{
            state_shared: cache_clone,
            dur: dur,
            jhandle: Some(thread::spawn(move || {

            })) 
        }

    }
    
    fn insert(&self,k: &str, v: &str) {
        todo!()
    }
    
    fn get(&self,k:&str) -> Option<Arc<String>> {
        todo!()
    }
}

