# ConcurrentCache
Il tratto
ConcurrentCache
definisce l'interfaccia di una cache thread-safe con scadenza automatica delle voci.
## Descrizione
Una cache è un archivio di dati che consente di recuperare rapidamente le informazioni che sono stateinserite in precedenza.
Ogni dato è identificato da una chiave univoca e ha un tempo di validità (calcolato dal momentodell'inserimento) corrispondente al valore definito all'atto della creazione della cache.
Il dato viene inserito nella cache specifi cando una chiave ed il relativo valore (entrambi di tipo stringa).
La chiave viene in seguito utilizzata per recuperare il valore associato.
Se il valore associato alla chiave è scaduto, la cache si comporta come se la chiave non esistesse.
Si provveda a defi nire la
struct ConcurrentCacheImpl
che implementa tale tratto, garantendo la correttezza delfunzionamento in presenza di richieste concorrenti da parte di più thread e garantendo la corretta gestionedelle risorse.

## Requisiti
Comportamento thread-safe di tutti i metodi
Eliminazione automatica delle voci scadute
Corretto rilascio delle risorse quando la cache viene distrutta

## Sicurezza rispetto alla concorrenza
L'implementazione deve essere
thread-safe
. Ciò signifi ca che più thread devono poter accedere e modifi carela cache contemporaneamente senza causare corse critiche o dare originea comportamenti non defi niti.

## Eliminazione automatica delle voci scadute
L'implementazione deve considerare scadute le voci che sono state inserite nella cache dopo la durataindicata in fase di costruzione della cache stessa e, in questo caso, comportarsi come se la voce richiestafosse assente.
Le voci scadute devono essere rimosse automaticamente dalla cache, indipendentemente dal fatto chevengano richieste o meno.

## Corretto rilascio delle risorse quando la cache vienedistrutta
L'implementazione deve procedere al corretto rilascio delle proprie risorse quando la cache viene distrutta,evitando di introdurre attese prolungate legate alla scadenza delle voci.