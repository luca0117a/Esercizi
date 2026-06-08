use std::{ sync::Condvar, time::{Duration, Instant}};
use std::sync::{Mutex};

//tipo richiesto da consegna
type TokenAcquirer = dyn Fn() -> Result<(String, Instant), String> + Sync;

// stato interno
enum TokenState{
    Empty,
    Pending,
    Valid{token: String, expiration:  Instant}
}

// Manager
struct TokenManager{
    state: Mutex<TokenState>,
    acquire_token: Box<TokenAcquirer>,
    cvar: Condvar
}

impl TokenManager {
    // pub fn new(acquire_token: Box<TokenAcquirer> ) -> Self
    pub fn new(acquire_token: Box<TokenAcquirer>)-> Self{
        Self { state: Mutex::new(TokenState::Empty), acquire_token, cvar: Condvar::new() } // lazy inizialization
    }

    // Se lo stato è Empty, passa allo stato Pending e invoca la funzione per acquisire il token; se questa ritorna un risultato valido,
    // memorizza il token e la sua scadenza, porta lo stato a Valid e restituisce copia del token stesso;
    //  se, invece, questa restituisce un errore, pone lo stato a Empty e restituisce l'errore ricevuto.
    // Se lo stato è Pending, attende senza consumare cicli di CPU che questo passi ad un altro valore, dopodiché si comporta di conseguenza.
    // Se lo stato è Valid e il token non risulta ancora scaduto, ne restituisce una copia; altrimenti pone lo stato ad Pending e inizia una richiesta di acquisizione, come indicato sopra.
    pub fn get_token(&self) -> Result<String, String> {
        // prendo il lock
        let mut lock_state = self.state.lock().unwrap();
        loop {
            match &*lock_state {
                // Se valid && token non scaduto --> restituisce una copia , altirmenti pending
                TokenState::Valid { token, expiration } => {
                    if  Instant::now() < *expiration {
                        return Ok(token.clone());
                    }
                    // torno allo stato di pending
                    *lock_state = TokenState::Pending;
                    break;
                }
                // se empty --> pending
                TokenState::Empty => {
                    *lock_state = TokenState::Pending;
                    break;
                },
                // se Pending --> aspetto
                TokenState::Pending => { 
                    lock_state = self.cvar.wait_while(lock_state, |l | matches!(l, TokenState::Pending)).unwrap();
                    continue;
                },
                    
            }

        }
        // seguono il resto delle operazioni 
        drop(lock_state);

        // lancio procedura
        let result = (self.acquire_token)();

        // acquisisco lock nuovamente
        let mut new_lock_state = self.state.lock().unwrap();

        match result {
            Ok((token, expiration)) => {
                // memorizzo il token 
                *new_lock_state = TokenState::Valid { token: token.clone(), expiration: expiration };
                // notifico tutti i thread
                self.cvar.notify_all();
                // ritorno il token
                return Ok(token);

            }
            Err(err) => {
                *new_lock_state = TokenState::Empty;
                self.cvar.notify_all();
                return Err(err);
            } 
        }



        
    }
    
    
    pub fn try_get_token(&self) -> Option<String> {
        // Se lo stato è Valid e il token non è scaduto, restituisce una copia del token opportunamente incapsulata in un oggetto di tipo Option. 
        // In tutti gli altri casi restituisce None.
        
        // ascquisisco lock
        let state_lock = self.state.lock().unwrap();

        // verifico i match cases
        match &*state_lock {
            TokenState::Valid { token, expiration } => { 
                if *expiration > Instant::now() {
                    return Some(token.clone());
                }else{
                    return  None;
                }
            },
            _ => {return None;}
        }
    }

}