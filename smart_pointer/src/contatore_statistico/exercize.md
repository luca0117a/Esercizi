## Esercizio 2: Il Contatore Statistico (Multi-Thread, Mutabilità Semplice)
### Obiettivo: Pratica con Arc e Mutex vs Cell.

Vuoi monitorare il numero di richieste processate da un server multi-thread. Hai una struct Metrics condivisa tra 10 thread.

Requisiti:

Metrics ha un campo total_requests: u64.

Ogni thread deve poter incrementare questo contatore.

Alla fine del lavoro, il thread principale deve stampare il totale.

Variante didattica:

Se dovessi gestire un semplice bool chiamato is_ready dentro una struct che non esce mai dal thread principale (single-thread), useresti un Mutex o basterebbe un Cell<bool>? Perché?

Implementa la versione multi-thread usando gli smart pointer corretti per condividere e modificare il contatore u64.