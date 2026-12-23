//! La giornata in una pagina.
use super::storie::Storia;
use super::{ia, temi::TEMI, tempo, Motore, Res};
use serde::{Deserialize, Serialize};
use std::collections::HashSet;

#[derive(Serialize, Deserialize, Clone, Debug, Default)]
pub struct Voce {
    pub id: String,
    pub titolo: String,
    pub testo: String,
    pub testate: usize,
    pub luogo: String,
    pub data: i64,
    /// Il testo l'ha scritto l'IA locale (altrimenti è il sommario della testata)
    pub ia: bool,
    pub fonte: String,
}
#[derive(Serialize, Deserialize, Clone, Debug, Default)]
pub struct Sezione {
    pub tema: String,
    pub voci: Vec<Voce>,
}
#[derive(Serialize, Deserialize, Clone, Debug, Default)]
pub struct Riepilogo {
    pub giorno: String,
    pub creato: i64,
    pub apertura: String,
    pub modello: String,
    pub notizie: usize,
    pub testate: usize,
    pub principali: Vec<Voce>,
    pub sezioni: Vec<Sezione>,
    /// Per ogni sentinella, le notizie che ha segnalato
    #[serde(default)]
    pub sentinelle: Vec<Sezione>,
}

fn voce(s: &Storia) -> Voce {
    let capo = s.versioni.iter().find(|v| v.titolo == s.titolo || v.titolo == s.originale).or(s.versioni.first());
    Voce { id: s.id.clone(), titolo: s.titolo.clone(), testo: super::testo::accorcia(&s.sommario, 240), testate: s.testate, luogo: if s.luogo.is_empty() { s.regione.clone() } else { s.luogo.clone() }, data: s.data, ia: false, fonte: capo.map(|v| v.testata.clone()).unwrap_or_default() }
}

/// Le ultime 24 ore se il giorno è oggi, altrimenti la giornata intera
pub fn crea(m: &Motore, giorno: &str, passo: impl Fn(&str)) -> Res<Riepilogo> {
    let ora = tempo::adesso();
    let (da, a) = tempo::limiti(giorno).ok_or("Giorno non valido.")?;
    let oggi = tempo::giorno(ora) == giorno;
    let (da, a) = if oggi { (ora - 86400, ora + 1) } else { (da, a) };
    let art = m.articoli(da, a)?;
    if art.is_empty() {
        return Err("Per questo giorno non ci sono notizie in archivio.".into());
    }
    let mut storie = m.storie_di(&art, a);
    // In una giornata conta quante testate ne parlano, più che l'ora
    storie.sort_by(|x, y| {
        let p = |s: &Storia| s.testate as f64 * if s.tema == "mondo" { 1.0 } else { 1.3 } * if s.seguita { 1.4 } else { 1.0 } * if ["sport", "gossip"].contains(&s.tema.as_str()) { 0.5 } else { 1.0 };
        p(y).total_cmp(&p(x)).then(y.data.cmp(&x.data))
    });
    let mut usate: HashSet<String> = HashSet::new();
    let scelte: Vec<&Storia> = storie.iter().take(5).collect();
    usate.extend(scelte.iter().map(|s| s.id.clone()));
    let mut r = Riepilogo { giorno: giorno.into(), creato: ora, notizie: art.len(), testate: art.iter().map(|x| x.testata.as_str()).collect::<HashSet<_>>().len(), principali: scelte.iter().map(|s| voce(s)).collect(), ..Default::default() };
    for t in TEMI {
        let voci: Vec<Voce> = storie.iter().filter(|s| s.tema == t && !usate.contains(&s.id)).take(5).map(voce).collect();
        if !voci.is_empty() {
            r.sezioni.push(Sezione { tema: t.into(), voci });
        }
    }
    for t in storie.iter().flat_map(|s| s.sentinelle.iter().map(|x| x.testo.clone())).fold(vec![], |mut v: Vec<String>, t| { if !v.contains(&t) { v.push(t) } v }) {
        let voci = storie.iter().filter(|s| s.sentinelle.iter().any(|x| x.testo == t)).take(6).map(voce).collect();
        r.sentinelle.push(Sezione { tema: t, voci });
    }
    if let Some(sv) = m.ia() {
        passo("L'IA locale legge i titoli della giornata");
        let titoli: Vec<String> = storie.iter().take(14).map(|s| s.titolo.clone()).collect();
        if let Ok(t) = ia::apertura(&sv, &titoli) {
            r.apertura = t;
            r.modello = format!("{}, {}", sv.nome, sv.modello);
            for (i, s) in scelte.iter().enumerate() {
                passo(&format!("L'IA locale riassume la notizia {} di {}", i + 1, scelte.len()));
                match ia::breve(&sv, s, &m.testi(s, &art)) {
                    Ok(t) => (r.principali[i].testo, r.principali[i].ia) = (t, true),
                    Err(_) => break,
                }
            }
        }
    }
    Ok(r)
}
