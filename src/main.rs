#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
//! Ponte tra la finestra e il motore.
use flashpoint::engine::{agenti, ia, ragiona, tempo, update, Fonte, Motore, Opzioni, Res, Voce};
use serde_json::{json, Value};
use std::sync::mpsc::{channel, RecvTimeoutError, Sender};
use std::sync::{Arc, Mutex};
use std::time::Duration;
use tauri::{AppHandle, Emitter, Manager, State};

struct Finestra(AppHandle);
impl Voce for Finestra {
    fn emetti(&self, evento: &str, v: Value) {
        let _ = self.0.emit(evento, v);
    }
}
struct Sveglia(Mutex<Sender<()>>);
type M<'a> = State<'a, Arc<Motore>>;

/// Il lavoro pesante sta fuori dalla finestra, che così non si blocca
async fn fuori<T: Send + 'static>(m: &Arc<Motore>, f: impl FnOnce(&Motore) -> T + Send + 'static) -> Res<T> {
    let m = m.clone();
    tauri::async_runtime::spawn_blocking(move || f(&m)).await.map_err(|e| e.to_string())
}

#[tauri::command]
async fn stato(m: M<'_>) -> Res<Value> {
    fuori(&m, |m| m.stato()).await
}
#[tauri::command]
fn aggiorna(s: State<Sveglia>) {
    let _ = s.0.lock().unwrap().send(());
}
#[tauri::command]
async fn metti_opzioni(m: M<'_>, opzioni: Opzioni) -> Res<Value> {
    let prima = m.opzioni();
    let ia = |o: &Opzioni| (o.ia, [&o.ia_url, &o.ia_modello, &o.ia_chiave, &o.ia_formato].map(|x| x.trim().to_string()));
    let ia_cambiata = ia(&prima) != ia(&opzioni);
    let sentinelle_nuove = prima.sentinelle != opzioni.sentinelle;
    let mio = m.inner().clone();
    let ag = mio.clone();
    let r = fuori(&m, move |m| {
        m.metti_opzioni(opzioni)?;
        agenti::regola(&ag);
        if ia_cambiata {
            m.cerca_ia();
        }
        Ok(m.stato())
    })
    .await?;
    if sentinelle_nuove {
        std::thread::spawn(move || {
            let _ = mio.sorveglia();
        });
    }
    r
}
#[tauri::command]
async fn aggiungi_fonte(m: M<'_>, url: String, nome: String, tema: String, regione: String) -> Res<Fonte> {
    fuori(&m, move |m| m.aggiungi_fonte(&url, &nome, &tema, &regione)).await?
}
#[tauri::command]
async fn togli_fonte(m: M<'_>, id: String) -> Res<()> {
    fuori(&m, move |m| m.togli_fonte(&id)).await?
}
#[tauri::command]
async fn dettagli(m: M<'_>, id: String) -> Res<Value> {
    fuori(&m, move |m| {
        // Prima si guarda quando era stata letta, poi si segna la lettura di adesso
        let r = m.dettagli(&id);
        let _ = m.letta(&id);
        r
    })
    .await?
}
#[tauri::command]
async fn riassumi(m: M<'_>, id: String) -> Res<String> {
    fuori(&m, move |m| m.riassumi(&id)).await?
}
#[tauri::command]
async fn domanda(m: M<'_>, domanda: String, prima: Vec<ragiona::Battuta>) -> Res<ragiona::Risposta> {
    fuori(&m, move |m| m.domanda(&domanda, &prima)).await?
}
#[tauri::command]
async fn confronta(m: M<'_>, id: String) -> Res<Value> {
    fuori(&m, move |m| m.confronta(&id)).await?
}
#[tauri::command]
async fn non_c_entra(m: M<'_>, id: String, testo: String) -> Res<Value> {
    fuori(&m, move |m| m.non_c_entra(&id, &testo).map(|_| m.stato())).await?
}
#[tauri::command]
async fn filo(m: M<'_>, id: String, da: i64) -> Res<Value> {
    fuori(&m, move |m| m.filo(&id, da)).await?
}
#[tauri::command]
async fn segui(m: M<'_>, id: String, si: bool) -> Res<Value> {
    fuori(&m, move |m| m.segui(&id, si).map(|_| m.stato())).await?
}
#[tauri::command]
async fn fili(m: M<'_>) -> Res<Value> {
    fuori(&m, |m| m.fili(true)).await?
}
#[tauri::command]
async fn casi(m: M<'_>, giorni: i64) -> Res<Value> {
    fuori(&m, move |m| m.casi(giorni)).await?
}
#[tauri::command]
async fn angoli(m: M<'_>, rifai: bool) -> Res<Value> {
    fuori(&m, move |m| m.angoli(rifai)).await?
}
#[tauri::command]
async fn cerca_ia(m: M<'_>) -> Res<Value> {
    fuori(&m, |m| {
        m.cerca_ia();
        m.stato()
    })
    .await
}
/// Tutti i servizi di IA su questo computer
#[tauri::command]
async fn trova_ia(m: M<'_>) -> Res<Vec<ia::Trovato>> {
    fuori(&m, |_| ia::trova()).await
}
#[tauri::command]
async fn prova_ia(m: M<'_>) -> Res<Value> {
    fuori(&m, |m| m.prova_ia()).await?
}
#[tauri::command]
async fn riepilogo(m: M<'_>, giorno: String, rifai: bool) -> Res<Value> {
    fuori(&m, move |m| m.riepilogo(&giorno, rifai).map(|r| json!({ "riepilogo": r, "giorni": m.giorni() }))).await?
}
/// Apre un articolo nel browser. La finestra manda solo il codice: l'indirizzo lo conosce il motore.
#[tauri::command]
fn apri(app: AppHandle, m: M, id: String) -> Res<()> {
    let u = m.link(&id)?;
    vai(&app, &u)
}
/// Pagine degli enti che forniscono i dati
#[tauri::command]
fn apri_ente(app: AppHandle, url: String) -> Res<()> {
    let ok = ["https://terremoti.ingv.it/", "https://mappe.protezionecivile.gov.it/", "https://nvd.nist.gov/vuln/detail/CVE-", "https://www.gdacs.org/", "https://www.ecb.europa.eu/"];
    if !ok.iter().any(|o| url.starts_with(o)) {
        return Err("Indirizzo non previsto.".into());
    }
    vai(&app, &url)
}
fn vai(app: &AppHandle, u: &str) -> Res<()> {
    use tauri_plugin_opener::OpenerExt;
    app.opener().open_url(u, None::<&str>).map_err(|e| format!("Impossibile aprire il browser: {e}"))
}

#[tauri::command]
async fn cerca_aggiornamento(m: M<'_>, da_solo: bool) -> Res<Option<update::Nuova>> {
    fuori(&m, move |m| m.cerca_aggiornamento(da_solo)).await?
}
#[tauri::command]
async fn appena_aggiornato(m: M<'_>) -> Res<bool> {
    fuori(&m, |m| m.appena_aggiornato()).await
}
/// Scarica, verifica, avvia l'installer e chiude il programma, che l'installer riapre
#[tauri::command]
async fn installa_aggiornamento(app: AppHandle, m: M<'_>) -> Res<()> {
    if !cfg!(windows) {
        return Err("L'installer è disponibile solo per Windows.".into());
    }
    let exe = fuori(&m, |m| m.scarica_aggiornamento()).await??;
    update::avvia(&exe)?;
    app.exit(0);
    Ok(())
}

/// Raccoglie a intervalli, o subito quando la finestra lo chiede
fn giro(m: Arc<Motore>, rx: std::sync::mpsc::Receiver<()>) {
    let mut ultima = 0;
    loop {
        let ora = tempo::adesso();
        if ora - ultima >= m.opzioni().minuti as i64 * 60 {
            let _ = m.aggiorna();
            ultima = tempo::adesso();
            m.cerca_ia();
            m.voce.emetti("stato", json!(null));
            // La traduzione può durare minuti: non deve ritardare la prossima raccolta
            let t = m.clone();
            std::thread::spawn(move || {
                let _ = t.traduci();
                let _ = t.sorveglia();
                let _ = t.aggiorna_fili();
                let _ = t.leggi_casi();
                if t.riepilogo_automatico() {
                    t.voce.emetti("riepilogo_pronto", json!(null));
                }
            });
        }
        if m.ritenta_ia() {
            m.voce.emetti("stato", json!(null));
        }
        match rx.recv_timeout(Duration::from_secs(20)) {
            Ok(()) => {
                while rx.try_recv().is_ok() {}
                ultima = 0;
            }
            Err(RecvTimeoutError::Timeout) => {}
            Err(RecvTimeoutError::Disconnected) => return,
        }
    }
}

fn main() {
    // Usato dalla disinstallazione, se l'utente chiede di cancellare anche i suoi dati
    if std::env::args().nth(1).as_deref() == Some("--cancella-dati") {
        if let Some(d) = std::env::var_os("APPDATA").map(|d| std::path::Path::new(&d).join("Flashpoint")) {
            for f in ["notizie.db", "notizie.db-wal", "notizie.db-shm"] {
                let _ = std::fs::remove_file(d.join(f));
            }
            update::pulisci(&d.join("aggiornamento"));
            let _ = std::fs::remove_dir(d.join("aggiornamento"));
            let _ = std::fs::remove_dir(d);
        }
        return;
    }
    let r = tauri::Builder::default()
        // Aprendo il programma una seconda volta si torna alla finestra che c'è già
        .plugin(tauri_plugin_single_instance::init(|app, _, _| {
            if let Some(f) = app.get_webview_window("main") {
                let _ = f.unminimize();
                let _ = f.set_focus();
            }
        }))
        .plugin(tauri_plugin_opener::init())
        .setup(|app| {
            let dir = app.path().config_dir()?.join("Flashpoint");
            let prova = if cfg!(debug_assertions) { std::env::var("FLASHPOINT_PROVA").ok() } else { None };
            let m = Arc::new(Motore::apri(dir, Box::new(Finestra(app.handle().clone())), prova)?);
            let (tx, rx) = channel();
            app.manage(m.clone());
            app.manage(Sveglia(Mutex::new(tx)));
            agenti::regola(&m);
            std::thread::spawn(move || giro(m, rx));
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![stato, aggiorna, metti_opzioni, aggiungi_fonte, togli_fonte, dettagli, riassumi, domanda, confronta, non_c_entra, filo, segui, fili, casi, angoli, cerca_ia, trova_ia, prova_ia, riepilogo, apri, apri_ente, cerca_aggiornamento, appena_aggiornato, installa_aggiornamento])
        .run(tauri::generate_context!());
    if let Err(e) = r {
        eprintln!("Flashpoint non si avvia: {e}");
    }
}
