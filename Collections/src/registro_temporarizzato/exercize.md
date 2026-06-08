## Livello 2: Il Registro Temporizzato (TTL Cache)
Il tuo obiettivo:
Implementa una struttura dati generica chiamata TimedRegistry<K, V>. Questa struttura memorizza coppie chiave-valore, ma ogni coppia ha un tempo di vita limitato (Time-To-Live, TTL). Passato quel tempo, il dato è considerato "scaduto" e non deve più essere accessibile, inserito o contato.

Per farlo dovrai:

Gestire i generici K (Chiave) e V (Valore). Ricorda che per usare K come chiave di una HashMap, devi specificare nel blocco where che K implementa Eq e Hash.

Creare una struct di supporto RegistryEntry<V> che salvi il valore e l'istante esatto (Instant) in cui scadrà.

Implementare un metodo di pulizia (prune) che elimini tutti gli elementi scaduti dalla mappa in un colpo solo.

💡 Il Trucco Teorico per l'Esame: HashMap::retain
In molti linguaggi, per pulire una mappa cicli sulle chiavi e chiami remove(). In Rust questo non si può fare direttamente con un normale ciclo for perché manderesti in crisi i puntatori (staresti modificando la mappa mentre la leggi).

La via corretta (e super elegante per l'esame) è usare il metodo retain:

Rust
```
mappa.retain(|chiave, voce| {
    // Restituisci 'true' per tenere l'elemento, 'false' per eliminarlo
    voce.scadenza > Instant::now()
});
``` 
