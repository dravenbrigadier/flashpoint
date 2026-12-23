//! Collegamento all'IA contro servizi finti: ogni guasto deve avere il suo motivo.
use flashpoint::engine::ia::{self, Formato, Voluto};
use std::io::{BufRead, BufReader, Read, Write};
use std::net::TcpListener;
use std::sync::{Arc, Mutex};

type Detti = Arc<Mutex<Vec<String>>>;
/// `f`: metodo e percorso, testa, corpo -> stato e risposta
fn servizio(f: impl Fn(&str, &str, &str) -> (u16, String) + Send + Sync + 'static) -> (String, Detti) {
    let l = TcpListener::bind("127.0.0.1:0").unwrap();
    let u = format!("http://{}", l.local_addr().unwrap());
    let d: Detti = Default::default();
    let (dd, f) = (d.clone(), Arc::new(f));
    std::thread::spawn(move || {
        for s in l.incoming() {
            let (f, d) = (f.clone(), dd.clone());
            std::thread::spawn(move || {
                let mut s = s.unwrap();
                let mut r = BufReader::new(s.try_clone().unwrap());
                let (mut testa, mut n) = (String::new(), 0);
                loop {
                    let i = testa.len();
                    if r.read_line(&mut testa).unwrap_or(0) <= 2 {
                        break;
                    }
                    if let Some(v) = testa[i..].to_lowercase().strip_prefix("content-length:") {
                        n = v.trim().parse().unwrap();
                    }
                }
                let mut c = vec![0; n];
                r.read_exact(&mut c).unwrap();
                let c = String::from_utf8(c).unwrap();
                let riga = testa.lines().next().unwrap_or("").rsplit_once(' ').map(|x| x.0).unwrap_or("").to_string();
                d.lock().unwrap().push(format!("{testa}{c}"));
                let (st, b) = f(&riga, &testa.to_lowercase(), &c);
                let _ = write!(s, "HTTP/1.1 {st} X\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{b}", b.len());
            });
        }
    });
    (u, d)
}
fn v(u: &str) -> Voluto {
    Voluto { indirizzo: u.into(), ..Default::default() }
}
fn no() -> (u16, String) {
    (404, r#"{"error":{"message":"not found"}}"#.into())
}
const SALUTE: &str = r#"{"status":"ok","service":"basalt","loaded":true,"loading":false}"#;
const MODELLI: &str = r#"{"object":"list","data":[{"id":"nomic-embed","object":"model"},{"id":"grande","object":"model","status":{"value":"unloaded"}},{"id":"qwen4","object":"model","status":{"value":"loaded"}}]}"#;

#[test]
fn basalt_openai() {
    let (u, d) = servizio(|r, _, c| match r {
        "GET /health" => (200, SALUTE.into()),
        "GET /v1/models" => (200, MODELLI.into()),
        "POST /v1/chat/completions" if c.contains("enable_thinking") => (200, r#"{"choices":[{"message":{"content":"<think>x</think>pronto"}}]}"#.into()),
        _ => no(),
    });
    let s = ia::collega(&v(&format!("{u}/v1/"))).ok().unwrap();
    // Il modello già in memoria, non il primo dell'elenco
    assert_eq!((s.nome.as_str(), s.url.as_str(), s.modello.as_str(), s.modelli.len(), s.formato, s.nota.as_str()), ("Basalt", u.as_str(), "qwen4", 2, Formato::OpenAI, ""));
    assert_eq!(ia::saluta(&s).unwrap(), "pronto");
    assert!(!d.lock().unwrap().iter().any(|x| x.to_lowercase().contains("authorization")));
    assert_eq!(ia::collega(&Voluto { modello: "grande".into(), ..v(&u) }).ok().unwrap().modello, "grande");
    assert_eq!(ia::collega(&v(&u.replace("127.0.0.1", "localhost"))).ok().unwrap().url, u);
}
#[test]
fn anthropic() {
    let f = |r: &str, t: &str, c: &str| {
        if !t.contains("x-api-key: segreta") || !t.contains("anthropic-version: 2023-06-01") {
            return (401, r#"{"error":{"message":"no"}}"#.to_string());
        }
        match r {
            "GET /v1/models" => (200, r#"{"data":[{"id":"m1","type":"model"}],"has_more":false}"#.into()),
            "POST /v1/messages" if c.contains("\"system\"") && !c.contains("\"role\":\"system\"") => (200, r#"{"content":[{"type":"thinking","thinking":"x"},{"type":"text","text":"pronto"}]}"#.into()),
            _ => no(),
        }
    };
    let (u, _) = servizio(f);
    // Senza dire il formato: lo capisce da solo
    for x in [Voluto { chiave: "segreta".into(), ..v(&u) }, Voluto { chiave: "segreta".into(), formato: "anthropic".into(), ..v(&u) }, Voluto { chiave: "segreta".into(), ..v(&format!("{u}/v1/messages")) }] {
        let s = ia::collega(&x).ok().unwrap();
        assert_eq!(s.formato, Formato::Anthropic);
        assert_eq!(ia::saluta(&s).unwrap(), "pronto");
    }
    assert!(ia::collega(&v(&u)).err().unwrap().titolo.contains("chiede una chiave"));
    assert!(ia::collega(&Voluto { chiave: "sbagliata".into(), ..v(&u) }).err().unwrap().titolo.contains("non accetta questa chiave"));
}
#[test]
fn guasti() {
    let g = |f: fn(&str, &str, &str) -> (u16, String)| ia::collega(&v(&servizio(f).0)).err().unwrap();
    assert!(g(|r, _, _| if r == "GET /health" { (200, SALUTE.into()) } else { no() }).titolo.contains("pagina web di Basalt"));
    assert!(g(|_, _, _| (200, "<html>ciao</html>".into())).titolo.contains("non è un'IA"));
    assert!(g(|_, _, _| no()).titolo.contains("non è un'IA"));
    assert!(g(|r, _, _| if r == "GET /health" { (503, r#"{"status":"starting","service":"basalt"}"#.into()) } else { (503, "{}".into()) }).attesa);
    assert!(g(|_, _, _| (200, r#"{"object":"list","data":[]}"#.into())).titolo.contains("non ha modelli"));
    let chiusa = TcpListener::bind("127.0.0.1:0").unwrap().local_addr().unwrap();
    assert!(ia::collega(&v(&chiusa.to_string())).err().unwrap().titolo.contains("non risponde nessun programma"));
    assert!(ia::collega(&v("http://nome-che-non-esiste.invalid:8080")).is_err());
}
#[test]
fn senza_elenco_e_ripieghi() {
    // Nessun elenco dei modelli: basta scriverne il nome
    let (u, _) = servizio(|r, _, c| match r {
        "POST /v1/messages" if c == "{}" => (400, r#"{"error":{"message":"model"}}"#.into()),
        "POST /v1/messages" => (200, r#"{"content":[{"type":"text","text":"pronto"}]}"#.into()),
        _ => no(),
    });
    let s = ia::collega(&Voluto { modello: "mio".into(), ..v(&u) }).ok().unwrap();
    assert_eq!((s.formato, ia::saluta(&s).unwrap().as_str()), (Formato::Anthropic, "pronto"));
    // Elenco in stile OpenAI ma solo /v1/messages; e il servizio rifiuta l'opzione per non ragionare
    let (u, _) = servizio(|r, _, c| match r {
        "GET /v1/models" => (200, MODELLI.into()),
        "POST /v1/messages" if c.contains("thinking") => (400, "{}".into()),
        "POST /v1/messages" => (200, r#"{"content":[{"type":"text","text":"pronto"}]}"#.into()),
        _ => no(),
    });
    assert_eq!(ia::saluta(&ia::collega(&v(&u)).ok().unwrap()).unwrap(), "pronto");
    // Il messaggio del servizio arriva all'utente
    let (u, _) = servizio(|r, _, _| if r == "GET /v1/models" { (200, MODELLI.into()) } else { (500, r#"{"error":{"message":"memoria finita"}}"#.into()) });
    assert!(ia::saluta(&ia::collega(&v(&u)).ok().unwrap()).unwrap_err().contains("errore 500: memoria finita"));
}
#[test]
fn trova_senza_mandare_chiavi() {
    let (a, _) = servizio(|r, _, _| if r == "GET /health" { (200, SALUTE.into()) } else { (200, MODELLI.into()) });
    let (b, _) = servizio(|r, _, _| if r == "GET /health" { (200, SALUTE.into()) } else { (401, r#"{"error":{"message":"missing key"}}"#.into()) });
    let (altro, _) = servizio(|_, _, _| (401, "{}".into()));
    let (c, _) = servizio(|_, _, _| no());
    let muta = TcpListener::bind("127.0.0.1:0").unwrap(); // accetta e tace
    let m = format!("http://{}", muta.local_addr().unwrap());
    let t = ia::trova_tra(&[c, altro, m, a.clone(), b.clone()]);
    assert_eq!(t.iter().map(|x| (x.nome.as_str(), x.url.as_str(), x.chiave)).collect::<Vec<_>>(), [("Basalt", a.as_str(), false), ("Basalt", b.as_str(), true)]);
}
