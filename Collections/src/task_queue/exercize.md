## Livello 1: La Coda di Task con Priorità Invertita

I BinaryHeap di Rust sono nativamente dei max-heap (estraggono prima l'elemento con il valore più grande). Negli esami (scheduler, executor temporizzati), serve quasi sempre un min-heap (eseguire prima il task con la scadenza più vicina o con la priorità numerica più bassa, es. Priorità 1 prima di Priorità 10).

In più, dobbiamo memorizzare delle funzioni generiche che l'utente ci passerà a runtime.

Il tuo obiettivo:
Implementa una struct TaskQueue che incapsula un BinaryHeap. La coda deve accettare dei task composti da una closure da eseguire e da un livello di priorità (usize). La coda deve restituire per primi i task con la priorità numerica più bassa.

Per farlo dovrai:

Definire una struct di supporto (es. PriotizedTask) che contenga la closure e la priorità.

Implementare manualmente i trait Eq, PartialEq, Ord e PartialOrd per questa struct di supporto in modo da invertire l'ordinamento standard.

Implementare il metodo push usando i generics per accettare qualsiasi closure che implementi FnOnce() + Send + 'static'
