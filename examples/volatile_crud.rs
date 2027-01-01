// Tracciabilità esempio manuale:
// - docs/releases/v0.2/design.md, sezione "Contratto CRUD":
//   dimostrazione della modalità volatile con insert/get/update/delete.
// - docs/releases/v0.2/piano-implementazione.md, criterio:
//   modalità volatile preservata senza file.
use qynvex::Qynvex;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut db = Qynvex::new();

    db.insert("greeting", b"ciao")?;
    println!("insert greeting=ciao");

    let value = db.get("greeting")?;
    println!("get greeting => {:?}", value);

    db.update("greeting", b"ciao mondo")?;
    println!("update greeting=ciao mondo");

    let deleted = db.delete("greeting")?;
    println!("delete greeting => {deleted}");

    let after_delete = db.get("greeting")?;
    println!("get greeting after delete => {:?}", after_delete);

    Ok(())
}
