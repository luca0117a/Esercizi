use std::collections::BTreeMap;


struct JoinerState {
    // "restituisce una mappa che contiene N elementi"
    map: BTreeMap<i32, f64>, 
    
    // "fino a che gli altri N-1 thread hanno inviato le loro misurazioni"
    arrived: usize,          
    
    // "facendo attenzione a non mescolare nuovi conferimenti con quelli della tornata precedente"
    generation: usize,       
}