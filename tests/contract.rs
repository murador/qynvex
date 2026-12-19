use qynvex::{Qynvex, QynvexError};

// Inizializzazione e isolamento:
// Qynvex::new deve creare un motore vuoto e indipendente dalle altre istanze.
#[test]
fn new_engine_is_empty_and_instances_are_independent() {
    let mut first = Qynvex::new();
    let mut second = Qynvex::new();

    // Una nuova istanza non contiene dati: get restituisce None e delete false.
    assert_eq!(first.get("alpha"), Ok(None));
    assert_eq!(first.delete("alpha"), Ok(false));

    // L'inserimento modifica solo il primo motore.
    assert_eq!(first.insert("alpha", b"one"), Ok(()));

    // Il secondo motore resta vuoto mentre il primo mantiene la coppia.
    assert_eq!(second.get("alpha"), Ok(None));
    assert_eq!(second.delete("alpha"), Ok(false));
    assert_eq!(first.get("alpha"), Ok(Some(b"one".to_vec())));
}

// Controlli degli errori e invarianza dello stato:
// Insert duplicato e update fallito non devono alterare coppie esistenti.
#[test]
fn duplicate_insert_and_failed_update_leave_state_invariant() {
    let mut db = Qynvex::new();
    assert_eq!(db.insert("alpha", b"original"), Ok(()));
    assert_eq!(db.insert("beta", b"other"), Ok(()));

    // Insert duplicato preserva il valore gia presente.
    assert_eq!(
        db.insert("alpha", b"replacement"),
        Err(QynvexError::DuplicateKey)
    );

    // Update su una chiave assente non deve crearla o modificare lo stato.
    assert_eq!(
        db.update("missing", b"new-value"),
        Err(QynvexError::KeyNotFound)
    );

    // Le coppie esistenti restano invariate e missing continua ad essere assente.
    assert_eq!(db.get("alpha"), Ok(Some(b"original".to_vec())));
    assert_eq!(db.get("beta"), Ok(Some(b"other".to_vec())));
    assert_eq!(db.get("missing"), Ok(None));
}

// Ciclo di vita della chiave:
// Delete elimina la coppia senza riservare permanentemente la chiave.
// Una successiva insert deve poter creare una nuova coppia con valore nuovo.
#[test]
fn deleted_key_can_be_reinserted_with_a_new_value() {
    let mut db = Qynvex::new();
    assert_eq!(db.insert("key", b"old"), Ok(()));
    assert_eq!(db.delete("key"), Ok(true));
    assert_eq!(db.get("key"), Ok(None));
    assert_eq!(db.delete("key"), Ok(false));

    // Il vecchio valore non sopravvive alla delete.
    assert_eq!(db.insert("key", b"new"), Ok(()));
    assert_eq!(db.get("key"), Ok(Some(b"new".to_vec())));
}

// Integrita binaria e possesso dei dati:
// I valori sono sequenze arbitrarie di byte, non testo UTF-8.
// Insert, update e get devono preservare byte e copie indipendenti.
#[test]
fn binary_values_are_preserved_and_copied() {
    let mut db = Qynvex::new();
    let mut inserted = vec![0x00, 0xff, 0x80, 0x41, 0x00];

    // 0xff e 0x80 verificano che non avvenga alcuna validazione come testo UTF-8.
    assert_eq!(db.insert("binary", &inserted), Ok(()));

    // Mutare il buffer dopo insert non deve alterare lo storage interno.
    inserted.fill(0x7f);

    assert_eq!(
        db.get("binary"),
        Ok(Some(vec![0x00, 0xff, 0x80, 0x41, 0x00]))
    );

    // Anche il valore restituito da get deve essere una copia indipendente.
    let mut returned = db.get("binary").unwrap().unwrap();
    returned.fill(0);
    assert_eq!(
        db.get("binary"),
        Ok(Some(vec![0x00, 0xff, 0x80, 0x41, 0x00]))
    );

    // Update possiede una copia dei nuovi byte indipendentemente dal buffer caller.
    let mut updated = vec![0xfe, 0x00, 0x81];
    assert_eq!(db.update("binary", &updated), Ok(()));
    updated.fill(0);
    assert_eq!(db.get("binary"), Ok(Some(vec![0xfe, 0x00, 0x81])));
}

// Assenza e valore vuoto sono risultati distinti:
// Ok(None) identifica una chiave assente.
// Ok(Some(Vec::new())) identifica una chiave esistente con valore vuoto.
#[test]
fn empty_values_and_absent_keys_have_distinct_results() {
    let mut db = Qynvex::new();

    assert_eq!(db.get("empty"), Ok(None));
    assert_eq!(db.insert("empty", b""), Ok(()));
    assert_eq!(db.get("empty"), Ok(Some(Vec::<u8>::new())));
    assert_eq!(db.get("missing"), Ok(None));
    assert_eq!(db.delete("missing"), Ok(false));
}

// Isolamento delle coppie:
// Chiavi diverse possono condividere lo stesso valore. Aggiornare o eliminare
// una coppia non deve modificare le altre coppie.
#[test]
fn keys_and_values_remain_distinct() {
    let mut db = Qynvex::new();

    assert_eq!(db.insert("left", b"shared"), Ok(()));
    assert_eq!(db.insert("right", b"shared"), Ok(()));

    // Modificare left deve cambiare solo il valore associato a left.
    assert_eq!(db.update("left", b"left-only"), Ok(()));

    assert_eq!(db.get("left"), Ok(Some(b"left-only".to_vec())));
    assert_eq!(db.get("right"), Ok(Some(b"shared".to_vec())));

    // Eliminare left lascia right invariata.
    assert_eq!(db.delete("left"), Ok(true));
    assert_eq!(db.get("left"), Ok(None));
    assert_eq!(db.get("right"), Ok(Some(b"shared".to_vec())));
}
