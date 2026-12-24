//! Il server per gli agenti: si accende, risponde, rifiuta chi deve, si spegne.
use flashpoint::engine::{agenti, Motore, Voce};
use serde_json::{json, Value};
use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::sync::Arc;

struct Muta;
impl Voce for Muta {
    fn emetti(&self, _: &str, _: Value) {}
}
fn motore(nome: &str) -> (Arc<Motore>, u16) {
    let d = std::env::temp_dir().join(format!("flashpoint-{nome}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    let m = Arc::new(Motore::apri(d, Box::new(Muta), None).unwrap());
    let porta = TcpListener::bind("127.0.0.1:0").unwrap().local_addr().unwrap().port();
    let mut o = m.opzioni();
    (o.agenti_porta, o.ia) = (porta, false);
    m.metti_opzioni(o).unwrap();
    agenti::regola(&m);
    (m, porta)
}
fn manda(porta: u16, testa: &str, corpo: &str) -> (u16, String) {
    let mut s = TcpStream::connect(("127.0.0.1", porta)).unwrap();
    write!(s, "{testa}\r\nHost: 127.0.0.1:{porta}\r\nContent-Length: {}\r\n\r\n{corpo}", corpo.len()).unwrap();
    let mut r = String::new();
    s.read_to_string(&mut r).unwrap();
    (r[9..12].parse().unwrap(), r.split_once("\r\n\r\n").unwrap().1.to_string())
}
fn mcp(porta: u16, extra: &str, v: Value) -> (u16, Value) {
    let (s, c) = manda(porta, &format!("POST /mcp HTTP/1.1\r\nContent-Type: application/json{extra}"), &v.to_string());
    (s, serde_json::from_str(&c).unwrap_or_default())
}

#[test]
fn versioni_vecchie_e_nuova() {
    let (m, p) = motore("mcp");
    // Con la presentazione iniziale
    let (s, r) = mcp(p, "", json!({ "jsonrpc": "2.0", "id": 1, "method": "initialize", "params": { "protocolVersion": "2025-06-18", "capabilities": {}, "clientInfo": { "name": "prova" } } }));
    assert_eq!((s, r["result"]["protocolVersion"].as_str()), (200, Some("2025-06-18")));
    assert_eq!(mcp(p, "", json!({ "jsonrpc": "2.0", "method": "notifications/initialized" })).0, 202);
    let (_, r) = mcp(p, "\r\nMCP-Protocol-Version: 2025-06-18", json!({ "jsonrpc": "2.0", "id": "a", "method": "tools/list" }));
    assert_eq!((r["id"].as_str(), r["result"]["tools"].as_array().unwrap().len(), r["result"]["ttlMs"].is_null()), (Some("a"), 13, true));
    // Senza sessioni
    let meta = |v: &str| json!({ "io.modelcontextprotocol/protocolVersion": v, "io.modelcontextprotocol/clientCapabilities": {}, "io.modelcontextprotocol/clientInfo": { "name": "Agente nuovo" } });
    let testa = |v: &str, me: &str| format!("\r\nMCP-Protocol-Version: {v}\r\nMcp-Method: {me}");
    let (s, r) = mcp(p, &testa("2026-07-28", "server/discover"), json!({ "jsonrpc": "2.0", "id": 1, "method": "server/discover", "params": { "_meta": meta("2026-07-28") } }));
    assert_eq!((s, r["result"]["resultType"].as_str(), r["result"]["supportedVersions"][0].as_str()), (200, Some("complete"), Some("2026-07-28")));
    let usa = json!({ "jsonrpc": "2.0", "id": 2, "method": "tools/call", "params": { "name": "argomenti_e_fonti", "arguments": {}, "_meta": meta("2026-07-28") } });
    let (s, r) = mcp(p, &(testa("2026-07-28", "tools/call") + "\r\nMcp-Name: argomenti_e_fonti"), usa.clone());
    assert_eq!((s, r["result"]["isError"].as_bool()), (200, Some(false)));
    assert!(r["result"]["content"][0]["text"].as_str().unwrap().contains("\"cyber\""));
    assert_eq!(m.stato()["agenti"]["ultime"][0]["chi"], "Agente nuovo");
    // Intestazioni che non tornano, versione futura, metodo sconosciuto
    let (s, r) = mcp(p, &(testa("2026-07-28", "tools/call") + "\r\nMcp-Name: chiedi"), usa);
    assert_eq!((s, r["error"]["code"].as_i64()), (400, Some(-32020)));
    let (s, r) = mcp(p, &testa("2030-01-01", "tools/list"), json!({ "jsonrpc": "2.0", "id": 1, "method": "tools/list", "params": { "_meta": meta("2030-01-01") } }));
    assert_eq!((s, r["error"]["code"].as_i64(), r["error"]["data"]["supported"][0].as_str()), (400, Some(-32022), Some("2026-07-28")));
    let (s, r) = mcp(p, &testa("2026-07-28", "subscriptions/listen"), json!({ "jsonrpc": "2.0", "id": 1, "method": "subscriptions/listen", "params": { "_meta": meta("2026-07-28") } }));
    assert_eq!((s, r["error"]["code"].as_i64()), (404, Some(-32601)));
    assert_eq!(manda(p, "GET /mcp HTTP/1.1", "").0, 405);
    assert_eq!(manda(p, "POST /mcp HTTP/1.1", "{non json").0, 400);
}
#[test]
fn http_semplice_e_spegnimento() {
    let (m, p) = motore("http");
    assert_eq!(manda(p, "GET / HTTP/1.1", "").0, 200);
    let (s, c) = manda(p, "GET /openapi.json HTTP/1.1", "");
    assert!(s == 200 && c.contains("/api/cerca_notizie"));
    assert_eq!(manda(p, "GET /api/ultime_notizie?argomento=cyber&ore=6 HTTP/1.1", "").0, 200);
    let (s, c) = manda(p, "GET /api/ultime_notizie?argomento=meteo HTTP/1.1", "");
    assert!(s == 400 && c.contains("cronaca"));
    assert_eq!(manda(p, "POST /api/cerca_notizie HTTP/1.1", r#"{"parole":["neve"]}"#).0, 200);
    assert_eq!(manda(p, "GET /api/cancella HTTP/1.1", "").0, 404);
    assert_eq!(manda(p, "GET /../notizie.db HTTP/1.1", "").0, 404);
    // Nessuna risposta contiene la chiave dell'IA
    let mut o = m.opzioni();
    o.ia_chiave = "SEGRETISSIMA".into();
    m.metti_opzioni(o).unwrap();
    for t in ["ultime_notizie", "segnalate", "riepilogo_del_giorno", "dati_dal_vivo", "argomenti_e_fonti", "casi_cyber", "storie_seguite", "angoli_ciechi", "chiedi?domanda=ciao"] {
        assert!(!manda(p, &format!("GET /api/{t} HTTP/1.1"), "").1.contains("SEGRETISSIMA"));
    }
    // Cambio di porta e spegnimento
    let mut o = m.opzioni();
    o.agenti_porta = TcpListener::bind("127.0.0.1:0").unwrap().local_addr().unwrap().port();
    let nuova = o.agenti_porta;
    m.metti_opzioni(o.clone()).unwrap();
    agenti::regola(&m);
    assert!(TcpStream::connect(("127.0.0.1", p)).is_err());
    assert_eq!(manda(nuova, "GET / HTTP/1.1", "").0, 200);
    o.agenti = false;
    m.metti_opzioni(o.clone()).unwrap();
    agenti::regola(&m);
    assert!(TcpStream::connect(("127.0.0.1", nuova)).is_err() && m.stato()["agenti"]["attivo"] == false);
    // Porta occupata: lo dice
    let l = TcpListener::bind("127.0.0.1:0").unwrap();
    (o.agenti, o.agenti_porta) = (true, l.local_addr().unwrap().port());
    m.metti_opzioni(o).unwrap();
    agenti::regola(&m);
    assert!(m.stato()["agenti"]["errore"].as_str().unwrap().contains("già usata"));
    agenti::spegni(&m);
}
