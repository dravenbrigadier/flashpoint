//! Dati dal vivo da enti pubblici: INGV, Protezione Civile, GDACS, CISA, Banca centrale europea.
use super::{feed, luoghi, rete::Rete, tempo, testo, Res};
use serde::{Deserialize, Serialize};
use serde_json::Value;

#[derive(Serialize, Deserialize, Clone, Debug, Default)]
pub struct Terremoto {
    pub data: i64,
    pub lat: f64,
    pub lon: f64,
    pub profondita: f64,
    pub magnitudo: f64,
    pub luogo: String,
    pub link: String,
}
#[derive(Serialize, Deserialize, Clone, Debug, Default)]
pub struct Allerta {
    pub zona: String,
    pub regione: String,
    /// 1 gialla, 2 arancione, 3 rossa
    pub livello: u8,
    pub rischi: Vec<String>,
    pub lat: f64,
    pub lon: f64,
}
#[derive(Serialize, Deserialize, Clone, Debug, Default)]
pub struct Allerte {
    /// Giorno del bollettino, 2026-12-22
    pub bollettino: String,
    pub giorno: String,
    pub oggi: Vec<Allerta>,
}
#[derive(Serialize, Deserialize, Clone, Debug, Default)]
pub struct Falla {
    pub cve: String,
    pub prodotto: String,
    pub nome: String,
    pub data: String,
    pub ransomware: bool,
}
#[derive(Serialize, Deserialize, Clone, Debug, Default)]
pub struct Cambio {
    pub valuta: String,
    pub valore: f64,
    pub prima: f64,
    pub data: String,
}
#[derive(Serialize, Deserialize, Clone, Debug, Default)]
pub struct Disastro {
    pub tipo: String,
    pub titolo: String,
    pub paese: String,
    /// arancione | rosso
    pub livello: String,
    pub lat: f64,
    pub lon: f64,
    pub data: i64,
    pub link: String,
}

/// INGV, servizio web FDSN: una riga per scossa, campi separati da "|"
pub fn terremoti(r: &Rete) -> Res<Vec<Terremoto>> {
    let da = chrono::DateTime::from_timestamp(tempo::adesso() - 3 * 86400, 0).unwrap_or_default().format("%Y-%m-%dT%H:%M:%S");
    let t = r.testo(&format!("https://webservices.ingv.it/fdsnws/event/1/query?format=text&starttime={da}&minmag=2&minlat=35&maxlat=48.5&minlon=5.5&maxlon=20&orderby=time&limit=80"), "ingv.txt", 2 << 20)?;
    Ok(leggi_terremoti(&t))
}
pub fn leggi_terremoti(t: &str) -> Vec<Terremoto> {
    t.lines()
        .filter(|l| !l.starts_with('#'))
        .filter_map(|l| {
            let c: Vec<&str> = l.split('|').collect();
            let n = |i: usize| c.get(i).and_then(|x| x.trim().parse::<f64>().ok());
            Some(Terremoto {
                // L'ora è UTC, senza indicazione del fuso
                data: tempo::leggi(&format!("{}Z", c.get(1)?.trim().split('.').next()?))?,
                lat: n(2)?,
                lon: n(3)?,
                profondita: n(4).unwrap_or(0.0),
                magnitudo: n(10)?,
                luogo: c.get(12).map(|x| x.trim().to_string()).unwrap_or_default(),
                link: format!("https://terremoti.ingv.it/event/{}", c[0].trim()),
            })
        })
        .collect()
}

const DPC: &str = "pcm-dpc/DPC-Bollettini-Criticita-Idrogeologica-Idraulica";
/// Bollettino di criticità del Dipartimento della Protezione Civile (licenza CC-BY 4.0)
pub fn allerte(r: &Rete) -> Res<Allerte> {
    let j = |s: String| serde_json::from_str::<Value>(&s).map_err(|_| "risposta non valida".to_string());
    let c = j(r.testo(&format!("https://api.github.com/repos/{DPC}/commits?path=files/topojson&per_page=1"), "dpc-commits.json", 1 << 20)?)?;
    let sha = c[0]["sha"].as_str().filter(|s| s.bytes().all(|b| b.is_ascii_hexdigit())).ok_or("elenco dei bollettini non disponibile")?.to_string();
    let c = j(r.testo(&format!("https://api.github.com/repos/{DPC}/commits/{sha}"), "dpc-commit.json", 40 << 20)?)?;
    // Ogni file ha un invio tutto suo: l'ultimo contiene "oggi" oppure "domani", quasi mai tutti e due
    let base = nome_bollettino(&c).ok_or("bollettino non trovato")?;
    let g = base.trim_start_matches("files/topojson/");
    let bollettino = format!("{}-{}-{}", g.get(..4).unwrap_or(""), g.get(4..6).unwrap_or(""), g.get(6..8).unwrap_or(""));
    // Esce nel pomeriggio e vale fino alla mezzanotte del giorno dopo
    let oggi = tempo::giorno(tempo::adesso());
    let quale = if bollettino == oggi {
        format!("{base}_today.json")
    } else if bollettino == tempo::giorno(tempo::adesso() - 86400) || r.in_prova() {
        format!("{base}_tomorrow.json")
    } else {
        return Err(format!("l'ultimo bollettino pubblicato è del {bollettino}"));
    };
    let t = r.testo(&format!("https://raw.githubusercontent.com/{DPC}/master/{quale}"), "dpc.json", 12 << 20)?;
    Ok(Allerte { bollettino, giorno: oggi, oggi: leggi_allerte(&t)? })
}
/// Nome del bollettino senza "_today.json" o "_tomorrow.json"
fn nome_bollettino(invio: &Value) -> Option<String> {
    invio["files"].as_array()?.iter().filter_map(|f| f["filename"].as_str()).filter(|n| n.starts_with("files/topojson/")).filter_map(|n| n.strip_suffix("_today.json").or_else(|| n.strip_suffix("_tomorrow.json"))).max().map(String::from)
}
pub fn leggi_allerte(t: &str) -> Res<Vec<Allerta>> {
    let v: Value = serde_json::from_str(t).map_err(|_| "bollettino non leggibile")?;
    let g = v["objects"].as_object().and_then(|o| o.values().next()).and_then(|o| o["geometries"].as_array()).ok_or("bollettino vuoto")?;
    let livello = |s: &str| if s.contains("ROSSA") { 3 } else if s.contains("ARANCIONE") { 2 } else if s.contains("GIALLA") { 1 } else { 0 };
    let mut r: Vec<Allerta> = vec![];
    for z in g {
        let p = &z["properties"];
        let mut a = Allerta { zona: p["Nome zona"].as_str().unwrap_or("").into(), ..Default::default() };
        for (k, n) in [("Per rischio idraulico", "fiumi"), ("Per rischio temporali", "temporali"), ("Per rischio idrogeologico", "frane e allagamenti")] {
            let l = livello(p[k].as_str().unwrap_or(""));
            if l > 0 {
                a.rischi.push(n.into());
            }
            a.livello = a.livello.max(l);
        }
        if a.livello == 0 {
            continue;
        }
        // La zona non dice la regione: la si ricava dai suoi comuni
        let l: Vec<&luoghi::Luogo> = p["Comuni"].as_array().map(|c| c.iter().filter_map(|x| luoghi::comune(x.as_str()?)).collect()).unwrap_or_default();
        let mut conta: Vec<(&str, usize)> = vec![];
        for x in &l {
            match conta.iter_mut().find(|c| c.0 == x.regione) {
                Some(c) => c.1 += 1,
                None => conta.push((&x.regione, 1)),
            }
        }
        a.regione = conta.iter().max_by_key(|c| c.1).map(|c| c.0.to_string()).unwrap_or_default();
        let dentro: Vec<_> = l.iter().filter(|x| x.regione == a.regione).collect();
        if !dentro.is_empty() {
            a.lat = dentro.iter().map(|x| x.lat).sum::<f64>() / dentro.len() as f64;
            a.lon = dentro.iter().map(|x| x.lon).sum::<f64>() / dentro.len() as f64;
        }
        // Le zone divise in più parti compaiono più volte
        if !r.iter().any(|x| x.zona == a.zona && x.regione == a.regione) {
            r.push(a);
        }
    }
    r.sort_by(|a, b| b.livello.cmp(&a.livello).then(a.regione.cmp(&b.regione)));
    Ok(r)
}

/// CISA: vulnerabilità che qualcuno sta già sfruttando
/// Le più recenti, da mostrare, e il catalogo intero, per riconoscere i codici nelle notizie
pub fn falle(r: &Rete) -> Res<(Vec<Falla>, Vec<Falla>)> {
    let tutte = leggi_catalogo(&r.testo("https://raw.githubusercontent.com/cisagov/kev-data/main/known_exploited_vulnerabilities.json", "kev.json", 12 << 20)?)?;
    Ok((recenti(tutte.clone()), tutte))
}
pub fn leggi_catalogo(t: &str) -> Res<Vec<Falla>> {
    let v: Value = serde_json::from_str(t).map_err(|_| "catalogo non leggibile")?;
    let s = |v: &Value| v.as_str().unwrap_or("").trim().to_string();
    let mut r: Vec<Falla> = v["vulnerabilities"]
        .as_array()
        .ok_or("catalogo vuoto")?
        .iter()
        .map(|x| {
            let (m, p) = (s(&x["vendorProject"]), s(&x["product"]));
            Falla { cve: s(&x["cveID"]), prodotto: if p.starts_with(&m) || p.contains(&m) { p } else { format!("{m} {p}") }, nome: s(&x["vulnerabilityName"]), data: s(&x["dateAdded"]), ransomware: s(&x["knownRansomwareCampaignUse"]) == "Known" }
        })
        .collect();
    r.sort_by(|a, b| b.data.cmp(&a.data).then(b.cve.cmp(&a.cve)));
    Ok(r)
}
fn recenti(mut r: Vec<Falla>) -> Vec<Falla> {
    // Più falle dello stesso prodotto nello stesso giorno: basta la prima
    let mut visti = std::collections::HashSet::new();
    r.retain(|f| visti.insert((f.prodotto.clone(), f.data.clone())));
    r.truncate(20);
    r
}

/// Cambi di riferimento della BCE, con il confronto con il giorno lavorativo prima
pub fn cambi(r: &Rete) -> Res<Vec<Cambio>> {
    leggi_cambi(&r.testo("https://www.ecb.europa.eu/stats/eurofxref/eurofxref-hist-90d.xml", "cambi.xml", 4 << 20)?)
}
pub fn leggi_cambi(t: &str) -> Res<Vec<Cambio>> {
    let mut giorni: Vec<(String, Vec<(String, f64)>)> = vec![];
    let attr = |p: &str, n: &str| -> Option<String> {
        let i = p.find(&format!("{n}="))? + n.len() + 2;
        p.get(i..)?.split(['"', '\'']).next().map(|x| x.to_string())
    };
    for p in t.split("<Cube").skip(1) {
        if let Some(d) = attr(p, "time") {
            if giorni.len() == 2 {
                break;
            }
            giorni.push((d, vec![]));
        } else if let (Some(c), Some(v), Some(g)) = (attr(p, "currency"), attr(p, "rate").and_then(|x| x.parse().ok()), giorni.last_mut()) {
            g.1.push((c, v));
        }
    }
    let [a, b] = &giorni[..] else { return Err("cambi non disponibili".into()) };
    Ok(["USD", "GBP", "CHF", "JPY"].iter().filter_map(|k| Some(Cambio { valuta: k.to_string(), valore: a.1.iter().find(|x| x.0 == *k)?.1, prima: b.1.iter().find(|x| x.0 == *k)?.1, data: a.0.clone() })).collect())
}

fn italiano(p: &str) -> String {
    p.split(", ").map(|x| luoghi::trova(x, "", "mondo", "").map(|l| l.nome).unwrap_or_else(|| x.into())).take(3).collect::<Vec<_>>().join(", ")
}
/// GDACS (Nazioni Unite e Commissione europea): solo gli eventi arancioni e rossi in corso
pub fn disastri(r: &Rete) -> Res<Vec<Disastro>> {
    leggi_disastri(&r.testo("https://www.gdacs.org/xml/rss.xml", "gdacs.xml", 12 << 20)?)
}
pub fn leggi_disastri(t: &str) -> Res<Vec<Disastro>> {
    let mut v: Vec<Disastro> = feed::leggi(t)?
        .into_iter()
        .filter_map(|x| {
            let k = |n: &str| x.altri.get(n).cloned().unwrap_or_default();
            let livello = match k("gdacs:alertlevel").as_str() {
                "Red" => "rosso",
                "Orange" => "arancione",
                _ => return None,
            };
            if k("gdacs:iscurrent") == "false" {
                return None;
            }
            let tipo = match k("gdacs:eventtype").as_str() {
                "EQ" => "Terremoto",
                "TC" => "Ciclone",
                "FL" => "Alluvione",
                "VO" => "Eruzione",
                "WF" => "Incendi",
                "DR" => "Siccità",
                "TS" => "Tsunami",
                _ => "Emergenza",
            };
            let (mut lat, mut lon) = (k("geo:lat").parse().unwrap_or(0.0), k("geo:long").parse().unwrap_or(0.0));
            if let Some((a, b)) = k("georss:point").split_once(' ').filter(|_| lat == 0.0 && lon == 0.0) {
                (lat, lon) = (a.parse().unwrap_or(0.0), b.trim().parse().unwrap_or(0.0));
            }
            Some(Disastro { tipo: tipo.into(), titolo: testo::pulisci(&x.titolo), paese: italiano(&testo::pulisci(&k("gdacs:country"))), livello: livello.into(), lat, lon, data: tempo::leggi(&k("gdacs:datemodified")).or_else(|| tempo::leggi(&x.data)).unwrap_or(0), link: x.link })
        })
        .collect();
    v.sort_by(|a, b| b.livello.cmp(&a.livello).then(b.data.cmp(&a.data)));
    Ok(v)
}

#[cfg(test)]
mod prove {
    use super::*;
    #[test]
    fn formati() {
        let t = leggi_terremoti("#EventID|Time|Latitude|Longitude|Depth/Km|Author|Catalog|Contributor|ContributorID|MagType|Magnitude|MagAuthor|EventLocationName|EventType\n44123|2026-12-23T05:12:09.120000|40.829|14.142|2.1|SURVEY-INGV-OV||||Md|2.4|--|Campi Flegrei (Napoli)|earthquake\nrotta|x");
        assert_eq!(t.len(), 1);
        assert_eq!((t[0].magnitudo, t[0].luogo.as_str(), t[0].data), (2.4, "Campi Flegrei (Napoli)", tempo::leggi("2026-12-23T05:12:09Z").unwrap()));
        let c = leggi_cambi("<x><Cube><Cube time=\"2026-12-22\"><Cube currency=\"USD\" rate=\"1.18\"/><Cube currency=\"CHF\" rate=\"0.93\"/></Cube><Cube time='2026-12-21'><Cube currency='USD' rate='1.17'/><Cube currency='CHF' rate='0.94'/></Cube><Cube time='2026-12-18'></Cube></Cube></x>").unwrap();
        assert_eq!((c.len(), c[0].valore, c[0].prima), (2, 1.18, 1.17));
        assert!(leggi_cambi("<html>").is_err());
        let solo = |n: &str| nome_bollettino(&serde_json::json!({ "files": [{ "filename": n }] }));
        assert_eq!(solo("files/topojson/20261222_1422_tomorrow.json").as_deref(), Some("files/topojson/20261222_1422"));
        assert_eq!(solo("files/topojson/20261222_1422_today.json").as_deref(), Some("files/topojson/20261222_1422"));
        assert_eq!(solo("files/preview/20261222_1422_oggi.png"), None);
    }
}
