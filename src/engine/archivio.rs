//! Archivio locale (SQLite): articoli, stato delle fonti, opzioni, riepiloghi.
use super::{rete::Marca, Res};
use rusqlite::{params, Connection, OptionalExtension};
use serde::{Deserialize, Serialize};
use std::path::Path;
use std::sync::Mutex;

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Articolo {
    pub id: String,
    pub fonte: String,
    pub testata: String,
    pub titolo: String,
    pub sommario: String,
    pub link: String,
    pub data: i64,
    pub tema: String,
    pub regione: String,
    pub luogo: String,
    pub lat: f64,
    pub lon: f64,
    pub lingua: String,
    pub peso: i64,
    /// Titolo in italiano, se l'IA locale l'ha tradotto
    pub tradotto: String,
}

#[derive(Clone, Debug, Default, Serialize)]
pub struct StatoFonte {
    pub ok: bool,
    pub errore: String,
    pub quando: i64,
    pub articoli: i64,
}

/// Che cosa ha deciso l'IA su una notizia per una sentinella
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Giudizio {
    pub sentinella: String,
    pub articolo: String,
    pub si: bool,
    pub motivo: String,
    /// Quante versioni aveva la notizia quando è stata letta; il massimo se ha deciso l'utente
    pub n: i64,
    pub quando: i64,
}

pub struct Archivio(Mutex<Connection>);

fn e(x: rusqlite::Error) -> String {
    format!("Archivio delle notizie: {x}")
}

impl Archivio {
    pub fn apri(file: &Path) -> Res<Archivio> {
        let c = Connection::open(file).map_err(e)?;
        c.execute_batch(
            "PRAGMA journal_mode=WAL; PRAGMA synchronous=NORMAL;
             CREATE TABLE IF NOT EXISTS articoli(id TEXT PRIMARY KEY, fonte TEXT, testata TEXT, titolo TEXT, sommario TEXT, link TEXT, data INTEGER, tema TEXT, regione TEXT, luogo TEXT, lat REAL, lon REAL, lingua TEXT, peso INTEGER, tradotto TEXT NOT NULL DEFAULT '');
             CREATE INDEX IF NOT EXISTS articoli_data ON articoli(data);
             CREATE TABLE IF NOT EXISTS fonti(id TEXT PRIMARY KEY, etag TEXT, modificato TEXT, ok INTEGER, errore TEXT, quando INTEGER, articoli INTEGER);
             CREATE TABLE IF NOT EXISTS valori(chiave TEXT PRIMARY KEY, valore TEXT, quando INTEGER);
             CREATE TABLE IF NOT EXISTS riepiloghi(giorno TEXT PRIMARY KEY, contenuto TEXT);
             CREATE TABLE IF NOT EXISTS giudizi(sentinella TEXT, articolo TEXT, si INTEGER, motivo TEXT, n INTEGER, quando INTEGER, PRIMARY KEY(sentinella, articolo));
             CREATE TABLE IF NOT EXISTS casi(id TEXT PRIMARY KEY, data INTEGER, contenuto TEXT, n INTEGER, quando INTEGER);
             CREATE TABLE IF NOT EXISTS fili(id TEXT PRIMARY KEY, contenuto TEXT, quando INTEGER);
             CREATE TABLE IF NOT EXISTS lette(id TEXT PRIMARY KEY, quando INTEGER);",
        )
        .map_err(e)?;
        Ok(Archivio(Mutex::new(c)))
    }

    /// Aggiunge gli articoli nuovi e aggiorna i titoli corretti. Restituisce quanti sono nuovi.
    pub fn metti(&self, v: &[Articolo]) -> Res<usize> {
        let mut c = self.0.lock().unwrap();
        let t = c.transaction().map_err(e)?;
        let mut nuovi = 0;
        {
            let mut c_e = t.prepare_cached("SELECT titolo, regione FROM articoli WHERE id=?1").map_err(e)?;
            let mut ins = t.prepare_cached("INSERT INTO articoli(id,fonte,testata,titolo,sommario,link,data,tema,regione,luogo,lat,lon,lingua,peso) VALUES(?1,?2,?3,?4,?5,?6,?7,?8,?9,?10,?11,?12,?13,?14)").map_err(e)?;
            let mut agg = t.prepare_cached("UPDATE articoli SET titolo=?2, sommario=CASE WHEN ?3='' THEN sommario ELSE ?3 END, tradotto=CASE WHEN titolo=?2 THEN tradotto ELSE '' END WHERE id=?1").map_err(e)?;
            let mut reg = t.prepare_cached("UPDATE articoli SET regione=?2, luogo=CASE WHEN luogo='' THEN ?3 ELSE luogo END, lat=CASE WHEN lat=0 THEN ?4 ELSE lat END, lon=CASE WHEN lon=0 THEN ?5 ELSE lon END WHERE id=?1").map_err(e)?;
            for a in v {
                match c_e.query_row([&a.id], |r| Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?))).optional().map_err(e)? {
                    None => {
                        ins.execute(params![a.id, a.fonte, a.testata, a.titolo, a.sommario, a.link, a.data, a.tema, a.regione, a.luogo, a.lat, a.lon, a.lingua, a.peso]).map_err(e)?;
                        nuovi += 1;
                    }
                    Some((titolo, regione)) => {
                        if titolo != a.titolo {
                            agg.execute(params![a.id, a.titolo, a.sommario]).map_err(e)?;
                        }
                        // Lo stesso articolo sta anche nel feed regionale: si impara la regione
                        if regione.is_empty() && !a.regione.is_empty() {
                            reg.execute(params![a.id, a.regione, a.luogo, a.lat, a.lon]).map_err(e)?;
                        }
                    }
                }
            }
        }
        t.commit().map_err(e)?;
        Ok(nuovi)
    }

    pub fn articoli(&self, da: i64, a: i64) -> Res<Vec<Articolo>> {
        let c = self.0.lock().unwrap();
        let mut s = c.prepare_cached("SELECT id,fonte,testata,titolo,sommario,link,data,tema,regione,luogo,lat,lon,lingua,peso,tradotto FROM articoli WHERE data>=?1 AND data<?2 ORDER BY data, id").map_err(e)?;
        let r = s
            .query_map([da, a], |r| {
                Ok(Articolo { id: r.get(0)?, fonte: r.get(1)?, testata: r.get(2)?, titolo: r.get(3)?, sommario: r.get(4)?, link: r.get(5)?, data: r.get(6)?, tema: r.get(7)?, regione: r.get(8)?, luogo: r.get(9)?, lat: r.get(10)?, lon: r.get(11)?, lingua: r.get(12)?, peso: r.get(13)?, tradotto: r.get(14)? })
            })
            .map_err(e)?;
        r.collect::<Result<_, _>>().map_err(e)
    }
    pub fn link(&self, id: &str) -> Option<String> {
        self.0.lock().unwrap().query_row("SELECT link FROM articoli WHERE id=?1", [id], |r| r.get(0)).optional().ok().flatten()
    }
    pub fn data(&self, id: &str) -> Option<i64> {
        self.0.lock().unwrap().query_row("SELECT data FROM articoli WHERE id=?1", [id], |r| r.get(0)).optional().ok().flatten()
    }
    pub fn traduci(&self, id: &str, t: &str) -> Res<()> {
        self.0.lock().unwrap().execute("UPDATE articoli SET tradotto=?2 WHERE id=?1", [id, t]).map(|_| ()).map_err(e)
    }
    pub fn dimentica_fonte(&self, id: &str) -> Res<()> {
        let c = self.0.lock().unwrap();
        c.execute("DELETE FROM articoli WHERE fonte=?1", [id]).map_err(e)?;
        c.execute("DELETE FROM fonti WHERE id=?1", [id]).map(|_| ()).map_err(e)
    }
    /// Tiene due settimane di notizie
    pub fn pota(&self, ora: i64) -> Res<()> {
        let c = self.0.lock().unwrap();
        c.execute("DELETE FROM articoli WHERE data<?1", [ora - 14 * 86400]).map_err(e)?;
        c.execute("DELETE FROM lette WHERE quando<?1", [ora - 14 * 86400]).map_err(e)?;
        c.execute("DELETE FROM giudizi WHERE quando<?1", [ora - 14 * 86400]).map_err(e)?;
        // Il registro cyber dura un anno; le notizie che non sono casi servono solo a non rileggerle
        c.execute("DELETE FROM casi WHERE data<?1 OR (data<?2 AND contenuto LIKE '%\"tipo\":\"altro\"%')", [ora - 366 * 86400, ora - 14 * 86400]).map_err(e)?;
        c.execute("DELETE FROM valori WHERE chiave LIKE 'ia:%' AND quando<?1", [ora - 14 * 86400]).map(|_| ()).map_err(e)
    }

    pub fn marca(&self, fonte: &str) -> Marca {
        self.0.lock().unwrap().query_row("SELECT etag, modificato FROM fonti WHERE id=?1 AND ok=1", [fonte], |r| Ok(Marca { etag: r.get(0)?, modificato: r.get(1)? })).optional().ok().flatten().unwrap_or_default()
    }
    pub fn esito(&self, fonte: &str, r: &Result<Option<(Marca, usize)>, String>, ora: i64) -> Res<()> {
        let c = self.0.lock().unwrap();
        match r {
            Ok(Some((m, n))) => c.execute("INSERT OR REPLACE INTO fonti VALUES(?1,?2,?3,1,'',?4,?5)", params![fonte, m.etag, m.modificato, ora, *n as i64]),
            Ok(None) => c.execute("UPDATE fonti SET ok=1, errore='', quando=?2 WHERE id=?1", params![fonte, ora]),
            Err(x) => c.execute("INSERT INTO fonti VALUES(?1,'','',0,?2,?3,0) ON CONFLICT(id) DO UPDATE SET ok=0, errore=?2, quando=?3, articoli=0", params![fonte, x, ora]),
        }
        .map(|_| ())
        .map_err(e)
    }
    pub fn stati(&self) -> std::collections::HashMap<String, StatoFonte> {
        let c = self.0.lock().unwrap();
        let Ok(mut s) = c.prepare_cached("SELECT id,ok,errore,quando,articoli FROM fonti") else { return Default::default() };
        let r = s.query_map([], |r| Ok((r.get(0)?, StatoFonte { ok: r.get::<_, i64>(1)? == 1, errore: r.get(2)?, quando: r.get(3)?, articoli: r.get(4)? })));
        r.map(|r| r.flatten().collect()).unwrap_or_default()
    }

    pub fn metti_giudizi(&self, v: &[Giudizio]) -> Res<()> {
        let mut c = self.0.lock().unwrap();
        let t = c.transaction().map_err(e)?;
        for g in v {
            t.prepare_cached("INSERT OR REPLACE INTO giudizi VALUES(?1,?2,?3,?4,?5,?6)").and_then(|mut s| s.execute(params![g.sentinella, g.articolo, g.si, g.motivo, g.n, g.quando])).map_err(e)?;
        }
        t.commit().map_err(e)
    }
    pub fn giudizi(&self) -> Vec<Giudizio> {
        let c = self.0.lock().unwrap();
        let Ok(mut s) = c.prepare_cached("SELECT sentinella,articolo,si,motivo,n,quando FROM giudizi") else { return vec![] };
        let r = s.query_map([], |r| Ok(Giudizio { sentinella: r.get(0)?, articolo: r.get(1)?, si: r.get(2)?, motivo: r.get(3)?, n: r.get(4)?, quando: r.get(5)? }));
        r.map(|r| r.flatten().collect()).unwrap_or_default()
    }

    /// Casi della scheda cyber dal giorno `da`, con quante versioni aveva la notizia quando è stata letta
    pub fn casi(&self, da: i64) -> Res<Vec<(super::cyber::Caso, i64)>> {
        let c = self.0.lock().unwrap();
        let mut s = c.prepare_cached("SELECT contenuto, n FROM casi WHERE data>=?1").map_err(e)?;
        let r = s.query_map([da], |r| Ok((r.get::<_, String>(0)?, r.get(1)?))).map_err(e)?;
        Ok(r.flatten().filter_map(|(v, n)| Some((serde_json::from_str(&v).ok()?, n))).collect())
    }
    pub fn metti_caso(&self, c: &super::cyber::Caso, n: i64, ora: i64) -> Res<()> {
        let v = serde_json::to_string(c).map_err(|e| e.to_string())?;
        self.0.lock().unwrap().execute("INSERT OR REPLACE INTO casi VALUES(?1,?2,?3,?4,?5)", params![c.id, c.data, v, n, ora]).map(|_| ()).map_err(e)
    }
    pub fn togli_caso(&self, id: &str) -> Res<()> {
        self.0.lock().unwrap().execute("DELETE FROM casi WHERE id=?1", [id]).map(|_| ()).map_err(e)
    }
    pub fn primo_caso(&self) -> i64 {
        self.0.lock().unwrap().query_row("SELECT COALESCE(MIN(data),0) FROM casi", [], |r| r.get(0)).unwrap_or(0)
    }
    pub fn fili(&self) -> Vec<super::vicende::Filo> {
        let c = self.0.lock().unwrap();
        let Ok(mut s) = c.prepare_cached("SELECT contenuto FROM fili ORDER BY id") else { return vec![] };
        let r = s.query_map([], |r| r.get::<_, String>(0));
        r.map(|r| r.flatten().filter_map(|v| serde_json::from_str(&v).ok()).collect()).unwrap_or_default()
    }
    pub fn metti_filo(&self, f: &super::vicende::Filo, ora: i64) -> Res<()> {
        let v = serde_json::to_string(f).map_err(|e| e.to_string())?;
        self.0.lock().unwrap().execute("INSERT OR REPLACE INTO fili VALUES(?1,?2,?3)", params![f.id, v, ora]).map(|_| ()).map_err(e)
    }
    pub fn togli_filo(&self, id: &str) -> Res<()> {
        self.0.lock().unwrap().execute("DELETE FROM fili WHERE id=?1", [id]).map(|_| ()).map_err(e)
    }
    /// Quando l'utente ha aperto per l'ultima volta una di queste notizie
    pub fn letta_il(&self, ids: &[String]) -> i64 {
        let c = self.0.lock().unwrap();
        ids.iter().filter_map(|i| c.query_row("SELECT quando FROM lette WHERE id=?1", [i], |r| r.get::<_, i64>(0)).optional().ok().flatten()).max().unwrap_or(0)
    }

    pub fn valore(&self, k: &str) -> Option<(String, i64)> {
        self.0.lock().unwrap().query_row("SELECT valore, quando FROM valori WHERE chiave=?1", [k], |r| Ok((r.get(0)?, r.get(1)?))).optional().ok().flatten()
    }
    pub fn metti_valore(&self, k: &str, v: &str, ora: i64) -> Res<()> {
        self.0.lock().unwrap().execute("INSERT OR REPLACE INTO valori VALUES(?1,?2,?3)", params![k, v, ora]).map(|_| ()).map_err(e)
    }
    pub fn riepilogo(&self, g: &str) -> Option<String> {
        self.0.lock().unwrap().query_row("SELECT contenuto FROM riepiloghi WHERE giorno=?1", [g], |r| r.get(0)).optional().ok().flatten()
    }
    pub fn metti_riepilogo(&self, g: &str, v: &str) -> Res<()> {
        self.0.lock().unwrap().execute("INSERT OR REPLACE INTO riepiloghi VALUES(?1,?2)", [g, v]).map(|_| ()).map_err(e)
    }
    pub fn giorni(&self) -> Vec<String> {
        let c = self.0.lock().unwrap();
        let Ok(mut s) = c.prepare_cached("SELECT giorno FROM riepiloghi ORDER BY giorno DESC LIMIT 60") else { return vec![] };
        let r = s.query_map([], |r| r.get(0));
        r.map(|r| r.flatten().collect()).unwrap_or_default()
    }
    pub fn letta(&self, id: &str, ora: i64) -> Res<()> {
        self.0.lock().unwrap().execute("INSERT OR REPLACE INTO lette VALUES(?1,?2)", params![id, ora]).map(|_| ()).map_err(e)
    }
    pub fn lette(&self) -> std::collections::HashSet<String> {
        let c = self.0.lock().unwrap();
        let Ok(mut s) = c.prepare_cached("SELECT id FROM lette") else { return Default::default() };
        let r = s.query_map([], |r| r.get(0));
        r.map(|r| r.flatten().collect()).unwrap_or_default()
    }
}
