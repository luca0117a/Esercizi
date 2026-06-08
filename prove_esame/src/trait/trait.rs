//? lIVELLO 1 
pub trait ConfigStore <K,V>{
    // 1. Metodo per inserire (chiave, valore)
    //La struct che la implementerà verrà modificata
    fn push(&mut self,k:K, v:V);
    // 2. Metodo per leggere una chiave
    fn read(&self, key: K) -> Option<&K>;
    // 3. Metodo per rimuovere una chiave e riprendere il valore
    fn remove(&mut self, k:K) -> Option<V>; 
}

//? Livello 2

pub trait  ThreadLogger {
    fn log(&self, message: &str);  // in ambiente thread safe, mettere &mut self renderebbe la funzione bloccante 
                                    //per il resto dei thread che prova a modificare il valore
    fn get_logs(&self) -> Vec<String>;

}

//? Livello 3

pub trait TimedCleaner{
    fn new(dur: std::time::Duration) -> Self where Self : Sized; // Indica che il tipo resituito , in questo caso Self,
    // ha dimensione costante a compile time
    fn clean_now(&self); 

}