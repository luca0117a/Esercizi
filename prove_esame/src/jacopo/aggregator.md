# Aggregatore di misure
Un sistema di monitoraggio all
'
interno di uno stabilimento industriale raccoglie misure di temperatura da piùsensori.
Le misure vengono raccolte in modo asincrono,
sono automaticamente etichettate conl
'
istante
temporale in cui sono comunicate e possono essere inviate da più threadcontemporaneamente.
Compito del sistema è quello di aggregare le misure ricevute,
calcolando latemperatura media e il numero di misurazioni
ricevute da ciascun sensore,
operando un campionamento adintervalli regolari indicati dal parametro passato alla
funzione di costruzione.
In tale periodo,
un sensore puòinviare più misure,
che devono essere tutte considerate nel calcolo della media.
Un thread interno allastruttura si occupa di calcolare la media delle temperature per ciascun sensore,
aggiornandola
secondo ilperiodo di campionamento indicato.
All
'
atto della distruzione della struttura,
il thread interno deve essereterminato in modo sicuro.
Per implementare tale sistema,
si richiede di realizzare la struct
Aggregator
cheoff re i seguenti metodi thread-safe
:

`kk