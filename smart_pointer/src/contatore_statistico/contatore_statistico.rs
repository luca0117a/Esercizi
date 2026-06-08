//multithread

use std::{ sync::{Arc,Mutex}};
use std::thread;
struct Metrics{
    total_requests: Mutex<u64>,
}

impl Metrics{
    pub fn new() -> Self{
        Self { total_requests: Mutex::new(0) }
    }
}


fn main() {
    let metrics = Arc::new(Metrics::new());
    let mut handles = Vec::new();

    for _ in 0..10 {
        let metrics_clone = Arc::clone(&metrics);

        handles.push(
            thread::spawn(move || {
                let mut lock =metrics_clone.total_requests.lock().unwrap();
                *lock+= 1;
            })
        );
    }

    for h in handles{
        let _ = h.join();
    } 
    println!("Final sum {}", metrics.total_requests.lock().unwrap());
}