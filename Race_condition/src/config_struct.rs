use std::ops::Add;
use::std::thread;
use::std::sync::{Arc,Mutex};

struct Config {
    server_name: String,
    port: u16,
}

fn main() {
    let config = Arc::new(Mutex::new(Config{
        server_name : String::from("Rust server"),
        port : 880
    }));

    let mut handles = Vec::new();
    for i in 0..2{
        let config_clone = Arc::clone(&config);
        let handle = thread::spawn(move || {
            println!("[Thread N {}] modifico la config...", i);
            let mut  mut_conf = config_clone.lock().unwrap();
            mut_conf.port += 2;
            mut_conf.server_name.push_str("Aggiunta ");
            println!("[Thread N {}] nuova config: Server name : {} Porta : {}", i, mut_conf.server_name, mut_conf.port );
        });
        handles.push(handle);
    }

    for h in handles{
        h.join().unwrap();
    }
}