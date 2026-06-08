## Esercizio 1: Il Sistema di Notifiche (Single-Thread, Shared State)
### Obiettivo: Pratica con Rc, RefCell e Weak.

In un'applicazione grafica a thread singolo, hai una struct App che possiede diversi Component. Ogni Component deve poter accedere a un oggetto condiviso Settings per leggere e modificare la lingua dell'interfaccia.

Requisiti:

La struct Settings contiene una String chiamata language.

Più Component devono poter possedere un riferimento agli stessi Settings.

Ogni Component deve poter modificare la lingua (mutabilità interna).

Bonus: I Settings devono avere un riferimento (opzionale) alla App principale, ma senza creare un reference cycle (che causerebbe memory leak).

> Domanda di design:

Quale combinazione useresti per permettere a più componenti di modificare Settings in un ambiente single-threaded?

Come eviteresti il ciclo di riferimenti tra Settings e App?