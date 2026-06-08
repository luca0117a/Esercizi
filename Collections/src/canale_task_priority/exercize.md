## Livello 3: Il Canale di Task a Priorità (Blocking Priority Queue)
Il tuo obiettivo:
Implementa una struttura dati thread-safe chiamata PriorityChannel. Questa struttura permette a più thread di inserire task concorrentemente (push) e a più thread lavoratori di prelevare task (pop_wait).

Se un thread lavoratore chiama pop_wait e la coda è vuota, il thread deve addormentarsi sulla Condvar. Non appena un altro thread inserisce un task, il thread lavoratore deve svegliarsi, prelevare il task con la priorità più alta (valore numerico minore) e restituirlo.

Per farlo dovrai:

Proteggere il BinaryHeap con un Mutex.

Usare una Condvar per coordinare l'attesa e il risveglio dei thread.

Implementare i metodi usando &self (riferimento immutabile). La presenza del Mutex interno ti garantirà la mutabilità interna necessaria.

💡 Il Trucco Teorico per l'Esame: Il ciclo while per la Condvar
Questo è l'errore più comune nei compiti d'esame. Quando un thread si sveglia da una Condvar, non devi mai usare un if per controllare se la coda ha elementi, ma devi sempre usare un ciclo while.

```
// ❌ ERRORE (Soggetto a risvegli spuri o corse critiche se ci sono più lavoratori)
if la_coda.is_empty() {
    guardia = cvar.wait(guardia).unwrap();
}

// =========================================================================

//  CORRETTO (Garantisce che la condizione sia vera dopo il risveglio)
while la_coda.is_empty() {
    guardia = cvar.wait(guardia).unwrap();
}
```