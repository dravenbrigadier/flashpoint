//! Solo per lo sviluppo: il motore vero con l'interfaccia in un normale browser, senza la finestra di Tauri.
//! cargo run --example anteprima -- <porta> <cartella-dati> [indirizzo dei feed di prova]
use flashpoint::engine::{Motore, Voce};
use serde_json::{json, Value};
use std::io::{BufRead, BufReader, Read, Write};
use std::sync::Arc;

struct Muta;
impl Voce for Muta {
    fn emetti(&self, _: &str, _: Value) {}
}
fn main() {
    let a: Vec<String> = std::env::args().collect();
    let m = Arc::new(Motore::apri(a[2].clone().into(), Box::new(Muta), a.get(3).cloned()).unwrap());
    let l = std::net::TcpListener::bind(format!("127.0.0.1:{}", a[1])).unwrap();
    flashpoint::engine::agenti::regola(&m);
    let k = m.clone();
    std::thread::spawn(move || {
        let t = std::time::Instant::now();
        println!("raccolta: {:?} in {:?}", k.aggiorna(), t.elapsed());
        println!("ia: {:?}, tradotti: {:?}", k.cerca_ia(), k.traduci());
        loop { std::thread::sleep(std::time::Duration::from_secs(5)); k.ritenta_ia(); let _ = k.sorveglia(); let _ = k.aggiorna_fili(); let _ = k.leggi_casi(); }
    });
    for s in l.incoming().flatten() {
        let m = m.clone();
        std::thread::spawn(move || servi(&m, s));
    }
}
fn servi(m: &Arc<Motore>, mut s: std::net::TcpStream) {
    let mut r = BufReader::new(s.try_clone().unwrap());
    let (mut riga, mut n) = (String::new(), 0);
    let _ = r.read_line(&mut riga);
    loop {
        let mut h = String::new();
        if r.read_line(&mut h).unwrap_or(0) < 3 {
            break;
        }
        if let Some(v) = h.to_lowercase().strip_prefix("content-length:") {
            n = v.trim().parse().unwrap_or(0);
        }
    }
    let mut b = vec![0; n];
    let _ = r.read_exact(&mut b);
    let p = riga.split(' ').nth(1).unwrap_or("/").split('?').next().unwrap().to_string();
    let (codice, tipo, corpo) = if let Some(c) = p.strip_prefix("/api/") {
        let v: Value = serde_json::from_slice(&b).unwrap_or(Value::Null);
        let t = |k: &str| v[k].as_str().unwrap_or("").to_string();
        let e = |r: Result<(), String>| r.map(|_| Value::Null);
        let r = match c {
            "stato" => Ok(m.stato()),
            "aggiorna" => m.aggiorna().map(Value::Bool),
            "metti_opzioni" => m.metti_opzioni(serde_json::from_value(v["opzioni"].clone()).unwrap()).map(|_| { m.cerca_ia(); flashpoint::engine::agenti::regola(m); m.stato() }),
            "aggiungi_fonte" => m.aggiungi_fonte(&t("url"), &t("nome"), &t("tema"), &t("regione")).map(|f| json!(f)),
            "togli_fonte" => e(m.togli_fonte(&t("id"))),
            "dettagli" => { let r = m.dettagli(&t("id")); let _ = m.letta(&t("id")); r }
            "filo" => m.filo(&t("id"), v["da"].as_i64().unwrap_or(0)),
            "segui" => m.segui(&t("id"), v["si"] == true).map(|_| m.stato()),
            "fili" => m.fili(true),
            "casi" => m.casi(v["giorni"].as_i64().unwrap_or(30)),
            "angoli" => m.angoli(v["rifai"] == true),
            "riassumi" => m.riassumi(&t("id")).map(Value::String),
            "cerca_aggiornamento" => m.cerca_aggiornamento(v["daSolo"] == true).map(|u| json!(u)),
            "appena_aggiornato" => Ok(json!(m.appena_aggiornato())),
            "installa_aggiornamento" => m.scarica_aggiornamento().map(|p| json!(p)),
            "cerca_ia" => { m.cerca_ia(); Ok(m.stato()) }
            "domanda" => m.domanda(&t("domanda"), &serde_json::from_value::<Vec<flashpoint::engine::ragiona::Battuta>>(v["prima"].clone()).unwrap_or_default()).map(|r| json!(r)),
            "confronta" => m.confronta(&t("id")),
            "non_c_entra" => m.non_c_entra(&t("id"), &t("testo")).map(|_| m.stato()),
            "trova_ia" => Ok(json!(flashpoint::engine::ia::trova())),
            "prova_ia" => m.prova_ia(),
            "riepilogo" => m.riepilogo(&t("giorno"), v["rifai"] == true).map(|r| json!({ "riepilogo": r, "giorni": m.giorni() })),
            "apri" => m.link(&t("id")).map(Value::String),
            _ => Ok(Value::Null),
        };
        match r { Ok(v) => (200, "application/json", v.to_string().into_bytes()), Err(x) => (400, "application/json", json!(x).to_string().into_bytes()) }
    } else {
        let f = if p == "/" { "/index.html".into() } else { p.replace("..", "") };
        let tipo = match f.rsplit('.').next() { Some("html") => "text/html", Some("css") => "text/css", Some("js") => "text/javascript", Some("json") => "application/json", _ => "font/woff2" };
        std::fs::read(format!("ui{f}")).map(|x| (200, tipo, x)).unwrap_or((404, "text/plain", vec![]))
    };
    let _ = write!(s, "HTTP/1.1 {codice} OK\r\nContent-Type: {tipo}; charset=utf-8\r\nContent-Length: {}\r\nConnection: close\r\n\r\n", corpo.len());
    let _ = s.write_all(&corpo);
}
