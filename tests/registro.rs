//! Il registro cyber e le storie seguite: restano dopo la riapertura, si uniscono, si tolgono.
use flashpoint::engine::{archivio::Archivio, cyber::Caso, vicende::{Filo, Passo}, Motore, Voce};
use serde_json::Value;

struct Muta;
impl Voce for Muta {
    fn emetti(&self, _: &str, _: Value) {}
}
#[test]
fn registro_e_storie() {
    let d = std::env::temp_dir().join(format!("flashpoint-registro-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    let ora = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_secs() as i64;
    let caso = |id: &str, tipo: &str, colpito: &str, giorni: i64| Caso { id: id.into(), tipo: tipo.into(), titolo: format!("Titolo {id}"), colpito: colpito.into(), data: ora - giorni * 86400, link: format!("https://esempio.it/{id}"), ia: true, ..Default::default() };
    {
        std::fs::create_dir_all(&d).unwrap();
        let m = Archivio::apri(&d.join("notizie.db")).unwrap();
        for (c, attore) in [(caso("a", "attacco", "Ospedale San Galdino", 3), ""), (caso("b", "attacco", "ospedale san galdino", 1), "NeroLupo"), (caso("c", "falla", "", 2), ""), (caso("d", "altro", "", 1), ""), (caso("e", "attacco", "Altra Srl", 40), "")] {
            m.metti_caso(&Caso { attore: attore.into(), cve: if c.id == "c" { vec!["CVE-2024-3400".into()] } else { vec![] }, ..c }, 1, ora).unwrap();
        }
        m.metti_valore("dati:catalogo", r#"[{"cve":"CVE-2024-3400","prodotto":"PAN-OS","nome":"x","data":"2024-04-12","ransomware":true}]"#, ora).unwrap();
        m.metti_filo(&Filo { id: "f".into(), titolo: "Vicenda".into(), passi: vec![Passo { id: "vecchio".into(), titolo: "Inizio".into(), data: ora - 30 * 86400, link: "https://esempio.it/vecchio".into(), articoli: vec!["vecchio".into()], ..Default::default() }, Passo { id: "p".into(), data: ora - 60, ..Default::default() }], visto: ora - 86400, ..Default::default() }, ora).unwrap();
    }
    let m = Motore::apri(d.clone(), Box::new(Muta), None).unwrap();
    let r = m.casi(30).unwrap();
    let v = r["casi"].as_array().unwrap();
    // La stessa vittima sta in un caso solo, con la data più recente e quello che si sa in tutto
    assert_eq!(v.iter().map(|c| c["id"].as_str().unwrap()).collect::<Vec<_>>(), ["b", "c"]);
    assert_eq!((v[0]["notizie"].as_array().unwrap().len(), v[0]["attore"].as_str()), (2, Some("NeroLupo")));
    assert_eq!((v[1]["falle"][0]["sfruttata"].as_bool(), v[1]["falle"][0]["ransomware"].as_bool()), (Some(true), Some(true)));
    assert_eq!(m.casi(90).unwrap()["casi"].as_array().unwrap().len(), 3);
    // I link restano anche se l'articolo non è più nell'archivio
    assert_eq!((m.link("vecchio").unwrap(), m.link("a").unwrap()), ("https://esempio.it/vecchio".into(), "https://esempio.it/a".into()));
    assert_eq!(m.fili(true).unwrap()["fili"][0]["nuove"], 1);
    assert_eq!(m.fili(false).unwrap()["fili"][0]["nuove"], 0);
    m.segui("f", false).unwrap();
    assert!(m.fili(false).unwrap()["fili"].as_array().unwrap().is_empty());
    let _ = std::fs::remove_dir_all(&d);
}
