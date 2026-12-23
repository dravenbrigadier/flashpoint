//! Scaricamento delle fonti.
use super::Res;
use std::io::Read;
use std::time::Duration;
use ureq::tls::{RootCerts, TlsConfig, TlsProvider};

#[derive(Default, Clone, Debug)]
pub struct Marca {
    pub etag: String,
    pub modificato: String,
}
pub enum Esito {
    Uguale,
    Nuovo { corpo: Vec<u8>, tipo: String, marca: Marca },
}

#[derive(Clone)]
pub struct Rete {
    agente: ureq::Agent,
    /// Solo per il collaudo: tutte le richieste vanno a questo indirizzo
    prova: Option<String>,
}

pub const NOME: &str = concat!("Mozilla/5.0 (compatible; Flashpoint/", env!("CARGO_PKG_VERSION"), "; lettore RSS personale)");

impl Rete {
    pub fn nuova(prova: Option<String>) -> Rete {
        let agente = ureq::Agent::config_builder()
            .tls_config(TlsConfig::builder().provider(TlsProvider::NativeTls).root_certs(RootCerts::PlatformVerifier).build())
            .http_status_as_error(false)
            .timeout_connect(Some(Duration::from_secs(12)))
            .timeout_global(Some(Duration::from_secs(40)))
            .max_redirects(6)
            .user_agent(NOME)
            .build()
            .into();
        Rete { agente, prova }
    }
    pub fn in_prova(&self) -> bool {
        self.prova.is_some()
    }
    pub fn prendi(&self, url: &str, chiave: &str, marca: &Marca, max: u64) -> Res<Esito> {
        let vero = match &self.prova {
            Some(b) => format!("{b}/{chiave}"),
            None => url.to_string(),
        };
        if !vero.starts_with("https://") && !vero.starts_with("http://") {
            return Err("indirizzo non valido".into());
        }
        let mut r = self.agente.get(&vero).header("Accept", "application/rss+xml, application/atom+xml, application/xml;q=0.9, application/json;q=0.9, */*;q=0.5").header("Accept-Language", "it,en;q=0.6");
        if !marca.etag.is_empty() {
            r = r.header("If-None-Match", &marca.etag);
        }
        if !marca.modificato.is_empty() {
            r = r.header("If-Modified-Since", &marca.modificato);
        }
        let mut r = r.call().map_err(|e| match e {
            ureq::Error::Timeout(_) => "non ha risposto in tempo".to_string(),
            ureq::Error::HostNotFound => "sito non trovato".to_string(),
            e => format!("non raggiungibile ({e})"),
        })?;
        let testa = |n: &str, r: &ureq::http::Response<ureq::Body>| r.headers().get(n).and_then(|v| v.to_str().ok()).unwrap_or("").to_string();
        match r.status().as_u16() {
            304 => return Ok(Esito::Uguale),
            200 => {}
            401 | 403 => return Err("il sito rifiuta la lettura automatica".into()),
            404 | 410 => return Err("il feed non esiste più a questo indirizzo".into()),
            429 => return Err("troppe richieste, riprovo più tardi".into()),
            c => return Err(format!("il sito ha risposto con l'errore {c}")),
        }
        let (tipo, marca) = (testa("content-type", &r), Marca { etag: testa("etag", &r), modificato: testa("last-modified", &r) });
        let mut corpo = vec![];
        r.body_mut().with_config().limit(max + 1).reader().read_to_end(&mut corpo).map_err(|e| format!("lettura interrotta ({e})"))?;
        if corpo.len() as u64 > max {
            return Err("file troppo grande".into());
        }
        Ok(Esito::Nuovo { corpo, tipo, marca })
    }
    /// Senza memoria delle versioni precedenti
    pub fn testo(&self, url: &str, chiave: &str, max: u64) -> Res<String> {
        match self.prendi(url, chiave, &Marca::default(), max)? {
            Esito::Nuovo { corpo, tipo, .. } => Ok(super::feed::decodifica(&corpo, &tipo)),
            Esito::Uguale => Err("risposta vuota".into()),
        }
    }
}
