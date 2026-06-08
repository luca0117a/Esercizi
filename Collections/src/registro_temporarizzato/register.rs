
use std::{collections::HashMap, hash::Hash, time::{Duration, Instant}};

struct RegistryEntry<V>{ // Struct di supporto , associo valore a scadenza
    value: V,
    expires_at: Instant
}
pub struct TimedRegistry<K,V>{
    store: HashMap<K,RegistryEntry<V>>,
}

impl <K,V> TimedRegistry<K,V> 
where K: Eq + Hash
{
    pub fn new() -> Self{
        TimedRegistry { store: HashMap::new() }
    }

    pub fn insert(&mut self, k: K, v: V, ttl:Duration ){ // inserisce la coppia con una durata di vita
        self.store.insert(k, RegistryEntry{value: v, expires_at: (Instant::now() + ttl) });

    }

    pub fn get(&self, k : &K) -> Option<&V> {
        if let Some(entry) = self.store.get(&k) { // verifico validità temporale
            if entry.expires_at > Instant::now(){
                return Some(&entry.value);  // restituisco riferimento 
            }
        }
        None
    }

    pub fn prune(&mut self) -> usize {
        let first_len = self.store.len(); // num di elementi prima del prune

        let now = Instant::now();
        self.store.retain(|_k, v| {v.expires_at > now});
        first_len - self.store.len()
    }

    pub fn valid_count(&self) -> usize {
        let now = Instant::now();
        self.store.iter() // iteratore immutabile
        .filter(|(_k, v)| v.expires_at > now)
        .count()
    }
}   