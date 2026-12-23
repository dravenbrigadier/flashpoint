//! Aggiornamento del programma dalle Release di GitHub.
//!
//! Ogni Release contiene `Flashpoint-Setup-<versione>.exe`. Il programma lo scarica, confronta
//! l'impronta SHA-256 con quella pubblicata da GitHub e lo avvia in silenzio: l'installer aspetta
//! che il programma si chiuda, sostituisce i file e lo riapre.
use super::Res;
use serde::Serialize;
use serde_json::Value;
use sha2::{Digest, Sha256};
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::time::Duration;
use ureq::tls::{RootCerts, TlsConfig, TlsProvider};

pub const API: &str = "https://api.github.com/repos/dravenbrigadier/flashpoint";
const MAX: u64 = 200 << 20;

#[derive(Serialize, Clone, Debug, PartialEq)]
pub struct Nuova {
    pub versione: String,
    pub note: String,
    pub data: String,
    pub peso: u64,
    #[serde(skip)]
    pub url: String,
    #[serde(skip)]
    pub sha256: String,
}

/// "v1.10.2" -> [1, 10, 2]. Le versioni di prova ("-beta") non sono valide.
pub fn versione(s: &str) -> Option<[u32; 3]> {
    let mut v = [0; 3];
    let mut n = 0;
    for p in s.trim().trim_start_matches(['v', 'V']).split('.') {
        *v.get_mut(n)? = p.parse().ok()?;
        n += 1;
    }
    (n >= 2).then_some(v)
}

fn prendi(api: &str, url: &str, accetta: &str) -> Res<ureq::http::Response<ureq::Body>> {
    let a: ureq::Agent = ureq::Agent::config_builder()
        .https_only(api.starts_with("https://"))
        .tls_config(TlsConfig::builder().provider(TlsProvider::NativeTls).root_certs(RootCerts::PlatformVerifier).build())
        .http_status_as_error(false)
        .timeout_connect(Some(Duration::from_secs(15)))
        .timeout_recv_response(Some(Duration::from_secs(30)))
        .timeout_recv_body(Some(Duration::from_secs(600)))
        .user_agent(concat!("Flashpoint/", env!("CARGO_PKG_VERSION")))
        .build()
        .into();
    a.get(url).header("Accept", accetta).header("X-GitHub-Api-Version", "2022-11-28").call().map_err(|e| format!("GitHub non raggiungibile: controlla la connessione a Internet. ({e})"))
}

/// `Ok(None)`: il programma è già aggiornato.
pub fn cerca(api: &str, attuale: &str) -> Res<Option<Nuova>> {
    let mut r = prendi(api, &format!("{api}/releases/latest"), "application/vnd.github+json")?;
    match r.status().as_u16() {
        200 => {}
        403 | 429 => return Err("GitHub ha rifiutato la richiesta per troppe domande ravvicinate. Riprova tra un'ora.".into()),
        404 => return Err("Su GitHub non c'è nessuna versione pubblicata.".into()),
        c => return Err(format!("GitHub ha risposto con un errore ({c}). Riprova più tardi.")),
    }
    let mut corpo = vec![];
    r.body_mut().as_reader().take(4 << 20).read_to_end(&mut corpo).map_err(|e| format!("Risposta di GitHub interrotta: {e}"))?;
    let j: Value = serde_json::from_slice(&corpo).map_err(|_| "Risposta di GitHub non valida.")?;
    let s = |v: &Value| v.as_str().unwrap_or("").to_string();
    let tag = s(&j["tag_name"]);
    let n = versione(&tag).ok_or_else(|| format!("La versione pubblicata ha un nome non riconosciuto: {tag:?}"))?;
    if Some(n) <= versione(attuale) {
        return Ok(None);
    }
    let ver = format!("{}.{}.{}", n[0], n[1], n[2]);
    let nome = format!("Flashpoint-Setup-{ver}.exe");
    let a = j["assets"].as_array().and_then(|v| v.iter().find(|a| a["name"] == nome.as_str())).ok_or_else(|| format!("La versione {ver} è uscita, ma manca ancora il suo installer. Riprova tra poco."))?;
    let url = s(&a["url"]);
    let sha256 = s(&a["digest"]).strip_prefix("sha256:").unwrap_or("").to_lowercase();
    // Il file viene eseguito: senza impronta, o da un altro indirizzo, non si scarica
    if sha256.len() != 64 || !url.starts_with(&format!("{api}/releases/assets/")) {
        return Err(format!("La versione {ver} non ha un'impronta verificabile: aggiornamento non eseguito."));
    }
    Ok(Some(Nuova { versione: ver, note: s(&j["body"]), data: s(&j["published_at"]).chars().take(10).collect(), peso: a["size"].as_u64().unwrap_or(0), url, sha256 }))
}

/// Scarica l'installer in `dir` e ne verifica l'impronta.
pub fn scarica(api: &str, u: &Nuova, dir: &Path, avanza: impl Fn(u64)) -> Res<PathBuf> {
    let io = |e: std::io::Error| format!("Scaricamento non riuscito: {e}");
    pulisci(dir);
    std::fs::create_dir_all(dir).map_err(io)?;
    let parte = dir.join("scaricamento.part");
    let r = (|| {
        let mut r = prendi(api, &u.url, "application/octet-stream")?;
        if r.status().as_u16() != 200 {
            return Err(format!("GitHub non ha consegnato l'installer ({}).", r.status().as_u16()));
        }
        let mut rd = r.body_mut().with_config().limit(MAX).reader();
        let mut f = std::fs::File::create(&parte).map_err(io)?;
        let (mut h, mut buf, mut n) = (Sha256::new(), vec![0; 128 << 10], 0u64);
        loop {
            let k = rd.read(&mut buf).map_err(io)?;
            if k == 0 {
                break;
            }
            h.update(&buf[..k]);
            f.write_all(&buf[..k]).map_err(io)?;
            n += k as u64;
            avanza(n);
        }
        f.sync_all().map_err(io)?;
        let trovata: String = h.finalize().iter().map(|b| format!("{b:02x}")).collect();
        if trovata != u.sha256 {
            return Err("Il file scaricato non corrisponde a quello pubblicato: aggiornamento annullato, il programma resta com'era.".into());
        }
        // Su Windows un file aperto non si può rinominare
        drop(f);
        let exe = dir.join(format!("Flashpoint-Setup-{}.exe", u.versione));
        std::fs::rename(&parte, &exe).map_err(io)?;
        Ok(exe)
    })();
    if r.is_err() {
        pulisci(dir);
    }
    r
}

/// Toglie i file di un aggiornamento precedente (solo quelli creati da qui).
pub fn pulisci(dir: &Path) {
    for e in std::fs::read_dir(dir).into_iter().flatten().flatten() {
        let n = e.file_name().to_string_lossy().into_owned();
        if n == "scaricamento.part" || (n.starts_with("Flashpoint-Setup-") && n.ends_with(".exe")) {
            let _ = std::fs::remove_file(e.path());
        }
    }
}

/// Avvia l'installer. Chi chiama deve poi chiudere il programma.
pub fn avvia(exe: &Path) -> Res<()> {
    std::process::Command::new(exe).args(["/S", "/AGGIORNA"]).spawn().map(|_| ()).map_err(|e| format!("Impossibile avviare l'installer: {e}"))
}
