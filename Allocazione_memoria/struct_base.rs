//? Livello 1

struct Base {
    id: u8,  // 1 byte
    value: i32, // 4 byte
    active: bool, // 1 Byte
}

// id --> 1 byte
// padding 3 byte
// value --> 4 byte
// active --> 1 byte
// allineamento finale --> 3 byte
// tot =  12 byte

//? Livello 2
struct Container {
    data: Box<[u8; 1000]>, // 1 byte * 1000 --> 8 byte nello stack e 1000 nell heap
    metadata: u32, // 4 byte
}

// comanda l'allineamento 'data' con 8 byte.
// data --> 8 byte
// metadata 4 byte
// padding 4 byte
// Totale stack 16

// HEAP --> 1000 byte

//? Livello 3
struct Node {
    val: i16, // 2 byte
    next: Option<&Box<Node>>, // 8 byte stack, Box non può essere riferimento nullo, quindi nessun tag o padding | HEAP non so
}

// comanda allineamento next, con 8 byte dati dal box (puntatore)
// val --> 2 byte
// padding --> 6 byte
// next --> 8 byte

//? Livello 4
//? Si definisca l’occupazione di memora di un elemento della lista e si indichi come sia possibile
//? definire il fine lista.
pub struct LinkedList<'a, T> { // se T = i32
    pub val: Option<T>, // 4 byte + padding del tag
    pub next: Option<&'a Box<LinkedList<'a, T>>>, // 8 byte di puntatore
}

// comanda l'allinemento next con 8 byte
// val --> 4 byte + 1 tag = 5 byte
//padding --> 3 byte
// next --> 8 byte puntatore nello stack

// il valore chiave nella definizione dell'arrivo a fine lista, è 'next': infatti questo viene proprio definito come un option, 
// questo ci consente di trovare sempre valori non nulli nel caso in un il puntatore alla box ci sia. D'altro canto è anche vero che,
// arrivati a fine lista, possiamo sfruttare la proprietà del tipo Option di ritornare None se non è presente alcun valore dopo 'l'ultimo',
// identificando di fatti la fine di una lista e un ultimo elemento. Così facendo , proprio grazie alla NPO di Rust, avrà valore 0 (null).

//? Livello 5 
enum LogLevel {
    Error(u32), // 4 byte
    Info, // 1 byte
}


// comanda allineamento error 4 byte
// error --> 4 byte
// info --> 1 byte
// padding --> 3 byte
// totale Loglevel 8 byte


struct LogEntry {
    level: LogLevel, // 8 byte
    message: String, // 24 byte
    timestamp: u64, // 8 byte
}

// Comanda allineamento message con 24 byte
//level 8 byte
// padding --> 16 byte
// message --> 24 byte
// timestamp --> 8 byte
// padding --> 16 byte
//totale --> 3* 24 = 72 byte
//! Errore , sotto la correzione

// Buona cosa: LogLevel è tutto corretto!
// LogEntry non è corretto , ho considerato un padding di 24 byte perchè una String occupa 24 byte, 
// ma l'allineamento è grande quanto il più grande dei suoi elementi, quindi 8 byte

// Comanda allineamento message con 8 byte
//level 8 byte
// message --> 24 byte
// timestamp --> 8 byte
//totale --> 40 byte

//? Livello 6
struct Task<'a> {
    id: u16, // 2 byte
    action: Box<dyn Fn()>, // 8 byte del puntatore nello stack + 8 byte di trait = 16 byte
    next_task: Option<&'a Task<'a>>, // il tipo option contiene 1 byte di tag. Inoltre contiene un riferimento alla stessa struttura (8 byte nello stack) 
}

// guida l'allineamento action con 8 byte
// id --> 2 byte
// padding --> 6 byte
// action --> 16 byte
// next task --> 8 byte
// tag --> 1 byte
//padding --> 7 byte --> poichè è una struttura autoreferenziata, possiamo incorrere nell'eventualità del fine lista,
// (None), quindi il tag è necessario a distinguere i casi e di conseguenza il padding
// totale --> 40 byte

//! Errore
//! Ho considerato che il tag prendersse 1 byte perchè la struttura era autoreferenziata e si poteva arriva a None come fine lista.
//! In realta la struct totale pesa 32 byte perchè Option contiene un 'riferimento' alla struttura stessa, e in quanto riferimento,
//! per Rust non può mai essere un 'null pointer', si applica quindi la NPO e non si usa il tag, scendendo di fatto da 40 a 32 byte totali