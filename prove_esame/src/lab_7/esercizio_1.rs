// In un sistema concorrente è spesso utile far incontrare due thread che giocano ruoli differenti 
// per scambiarsi informazioni di natura diversa. 
// Si realizzi una primitiva di sincronizzazione `AsymmetricRendezvous<Req: Send, Resp: Send>`
// che modella una singola transazione richiesta/risposta tra un thread "cliente" e un thread "servitore", 
// scambiando dati di tipo diverso nelle due direzioni.


pub fn make_rendezvous<Req: Send, Resp: Send>() -> (ClientEnd<Req, Resp>, ServerEnd<Req, Resp>){

}