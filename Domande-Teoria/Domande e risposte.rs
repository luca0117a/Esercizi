//? DOMANDA
//? Si descriva il sistema di ownership di Rust, spiegando le regole fondamentali.
//? Si illustri poi la differenza tra move e copy semantics, fornendo un esempio in codice per ciascuna.

//! RISPOSTA
//! In `rust, ogni valore è posseduto (per questo si dice ownership), da una sola variabile, che ne controlla anche l'eventuale rilascio.
//! In questo conseto si definiscnono i concetti di Move e Copy. Nello specifico, il tratto Move, definisce la proprietà di una variabile
//! di essere "mossa" da uno scope ad un altro, significa che il possesso di quest´ultima, compresa la responsabilità del rilascio,
//! vengono affidate allo scope di destinatione. Ad esempio una funzione a cui viene poassato come parametrro una variabile che implementa il tratto 
//! Move, prenerà il possesso di tale variabile, e ne rilascerà il possesso non appena uscirà dal suo scope. Ne consegue che il valore non è più 
//! visibile al di fuori dello scope di appartenenza.
//! Il tratto Copy, invece, permette di, a fronte di un valore passato come paramentro ad una funzione per esempio, poter usufruire del valore in lettura.
//! Questo è possibile perchè il valore non viene mosso, ma ne viene fatta una copia per effettuarne eventuali modifiche, mentre rimane disponibile il suo valore originario in lettura 
//! Esempio:  
//! let string1 = "string":
//! let string2 = string2; --> qui il valore viene mosso
//! 
//! let num :i32 = 5;
//! let num2 :i32 = num; --> qui la variabile 'num' è ancora accessibile in lettura.

// -------------------------------------------------------------------

//? su fornisca il meccanismo di gestione degli errori fornito dal linguaggio rust, differenziando tra quelli recuperabilie quelli non recuperabili  

//! In rust, la gestione degli errori differisce dalla quella che è definita come gestione delle eccezioni di alti linguaggi,
//! che prevede spesso luso di try e catch o simili per definire regole fisse e modalità di gestire alcune casistiche.
//! Nel dettaglio, vengono chiamati Failure, e si distinguono in Recuperabvili e non recuperabili.
//! Le failure recuperabili, come suggerisce il nome, non compromettono lo stato del sistema, Le Failure non recuperabili invece, causando unalterazione imprevedibile del 
//! programma , necessitano di essere gestite mediante la macro panic! , che permette, al thread lanciante, di contrarre lo stack, e rilasciare tutte le risorse
//! che implementano il tratto Drop, con il metodo drop(). 
//! Un´ ulteriore differenza sussiste nell´uso di enum come Option e Result, tipi algebrici che permettono di gestire i ritorni di operazioni.
//! Inoltre, trova utilità l´operatore di propagazione di errore '?', utilizzabile dentro funzioni che restituiscono Result o Option,
//!  e permette di gestire quei casi in cui il ritorno può essere un Err
//! esempio: let operazione = funzione (parametro)?; --> se dovesse fallire lérrore ritornerebbe qui 

// -------------------------------------------------------------------

//? si mostri un esempio dell'uso dell´operatore ? scrivendo una funzione (completa) che deve cercare una stringa (my_string) 
//? e deve restituire il suo offset in un file , se presente.
// devi usare qusta funzione:

use std::fs::File;
use std::io::{Read, Error, ErrorKind};

fn read_file(path: &str) -> Result<String, std::io::Error> {
    let mut file = File::open(path)?; //introduca la possibiltà che torni err
    let mut content = String::new();
    file.read_to_string(&mut content);
    OK(content) // se arrivo qui restituisco OK
}

fn find_string_offset(path: &str, string: &str) -> Result < usize, Error> {
    let content = read_file(path)?;
    let offset :usize = content.find(my_string).ok_or_else(|| Error::new(ErrorKind::Notfound,"Stringa non trovata"))?;
    Ok(offset);
}

//? si descrivano eventuali vantaggi e svantaggi rispetto ad altri linguaggi di programmazione in termini di organizzazione del codice e prestazioni
//! vantaggi : risulta più leggero gestire gli errori, l´allocazione di un enum è migliore rispetto alla exception context di altri linguaggi 
//! Svantaggi : è più verboso , ed è difficile gestire l'incapsulamento di tutti i tipi di errore

//? Compila?
fn get_prefix(s: &str, len :usize) -> &str {
    &s[..len]
}
//! si , compila correttamente. Il motivo è che i lifetime sono elisi correttamente

//? data la struct 
struct Container <´a> {
    data : &´a str,
}
//? il metodo get necessita di specificare il tempo di vita del valore ritornato? 
impl <´a> Container <´a> {
    fn get(&self) -> &str{
        self.data
    }
}

//! No , nel metodo get non è necessario specificare alcun lifetime,
//! il motivo risiede nel fatto che get() è un metodo di classe implementato per Container.
//! avendo come parametro di input &self, il suo lifetime verrà in automatico assegnato a tutti i parametri in output.

//? Compila?
fn make_closure(s: &str) -> impl Fn() -> &str {
    move || s
}

//! Non compila perchè deve essere esplicitata il lifetime di s,
//! perchè deve essere passata alla Fn() e deve sopravvivere almeno fino a lì pe poter essere passata

//? Compila?
fn concat_parts< ´a> (a: &´a str, b: &´a str) -> &´a str {
    let c = String::from(a) + b;
    &c

}
//! è errato perchè il riferimento ritornato, appartiene ad un valore creato nello scope della funzione, quindi sarebbe meglio ritornare direttamene il valore,
//! non unsuo riferimento.
//! 

