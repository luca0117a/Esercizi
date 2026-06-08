use std::{cell::RefCell, rc::{Rc, Weak}};

// permete di modificare la lingua dell´interfaccia
struct Settings{
    language: String,
    weak_app : Weak<App>,
}

// permettte mutabilità interna
struct Component{
    // ref_cell: RefCell<Settings>, // Errato, il componenti deve possedere un riferimento condiviso e non la mutabilità interna
    rc: Rc<RefCell<Settings>>, 
}
// raccoglie le configurazioni, senza modificarle direttamente
struct App{
//  rc: Rc<Component>, Errato, la app ha un insieme di componenti non una
    components: Vec<Component>,
}