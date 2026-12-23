//! Aggiornamento contro un finto GitHub locale.
use flashpoint::engine::update;
use sha2::{Digest, Sha256};
use std::io::{BufRead, BufReader, Write};
use std::net::TcpListener;
use std::path::PathBuf;

/// L'installer arriva da un secondo server, come su GitHub.
fn github(tag: &str, impronta: Option<&str>, file: Vec<u8>, stato: u16) -> String {
    let (a, b) = (TcpListener::bind("127.0.0.1:0").unwrap(), TcpListener::bind("127.0.0.1:0").unwrap());
    let api = format!("http://{}/repos/x/y", a.local_addr().unwrap());
    let cdn = format!("http://127.0.0.1:{}/file", b.local_addr().unwrap().port());
    let sha: String = Sha256::digest(&file).iter().map(|b| format!("{b:02x}")).collect();
    let v = tag.trim_start_matches('v');
    let json = format!(r#"{{"tag_name":"{tag}","body":"- Novità","published_at":"2026-12-24T10:00:00Z","assets":[{{"name":"altro.zip","url":"x"}},{{"name":"Flashpoint-Setup-{v}.exe","size":{},"url":"{api}/releases/assets/1","digest":"sha256:{}"}}]}}"#, file.len(), impronta.unwrap_or(&sha));
    for (l, e_api) in [(a, true), (b, false)] {
        let (json, file, cdn) = (json.clone(), file.clone(), cdn.clone());
        std::thread::spawn(move || {
            for s in l.incoming() {
                let mut s = s.unwrap();
                let mut testa = String::new();
                let mut r = BufReader::new(s.try_clone().unwrap());
                loop {
                    let n = testa.len();
                    if r.read_line(&mut testa).is_err() || testa.len() - n <= 2 {
                        break;
                    }
                }
                let (st, extra, corpo) = if !e_api {
                    (200, String::new(), file.clone())
                } else if testa.contains("/assets/1") {
                    (302, format!("Location: {cdn}\r\n"), vec![])
                } else {
                    (stato, String::new(), json.clone().into_bytes())
                };
                let _ = write!(s, "HTTP/1.1 {st} X\r\n{extra}Content-Length: {}\r\nConnection: close\r\n\r\n", corpo.len()).and_then(|_| s.write_all(&corpo));
            }
        });
    }
    api
}
fn cartella(n: &str) -> PathBuf {
    let d = std::env::temp_dir().join(format!("flashpoint-{n}-{}", std::process::id()));
    std::fs::create_dir_all(&d).unwrap();
    d
}

#[test]
fn versioni() {
    assert!(update::versione("v0.10.0") > update::versione("0.9.9"));
    assert_eq!(update::versione("1.2"), Some([1, 2, 0]));
    assert_eq!(update::versione("v1.0.0-beta"), None);
    assert_eq!(update::versione(""), None);
}
#[test]
fn scarica_e_verifica() {
    let file: Vec<u8> = (0..3_000_000u32).map(|i| (i % 251) as u8).collect();
    let api = github("v0.10.0", None, file.clone(), 200);
    let u = update::cerca(&api, "0.9.0").unwrap().unwrap();
    assert_eq!((u.versione.as_str(), u.peso, u.data.as_str()), ("0.10.0", 3_000_000, "2026-12-24"));
    let d = cartella("scarica");
    std::fs::write(d.join("Flashpoint-Setup-0.1.0.exe"), "vecchio").unwrap();
    std::fs::write(d.join("mio.txt"), "resta").unwrap();
    let max = std::cell::Cell::new(0);
    let p = update::scarica(&api, &u, &d, |n| max.set(n)).unwrap();
    assert!(std::fs::read(&p).unwrap() == file && max.get() == 3_000_000);
    let mut nomi: Vec<_> = std::fs::read_dir(&d).unwrap().map(|e| e.unwrap().file_name().into_string().unwrap()).collect();
    nomi.sort();
    assert_eq!(nomi, ["Flashpoint-Setup-0.10.0.exe", "mio.txt"]);
}
#[test]
fn stessa_versione_o_piu_vecchia() {
    let api = github("v0.3.0", None, vec![1], 200);
    assert_eq!(update::cerca(&api, "0.3.0").unwrap(), None);
    assert_eq!(update::cerca(&api, "0.4.0").unwrap(), None);
}
#[test]
fn file_alterato_o_senza_impronta() {
    let api = github("v9.0.0", Some(&"0".repeat(64)), vec![1, 2, 3], 200);
    let u = update::cerca(&api, "0.3.0").unwrap().unwrap();
    let d = cartella("alterato");
    assert!(update::scarica(&api, &u, &d, |_| {}).unwrap_err().contains("non corrisponde"));
    assert_eq!(std::fs::read_dir(&d).unwrap().count(), 0);
    let api = github("v9.0.0", Some(""), vec![1], 200);
    assert!(update::cerca(&api, "0.3.0").unwrap_err().contains("impronta"));
}
#[test]
fn errori_comprensibili() {
    for (c, t) in [(404, "nessuna versione"), (403, "un'ora"), (500, "500")] {
        assert!(update::cerca(&github("v9.0.0", None, vec![1], c), "0.3.0").unwrap_err().contains(t));
    }
    assert!(update::cerca("http://127.0.0.1:1/x", "0.3.0").unwrap_err().contains("non raggiungibile"));
}
