//! Il motore: raccoglie, raggruppa, conserva. Non sa nulla della finestra.
pub mod agenti;
pub mod archivio;
pub mod cyber;
pub mod dati;
pub mod feed;
pub mod ia;
pub mod luoghi;
pub mod porte;
pub mod ragiona;
pub mod rete;
pub mod riepilogo;
pub mod storie;
pub mod temi;
pub mod tempo;
pub mod testo;
pub mod update;
pub mod vicende;

use archivio::{Archivio, Articolo};
use rete::{Esito, Marca, Rete};
use serde::{de::DeserializeOwned, Deserialize, Serialize};
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, AtomicI64, AtomicUsize, Ordering::SeqCst};
use std::sync::{Mutex, RwLock};
use std::time::{Duration, Instant};
use storie::{Gusti, Storia};

pub type Res<T> = Result<T, String>;

/// Verso la finestra
pub trait Voce: Send + Sync {
    fn emetti(&self, evento: &str, v: Value);
}

#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq)]
#[serde(default)]
pub struct Fonte {
    pub id: String,
    pub testata: String,
    pub nome: String,
    pub url: String,
    pub tema: String,
    pub regione: String,
    pub lingua: String,
    pub peso: i64,
    /// Aggiunta dall'utente
    pub mia: bool,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(default)]
pub struct Opzioni {
    pub temi_spenti: Vec<String>,
    pub fonti_spente: Vec<String>,
    pub fonti_mie: Vec<Fonte>,
    pub regioni: Vec<String>,
    pub parole: Vec<String>,
    pub escluse: Vec<String>,
    /// Minuti tra una raccolta e l'altra
    pub minuti: u32,
    pub ia: bool,
    pub ia_url: String,
    pub ia_modello: String,
    /// Chiave del servizio, se la chiede
    pub ia_chiave: String,
    /// Vuoto = lo capisce da solo; "openai" o "anthropic"
    pub ia_formato: String,
    pub traduci: bool,
    pub sentinelle: Vec<ragiona::Sentinella>,
    /// Accesso per gli agenti IA
    pub agenti: bool,
    pub agenti_porta: u16,
    /// Anche dagli altri computer di casa, con la chiave
    pub agenti_rete: bool,
    pub agenti_chiave: String,
    /// Ora del riepilogo automatico; 24 = mai
    pub ora_riepilogo: u32,
    /// Cerca da solo le nuove versioni del programma
    pub aggiornamenti: bool,
    /// "normale" o "grande"
    pub testo: String,
}
impl Default for Opzioni {
    fn default() -> Self {
        Opzioni { temi_spenti: vec![], fonti_spente: vec![], fonti_mie: vec![], regioni: vec![], parole: vec![], escluse: vec![], minuti: 10, ia: true, ia_url: String::new(), ia_modello: String::new(), ia_chiave: String::new(), ia_formato: String::new(), traduci: true, sentinelle: vec![], agenti: true, agenti_porta: agenti::PORTA, agenti_rete: false, agenti_chiave: String::new(), ora_riepilogo: 20, aggiornamenti: true, testo: "normale".into() }
    }
}

pub struct Motore {
    pub voce: Box<dyn Voce>,
    cartella: PathBuf,
    archivio: Archivio,
    rete: Rete,
    api: String,
    opzioni: RwLock<Opzioni>,
    storie: RwLock<Vec<Storia>>,
    ia: RwLock<Option<ia::Servizio>>,
    ia_guasto: RwLock<Option<ia::Guasto>>,
    ia_provata: AtomicI64,
    /// Un tentativo di collegamento alla volta: vale l'ultimo
    ia_giro: Mutex<()>,
    /// Risposte che l'utente sta aspettando dall'IA
    parlo: AtomicUsize,
    sorveglio: AtomicBool,
    /// Notizie lette dalle sentinelle, sul totale di questo giro
    letti: Mutex<(usize, usize)>,
    lettura_guasta: Mutex<String>,
    giudizi: RwLock<HashMap<(String, String), archivio::Giudizio>>,
    agenti: agenti::Agenti,
    casi_giro: AtomicBool,
    /// Notizie cyber lette in questo giro, sul totale, e l'ultimo errore
    casi_stato: Mutex<(usize, usize, String)>,
    angoli_giro: Mutex<()>,
    in_corso: AtomicBool,
    traduco: AtomicBool,
    /// Un riepilogo alla volta
    scrivo: Mutex<()>,
    aggiornato: Mutex<i64>,
}

/// Quante ore di notizie mostra la prima pagina
const ORE: i64 = 48;

fn impronta(link: &str) -> String {
    Sha256::digest(link.as_bytes()).iter().take(9).map(|b| format!("{b:02x}")).collect()
}

/// Toglie i codici che i siti aggiungono per contare le visite
fn link_pulito(l: &str) -> String {
    let l = l.trim().split('#').next().unwrap_or("");
    let Some((base, q)) = l.split_once('?') else { return l.into() };
    let q: Vec<&str> = q.split('&').filter(|p| !["utm_", "at_", "ref=", "intcmp", "rss", "cmp=", "source="].iter().any(|x| p.to_lowercase().starts_with(x))).collect();
    if q.is_empty() { base.into() } else { format!("{base}?{}", q.join("&")) }
}

pub fn fonti_di_serie() -> Vec<Fonte> {
    serde_json::from_str(include_str!("../../assets/fonti.json")).expect("fonti.json")
}

impl Motore {
    pub fn apri(cartella: PathBuf, voce: Box<dyn Voce>, prova: Option<String>) -> Res<Motore> {
        std::fs::create_dir_all(&cartella).map_err(|e| format!("Impossibile creare {}: {e}", cartella.display()))?;
        let archivio = Archivio::apri(&cartella.join("notizie.db"))?;
        let opzioni = archivio.valore("opzioni").and_then(|v| serde_json::from_str(&v.0).ok()).unwrap_or_default();
        let api = prova.as_ref().map(|p| format!("{p}/gh")).unwrap_or_else(|| update::API.into());
        let m = Motore { voce, cartella, archivio, rete: Rete::nuova(prova), api, opzioni: RwLock::new(opzioni), storie: RwLock::new(vec![]), ia: RwLock::new(None), ia_guasto: RwLock::new(None), ia_provata: AtomicI64::new(0), ia_giro: Mutex::new(()), parlo: AtomicUsize::new(0), sorveglio: AtomicBool::new(false), letti: Mutex::new((0, 0)), lettura_guasta: Mutex::new(String::new()), giudizi: RwLock::new(HashMap::new()), agenti: Default::default(), casi_giro: AtomicBool::new(false), casi_stato: Mutex::new((0, 0, String::new())), angoli_giro: Mutex::new(()), in_corso: AtomicBool::new(false), traduco: AtomicBool::new(false), scrivo: Mutex::new(()), aggiornato: Mutex::new(0) };
        *m.aggiornato.lock().unwrap() = m.archivio.valore("aggiornato").map(|v| v.1).unwrap_or(0);
        *m.giudizi.write().unwrap() = m.archivio.giudizi().into_iter().map(|g| ((g.sentinella.clone(), g.articolo.clone()), g)).collect();
        m.ricalcola()?;
        Ok(m)
    }

    pub fn opzioni(&self) -> Opzioni {
        self.opzioni.read().unwrap().clone()
    }
    pub fn metti_opzioni(&self, mut o: Opzioni) -> Res<()> {
        o.minuti = o.minuti.clamp(5, 120);
        for t in [&mut o.ia_url, &mut o.ia_chiave, &mut o.ia_modello] {
            *t = t.trim().to_string();
        }
        for l in [&mut o.parole, &mut o.escluse] {
            *l = l.iter().map(|p| p.trim().to_string()).filter(|p| p.chars().count() >= 2).collect();
            l.dedup();
        }
        o.agenti_porta = o.agenti_porta.max(1024);
        if o.agenti_rete && o.agenti_chiave.len() < 32 {
            o.agenti_chiave = agenti::nuova_chiave();
        }
        o.sentinelle.iter_mut().for_each(|s| s.testo = s.testo.split_whitespace().collect::<Vec<_>>().join(" ").chars().take(240).collect());
        o.sentinelle.retain(|s| s.testo.chars().count() > 3);
        o.sentinelle.truncate(ragiona::MAX_SENTINELLE);
        if !o.sentinelle.is_empty() && o.sentinelle != self.opzioni().sentinelle && o.ia && self.ia().is_some() {
            // La lettura parte subito dopo: intanto la pagina lo dice
            *self.letti.lock().unwrap() = (0, self.storie.read().unwrap().len());
        }
        self.archivio.metti_valore("opzioni", &serde_json::to_string(&o).map_err(|e| e.to_string())?, tempo::adesso())?;
        *self.opzioni.write().unwrap() = o;
        self.ricalcola()
    }

    pub fn fonti(&self) -> Vec<Fonte> {
        let mut v = fonti_di_serie();
        v.extend(self.opzioni().fonti_mie);
        v
    }

    fn gusti<R>(&self, f: impl FnOnce(&Gusti) -> R) -> R {
        let o = self.opzioni();
        let s = |v: &[String]| v.iter().map(|x| testo::semplice(x)).collect();
        f(&Gusti { regioni: &o.regioni, parole: s(&o.parole), escluse: s(&o.escluse), lette: self.archivio.lette() })
    }
    /// Articoli delle sole fonti e dei soli argomenti accesi
    pub fn articoli(&self, da: i64, a: i64) -> Res<Vec<Articolo>> {
        let o = self.opzioni();
        Ok(self.archivio.articoli(da, a)?.into_iter().filter(|x| !o.temi_spenti.contains(&x.tema) && !o.fonti_spente.contains(&x.fonte)).collect())
    }
    pub fn storie_di(&self, v: &[Articolo], ora: i64) -> Vec<Storia> {
        let mut s = self.gusti(|g| storie::costruisci(v, ora, g));
        self.segna(&mut s);
        s
    }
    pub fn ricalcola(&self) -> Res<()> {
        let ora = tempo::adesso();
        let s = self.storie_di(&self.articoli(ora - ORE * 3600, ora + 3600)?, ora);
        *self.storie.write().unwrap() = s;
        Ok(())
    }

    fn dato<T: DeserializeOwned + Serialize>(&self, k: &str) -> Value {
        match self.archivio.valore(&format!("dati:{k}")) {
            Some((v, q)) => json!({ "v": serde_json::from_str::<Value>(&v).unwrap_or(Value::Null), "quando": q, "errore": self.archivio.valore(&format!("errore:{k}")).map(|x| x.0).unwrap_or_default() }),
            None => json!({ "v": null, "quando": 0, "errore": self.archivio.valore(&format!("errore:{k}")).map(|x| x.0).unwrap_or_default() }),
        }
    }

    /// Tutto quello che serve alla finestra
    pub fn stato(&self) -> Value {
        let stati = self.archivio.stati();
        let fonti: Vec<Value> = self
            .fonti()
            .into_iter()
            .map(|f| {
                let s = stati.get(&f.id).cloned();
                let mut v = json!(f);
                v["stato"] = json!(s);
                v
            })
            .collect();
        let s = self.storie.read().unwrap();
        json!({
            "versione": env!("CARGO_PKG_VERSION"),
            "aggiornato": *self.aggiornato.lock().unwrap(),
            "in_corso": self.in_corso.load(SeqCst),
            "opzioni": self.opzioni(),
            "regioni": luoghi::regioni(),
            "totale": s.iter().map(|x| x.versioni.len()).sum::<usize>(),
            "storie": s.iter().take(1500).collect::<Vec<_>>(),
            "fonti": fonti,
            "ia": *self.ia.read().unwrap(),
            "ia_guasto": *self.ia_guasto.read().unwrap(),
            "sentinelle_lette": *self.letti.lock().unwrap(),
            "sentinelle_errore": *self.lettura_guasta.lock().unwrap(),
            "agenti": self.stato_agenti(),
            "fili": self.fili_salvati().iter().map(|f| json!({ "id": f.id, "nuove": f.passi.iter().filter(|p| p.data > f.visto).count() })).collect::<Vec<_>>(),
            "ia_provata": self.ia_provata.load(SeqCst),
            "terremoti": self.dato::<Vec<dati::Terremoto>>("terremoti"),
            "allerte": self.dato::<dati::Allerte>("allerte"),
            "falle": self.dato::<Vec<dati::Falla>>("falle"),
            "cambi": self.dato::<Vec<dati::Cambio>>("cambi"),
            "disastri": self.dato::<Vec<dati::Disastro>>("disastri"),
        })
    }

    fn scarica(&self, f: &Fonte) -> Result<Option<(Marca, usize)>, String> {
        let m = if f.mia && f.peso < 0 { Marca::default() } else { self.archivio.marca(&f.id) };
        let (corpo, tipo, marca) = match self.rete.prendi(&f.url, &format!("{}.xml", f.id), &m, 8 << 20)? {
            Esito::Uguale => return Ok(None),
            Esito::Nuovo { corpo, tipo, marca } => (corpo, tipo, marca),
        };
        let v = articoli_da(f, &feed::decodifica(&corpo, &tipo))?;
        self.archivio.metti(&v)?;
        Ok(Some((marca, v.len())))
    }

    /// Una raccolta completa. `Ok(false)` se ce n'è già una in corso.
    pub fn aggiorna(&self) -> Res<bool> {
        if self.in_corso.swap(true, SeqCst) {
            return Ok(false);
        }
        let r = self.aggiorna_ora();
        self.in_corso.store(false, SeqCst);
        self.voce.emetti("stato", json!(null));
        r.map(|_| true)
    }
    fn aggiorna_ora(&self) -> Res<()> {
        let o = self.opzioni();
        let fonti: Vec<Fonte> = self.fonti().into_iter().filter(|f| !o.fonti_spente.contains(&f.id) && !o.temi_spenti.contains(&f.tema)).collect();
        // Una alla volta per sito, siti diversi insieme
        let mut siti: Vec<(String, Vec<&Fonte>)> = vec![];
        for f in &fonti {
            let s = f.url.split('/').nth(2).unwrap_or("").to_string();
            match siti.iter_mut().find(|x| x.0 == s) {
                Some(x) => x.1.push(f),
                None => siti.push((s, vec![f])),
            }
        }
        siti.sort_by_key(|x| std::cmp::Reverse(x.1.len()));
        let (prossimo, fatte, attivi) = (AtomicUsize::new(0), AtomicUsize::new(0), AtomicUsize::new(12));
        self.voce.emetti("avanzamento", json!({ "fatte": 0, "totale": fonti.len() }));
        std::thread::scope(|s| {
            for _ in 0..12 {
                s.spawn(|| {
                    while let Some((_, l)) = siti.get(prossimo.fetch_add(1, SeqCst)) {
                        for (i, f) in l.iter().enumerate() {
                            if i > 0 && !self.rete.in_prova() {
                                std::thread::sleep(Duration::from_millis(250));
                            }
                            let r = self.scarica(f);
                            let _ = self.archivio.esito(&f.id, &r, tempo::adesso());
                            self.voce.emetti("avanzamento", json!({ "fatte": fatte.fetch_add(1, SeqCst) + 1, "totale": fonti.len() }));
                        }
                    }
                    attivi.fetch_sub(1, SeqCst);
                });
            }
            s.spawn(|| self.dati_vivi());
            // Le prime notizie si vedono subito, senza aspettare il sito più lento
            s.spawn(|| {
                let mut t = Instant::now();
                while attivi.load(SeqCst) > 0 {
                    std::thread::sleep(Duration::from_millis(200));
                    if t.elapsed() > Duration::from_secs(3) {
                        if self.ricalcola().is_ok() {
                            self.voce.emetti("stato", json!(null));
                        }
                        t = Instant::now();
                    }
                }
            });
        });
        let ora = tempo::adesso();
        // Senza rete l'ora dell'ultimo aggiornamento resta quella vera
        if self.archivio.stati().iter().any(|s| s.1.ok && s.1.quando >= ora - 600) {
            self.archivio.metti_valore("aggiornato", "", ora)?;
            *self.aggiornato.lock().unwrap() = ora;
        }
        self.archivio.pota(ora)?;
        self.ricalcola()
    }

    fn vivo<T: Serialize>(&self, k: &str, minuti: i64, f: impl FnOnce(&Rete) -> Res<T>) {
        let ora = tempo::adesso();
        if self.archivio.valore(&format!("dati:{k}")).is_some_and(|v| ora - v.1 < minuti * 60 - 30) {
            return;
        }
        let r = f(&self.rete).and_then(|v| serde_json::to_string(&v).map_err(|e| e.to_string()));
        let _ = match r {
            Ok(v) => self.archivio.metti_valore(&format!("dati:{k}"), &v, ora).and_then(|_| self.archivio.metti_valore(&format!("errore:{k}"), "", ora)),
            Err(e) => self.archivio.metti_valore(&format!("errore:{k}"), &e, ora),
        };
    }
    fn dati_vivi(&self) {
        std::thread::scope(|s| {
            s.spawn(|| self.vivo("terremoti", 5, dati::terremoti));
            s.spawn(|| self.vivo("allerte", 60, dati::allerte));
            s.spawn(|| {
                // Il file è uno solo: se manca il catalogo si riscarica subito
                let minuti = if self.archivio.valore("dati:catalogo").is_some() { 360 } else { 0 };
                self.vivo("falle", minuti, |r| {
                    let (recenti, tutte) = dati::falle(r)?;
                    self.archivio.metti_valore("dati:catalogo", &serde_json::to_string(&tutte).map_err(|e| e.to_string())?, tempo::adesso())?;
                    Ok(recenti)
                })
            });
            s.spawn(|| self.vivo("cambi", 180, dati::cambi));
            s.spawn(|| self.vivo("disastri", 30, dati::disastri));
        });
    }

    // ---- fonti dell'utente ----

    /// Prova l'indirizzo prima di aggiungerlo
    pub fn aggiungi_fonte(&self, url: &str, nome: &str, tema: &str, regione: &str) -> Res<Fonte> {
        let url = url.trim();
        let url = if url.starts_with("http://") || url.starts_with("https://") { url.to_string() } else { format!("https://{url}") };
        if self.fonti().iter().any(|f| f.url == url) {
            return Err("Questa fonte c'è già.".into());
        }
        let sito = url.split('/').nth(2).unwrap_or("").trim_start_matches("www.").to_string();
        if !sito.contains('.') {
            return Err("Scrivi l'indirizzo completo del feed, per esempio https://www.sito.it/feed/".into());
        }
        let f = Fonte { id: format!("mia-{}", impronta(&url)), testata: if nome.trim().is_empty() { sito } else { nome.trim().into() }, nome: "Aggiunta da te".into(), url, tema: if temi::TEMI.contains(&tema) { tema.into() } else { "auto".into() }, regione: if luoghi::regioni().contains(&regione) { regione.into() } else { String::new() }, lingua: "it".into(), peso: 2, mia: true };
        let r = self.scarica(&f);
        match &r {
            Ok(Some((_, 0))) => return Err("Il feed si legge ma non contiene articoli.".into()),
            Err(e) => return Err(format!("Non posso aggiungerla: {e}.")),
            _ => {}
        }
        self.archivio.esito(&f.id, &r, tempo::adesso())?;
        let mut o = self.opzioni();
        o.fonti_mie.push(f.clone());
        self.metti_opzioni(o)?;
        Ok(f)
    }
    pub fn togli_fonte(&self, id: &str) -> Res<()> {
        let mut o = self.opzioni();
        o.fonti_mie.retain(|f| f.id != id);
        o.fonti_spente.retain(|f| f != id);
        self.archivio.dimentica_fonte(id)?;
        self.metti_opzioni(o)
    }

    // ---- lettura ----

    pub fn letta(&self, id: &str) -> Res<()> {
        self.archivio.letta(id, tempo::adesso())?;
        for s in self.storie.write().unwrap().iter_mut().filter(|s| s.id == id) {
            s.letta = true;
        }
        Ok(())
    }
    pub fn link(&self, id: &str) -> Res<String> {
        // Le storie seguite e il registro cyber durano più dell'archivio
        self.archivio.link(id).or_else(|| self.fili_salvati().into_iter().flat_map(|f| f.passi).find(|p| p.id == id).map(|p| p.link)).or_else(|| self.archivio.casi(0).ok()?.into_iter().find(|c| c.0.id == id).map(|c| c.0.link)).filter(|l| l.starts_with("https://") || l.starts_with("http://")).ok_or_else(|| "L'indirizzo dell'articolo non è valido.".into())
    }
    fn storia(&self, id: &str) -> Res<Storia> {
        self.storie.read().unwrap().iter().find(|s| s.id == id || s.versioni.iter().any(|v| v.id == id)).cloned().ok_or_else(|| "Questa notizia non è più in prima pagina.".into())
    }
    /// Testata, titolo e sommario di ogni versione; una per testata
    pub fn testi(&self, s: &Storia, art: &[Articolo]) -> Vec<(String, String, String)> {
        let mut r: Vec<(String, String, String)> = vec![];
        for v in &s.versioni {
            if let Some(a) = art.iter().find(|a| a.id == v.id).filter(|a| !r.iter().any(|x| x.0 == a.testata)) {
                r.push((a.testata.clone(), a.titolo.clone(), a.sommario.clone()));
            }
        }
        r
    }
    /// Sommari delle singole versioni, per la scheda della notizia
    pub fn dettagli(&self, id: &str) -> Res<Value> {
        let s = self.storia(id)?;
        let letta_il = self.archivio.letta_il(&s.versioni.iter().map(|v| v.id.clone()).chain([s.id.clone()]).collect::<Vec<_>>());
        let art = self.archivio.articoli(s.inizio - 1, s.data + 1)?;
        let v: Vec<Value> = s.versioni.iter().filter_map(|v| art.iter().find(|a| a.id == v.id)).map(|a| json!({ "id": a.id, "testata": a.testata, "titolo": a.titolo, "sommario": testo::senza_coda(&a.sommario), "data": a.data, "lingua": a.lingua })).collect();
        Ok(json!({ "versioni": v, "riassunto": self.archivio.valore(&chiave_ia(&s)).map(|x| x.0), "confronto": self.confronto_pronto(&s), "letta_il": letta_il }))
    }

    // ---- IA locale ----

    pub fn ia(&self) -> Option<ia::Servizio> {
        self.ia.read().unwrap().clone()
    }
    /// Prova il collegamento secondo le scelte. Dice se lo stato è cambiato.
    pub fn cerca_ia(&self) -> bool {
        let _uno = self.ia_giro.lock().unwrap_or_else(|e| e.into_inner());
        let o = self.opzioni();
        let (s, g) = if !o.ia {
            (None, None)
        } else {
            match ia::collega(&ia::Voluto { indirizzo: o.ia_url, chiave: o.ia_chiave, modello: o.ia_modello, formato: o.ia_formato }) {
                Ok(s) => (Some(s), None),
                Err(g) => (None, Some(g)),
            }
        };
        self.ia_provata.store(tempo::adesso(), SeqCst);
        let cambiato = *self.ia.read().unwrap() != s || *self.ia_guasto.read().unwrap() != g;
        *self.ia.write().unwrap() = s;
        *self.ia_guasto.write().unwrap() = g;
        cambiato
    }
    /// Se non è collegata, ci riprova ogni minuto: basta avviare il servizio
    pub fn ritenta_ia(&self) -> bool {
        self.opzioni().ia && self.ia().is_none_or(|s| s.nota.starts_with("Sta caricando")) && tempo::adesso() - self.ia_provata.load(SeqCst) >= 60 && self.cerca_ia()
    }
    /// Fa una domanda vera al modello: risposta e secondi
    pub fn prova_ia(&self) -> Res<Value> {
        let sv = self.ia().ok_or_else(|| self.senza_ia())?;
        let t = std::time::Instant::now();
        let r = ia::saluta(&sv);
        let s = t.elapsed().as_secs_f64();
        self.cerca_ia();
        Ok(json!({ "testo": r?, "secondi": s }))
    }
    fn senza_ia(&self) -> String {
        match self.ia_guasto.read().unwrap().as_ref() {
            Some(g) => format!("L'IA locale non è collegata. {}", g.titolo),
            None => "L'IA locale è spenta: si accende nelle scelte.".into(),
        }
    }
    pub fn riassumi(&self, id: &str) -> Res<String> {
        let s = self.storia(id)?;
        let k = chiave_ia(&s);
        if let Some(v) = self.archivio.valore(&k) {
            return Ok(v.0);
        }
        if self.ia().is_none() {
            self.cerca_ia();
        }
        let sv = self.ia().ok_or_else(|| self.senza_ia())?;
        let art = self.archivio.articoli(s.inizio - 1, s.data + 1)?;
        let t = ia::riassumi(&sv, &s, &self.testi(&s, &art)).inspect_err(|_| self.ricontrolla())?;
        self.archivio.metti_valore(&k, &t, tempo::adesso())?;
        Ok(t)
    }
    /// Traduce i titoli stranieri più importanti, a piccoli gruppi
    pub fn traduci(&self) -> Res<usize> {
        let o = self.opzioni();
        let Some(sv) = self.ia().filter(|_| o.ia && o.traduci) else { return Ok(0) };
        if self.traduco.swap(true, SeqCst) {
            return Ok(0);
        }
        let da_fare: Vec<(String, String)> = self.storie.read().unwrap().iter().filter(|s| s.lingua != "it" && s.originale.is_empty()).take(48).filter_map(|s| s.versioni.iter().find(|v| v.titolo == s.titolo).map(|v| (v.id.clone(), v.titolo.clone()))).collect();
        let mut n = 0;
        let r = (|| {
            for g in da_fare.chunks(8) {
                self.cedi();
                for (id, t) in ia::traduci(&sv, g)? {
                    self.archivio.traduci(&id, &t)?;
                    n += 1;
                }
                self.ricalcola()?;
                self.voce.emetti("stato", json!(null));
            }
            Ok(n)
        })();
        self.traduco.store(false, SeqCst);
        r
    }

    // ---- aggiornamento del programma ----

    /// Da solo cerca una volta al giorno; se c'è una versione nuova lo ripete a ogni avvio
    pub fn cerca_aggiornamento(&self, da_solo: bool) -> Res<Option<update::Nuova>> {
        let ora = tempo::adesso();
        if da_solo && (!self.opzioni().aggiornamenti || self.archivio.valore("aggiornato_controllo").is_some_and(|v| ora - v.1 < 86400)) {
            return Ok(None);
        }
        let r = update::cerca(&self.api, env!("CARGO_PKG_VERSION"))?;
        self.archivio.metti_valore("aggiornato_controllo", "", if r.is_none() { ora } else { 0 })?;
        Ok(r)
    }
    /// Scarica l'installer e ne controlla l'impronta
    pub fn scarica_aggiornamento(&self) -> Res<PathBuf> {
        let u = update::cerca(&self.api, env!("CARGO_PKG_VERSION"))?.ok_or("Il programma è già aggiornato.")?;
        let ultimo = std::cell::Cell::new(0);
        update::scarica(&self.api, &u, &self.cartella.join("aggiornamento"), |n| {
            if n - ultimo.get() > 100_000 || n == u.peso {
                ultimo.set(n);
                self.voce.emetti("scaricamento", json!({ "fatti": n, "totale": u.peso }));
            }
        })
    }
    /// All'avvio: toglie l'installer già usato e dice se la versione è cambiata dall'ultima volta
    pub fn appena_aggiornato(&self) -> bool {
        update::pulisci(&self.cartella.join("aggiornamento"));
        let ora = env!("CARGO_PKG_VERSION");
        let prima = self.archivio.valore("versione").map(|v| v.0).unwrap_or_default();
        if prima != ora {
            let _ = self.archivio.metti_valore("versione", ora, tempo::adesso());
        }
        !prima.is_empty() && update::versione(ora) > update::versione(&prima)
    }

    // ---- riepilogo ----

    pub fn giorni(&self) -> Vec<String> {
        self.archivio.giorni()
    }
    pub fn riepilogo(&self, giorno: &str, rifai: bool) -> Res<Value> {
        let g = if giorno.is_empty() { tempo::giorno(tempo::adesso()) } else { giorno.into() };
        let leggi = || self.archivio.riepilogo(&g).and_then(|v| serde_json::from_str::<Value>(&v).ok());
        if let Some(v) = leggi().filter(|_| !rifai) {
            return Ok(v);
        }
        let _uno = self.scrivo.lock().unwrap_or_else(|e| e.into_inner());
        if let Some(v) = leggi().filter(|_| !rifai) {
            return Ok(v);
        }
        let r = riepilogo::crea(self, &g, |p| self.voce.emetti("riepilogo", json!(p)))?;
        self.archivio.metti_riepilogo(&g, &serde_json::to_string(&r).map_err(|e| e.to_string())?)?;
        Ok(json!(r))
    }
    /// All'ora scelta, una volta al giorno
    pub fn riepilogo_automatico(&self) -> bool {
        let (o, g) = (self.opzioni(), tempo::giorno(tempo::adesso()));
        if o.ora_riepilogo > 23 || tempo::ora_locale() < o.ora_riepilogo || self.archivio.valore("riepilogo_fatto").is_some_and(|v| v.0 == g) {
            return false;
        }
        let ok = self.riepilogo(&g, true).is_ok();
        if ok {
            let _ = self.archivio.metti_valore("riepilogo_fatto", &g, tempo::adesso());
        }
        ok
    }
}

/// Il riassunto vale finché non arrivano altre versioni
fn chiave_ia(s: &Storia) -> String {
    format!("ia:{}:{}", s.id, s.versioni.len())
}

/// Da feed ad articoli
pub fn articoli_da(f: &Fonte, xml: &str) -> Res<Vec<Articolo>> {
    let ora = tempo::adesso();
    let mut v = vec![];
    for x in feed::leggi(xml)? {
        let titolo = testo::accorcia(&testo::pulisci(&x.titolo), 260);
        let link = link_pulito(&testo::pulisci(&x.link));
        if titolo.chars().count() < 6 || !(link.starts_with("https://") || link.starts_with("http://")) {
            continue;
        }
        let data = tempo::leggi(&x.data).unwrap_or(ora);
        // Alcuni feed tengono articoli di mesi prima; altri hanno l'orologio avanti
        if data < ora - 7 * 86400 {
            continue;
        }
        let mut sommario = testo::senza_coda(&testo::pulisci(&x.testo)).to_string();
        if sommario == titolo {
            sommario.clear();
        }
        let sommario = testo::accorcia(sommario.strip_prefix(&titolo).unwrap_or(&sommario).trim_start_matches(['-', '–', '.', ' ']), 420);
        let cat: Vec<String> = x.categorie.iter().map(|c| testo::pulisci(c)).collect();
        let tema = temi::decidi(&f.tema, &titolo, &sommario, &cat, &link);
        let mut luogo = luoghi::trova(&titolo, &sommario, tema, &f.regione);
        // Un terremoto in Giappone letto in un feed generale è una notizia dal mondo
        let mut tema = tema;
        if luogo.is_none() && f.regione.is_empty() && f.tema == "auto" && ["cronaca", "emergenze"].contains(&tema) && luoghi::regione_nel_testo(&titolo).is_none() {
            if let Some(l) = luoghi::trova(&titolo, "", "mondo", "").filter(|l| l.nome != "Bruxelles") {
                (tema, luogo) = ("mondo", Some(l));
            }
        }
        let regione = if !f.regione.is_empty() {
            f.regione.clone()
        } else if tema == "mondo" || tema == "sport" || tema == "gossip" {
            String::new()
        } else {
            luogo.as_ref().map(|l| l.regione.clone()).filter(|r| !r.is_empty()).or_else(|| luoghi::regione_nel_testo(&titolo).map(String::from)).unwrap_or_default()
        };
        let l = luogo.unwrap_or(luoghi::Luogo { nome: String::new(), regione: String::new(), lat: 0.0, lon: 0.0 });
        v.push(Articolo { id: impronta(&link), fonte: f.id.clone(), testata: f.testata.clone(), titolo, sommario, link, data: data.min(ora), tema: tema.into(), regione, luogo: l.nome, lat: l.lat, lon: l.lon, lingua: if f.lingua.is_empty() { "it".into() } else { f.lingua.clone() }, peso: f.peso.max(1), tradotto: String::new() });
    }
    Ok(v)
}

#[cfg(test)]
mod prove {
    use super::*;
    #[test]
    fn indirizzi() {
        assert_eq!(link_pulito("https://a.it/x?utm_source=rss&id=3#top"), "https://a.it/x?id=3");
        assert_eq!(link_pulito("https://a.it/x?utm_source=rss"), "https://a.it/x");
        assert_eq!(fonti_di_serie().len(), fonti_di_serie().iter().map(|f| f.url.clone()).collect::<std::collections::HashSet<_>>().len());
        for f in fonti_di_serie() {
            assert!(f.url.starts_with("https://") && (f.tema == "auto" || temi::TEMI.contains(&f.tema.as_str())), "{}", f.id);
            assert!(f.regione.is_empty() || luoghi::regioni().contains(&f.regione.as_str()), "{}", f.regione);
        }
    }
}
