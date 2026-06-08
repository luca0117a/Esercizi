## Il Limitatore di Frequenza Concorrente

La struct ExecutionLimiter permette di regolamentare la frequenza di esecuzione di funzioni generiche all'interno di una finestra temporale mobile. Essa offre due metodi:
```
new(max_slots: usize, window: Duration) -> Self
    crea un nuovo ExecutionLimiter impostando il numero massimo 
    di esecuzioni consentite (max_slots) nell'intervallo di tempo specificato (window).
```
```
run<F, R>(&self, f: F) -> R where F: FnOnce() -> R
    esegue la funzione f e ne restituisce il risultato di tipo R. 
    Se il numero di esecuzioni avviate nell'ultimo intervallo pari a window ha raggiunto max_slots,
    il thread chiamante si blocca finché lo   scorrere del tempo non libera uno slot permettendone l'esecuzione.
```

ExecutionLimiter è thread-safe e può essere utilizzato da più thread contemporaneamente. L'invocazione di funzioni lente non deve impedire ad altri thread di interagire con la struttura dati (il lock deve essere rilasciato prima di eseguire f). I thread bloccati devono essere risvegliati non appena si rende disponibile uno slot. Si implementi questa struct in linguaggio Rust.
Un esempio pratico è limitare le richieste a un'API esterna: "massimo 3 esecuzioni ogni 5 secondi". Se un thread tenta di avviare una funzione quando il limite è già stato raggiunto, deve essere sospeso (messo in attesa) finché il tempo non avanza e almeno una delle esecuzioni passate esce dalla finestra temporale, liberando così un posto.