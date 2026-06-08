## Livello 1: Il Gestore di Configurazione (Single-Thread)
Il Contesto:
Immagina di dover definire l'interfaccia per un componente che salva le configurazioni di un programma (es. risoluzione = "1920x1080"). L'ambiente è single-thread, quindi non dobbiamo preoccuparci della concorrenza.

I Requisiti della Consegna:

Il tratto deve chiamarsi ConfigStore.

Deve esserci un metodo per inserire o aggiornare una configurazione usando una chiave e un valore (entrambi testuali). Questo metodo modifica lo stato interno della struct che lo implementerà.

Deve esserci un metodo per leggere il valore di una chiave. Se la chiave non esiste, il metodo deve segnalarlo esplicitamente a chi lo chiama.

Deve esserci un metodo che cancella una chiave e, se esisteva, ti restituisce il valore che è appena stato rimosso.

I tuoi vincoli di design:

Ragiona su quando usare &self o &mut self (siamo in single-thread!).

Scegli i tipi di input e di output più efficienti e sicuri (es. &str, String, Option).

## Livello 2: Il Registro Log dei Thread (Multi-Thread)
Adesso che abbiamo sistemato il single-thread, applichiamo i concetti al mondo concorrente.

I Requisiti della Consegna (Livello 2):

Il tratto deve chiamarsi ThreadLogger.

Deve avere un metodo log che accetta il testo del messaggio (message: &str). Questo metodo aggiunge il messaggio in un registro. Più thread devono poter chiamare log contemporaneamente.

Deve avere un metodo get_logs che restituisce tutti i log accumulati fino a quel momento sotto forma di un vettore di stringhe (Vec<String>). Anche questo metodo deve poter essere invocato da più thread contemporaneamente.

## Livello 3: Il Pulitore Temporizzato (Verso l'Esame!)
Mettiamo l'ultimo tassello: il Tempo e il Ciclo di Vita.

Il Contesto:
Vogliamo creare un sistema di pulizia automatica. Quando creiamo questo componente, dobbiamo dirgli ogni quanto tempo deve fare un controllo (es. ogni 5 secondi). Inoltre, il sistema deve gestire un thread in background che si attiva da solo.

I Requisiti della Consegna:

Il tratto deve chiamarsi TimedCleaner.

Deve definire un costruttore statico chiamato new che accetta una durata (Duration) e restituisce l'oggetto stesso (Self).

Deve avere il vincolo where Self: Sized sul costruttore (necessario in Rust quando un tratto restituisce Self da un metodo statico).

Deve avere un metodo clean_now(&self) per forzare una pulizia manuale in modo concorrente.