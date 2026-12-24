//! Raggruppa gli articoli che raccontano lo stesso fatto e li mette in ordine d'importanza.
use super::archivio::Articolo;
use super::testo::{radici, senza_coda, tronco};
use serde::Serialize;
use std::collections::{HashMap, HashSet};

#[derive(Serialize, Clone, Debug)]
pub struct Versione {
    pub id: String,
    pub testata: String,
    pub titolo: String,
    pub data: i64,
    pub lingua: String,
}
#[derive(Serialize, Clone, Debug, Default)]
pub struct Storia {
    pub id: String,
    pub titolo: String,
    /// Titolo nella lingua d'origine, quando `titolo` è una traduzione
    pub originale: String,
    pub sommario: String,
    pub tema: String,
    pub regione: String,
    pub luogo: String,
    pub lat: f64,
    pub lon: f64,
    pub lingua: String,
    /// Prima e ultima notizia
    pub inizio: i64,
    pub data: i64,
    pub testate: usize,
    pub punti: f64,
    pub calda: bool,
    pub seguita: bool,
    pub letta: bool,
    /// Sentinelle che l'hanno riconosciuta
    pub sentinelle: Vec<super::ragiona::Segnale>,
    /// La storia seguita a cui appartiene
    pub filo: String,
    pub versioni: Vec<Versione>,
}

struct Gruppo {
    art: Vec<usize>,
    ultimo: i64,
}

const FINESTRA: i64 = 36 * 3600;
const SOGLIA: f64 = 0.34;
/// Somiglianza tra due storie intere
const UNIONE: f64 = 0.36;

/// Parole che nelle notizie tornano ogni giorno: da sole non dicono che il fatto è lo stesso
pub(super) fn frequenti() -> &'static HashSet<String> {
    static F: std::sync::OnceLock<HashSet<String>> = std::sync::OnceLock::new();
    // Anche i nomi di città e regioni: nello stesso posto succedono fatti diversi
    F.get_or_init(|| radici(&(super::luoghi::capoluoghi() + " anziani casa morti vittima vittime uomo donna ragazzo ragazza strada notte auto figlio padre madre governo decreto approva approvato legge ministro presidente premier elezioni voto terremoto scossa magnitudo incendio fiamme incidente morto morta morti muore ferito feriti arrestato arrestati arresto indagato polizia carabinieri procura processo condannato sciopero mezzi treni maltempo allerta meteo neve pioggia vento scuola ospedale guerra attacco missili droni accordo borsa prezzi tassi milioni miliardi euro serie partita vince batte gol squadra italia italiano roma milano napoli torino trump russia ucraina israele gaza natale capodanno")).into_iter().collect())
}

/// Un articolo nella sua lingua e, se c'è, nella traduzione: basta che una delle due letture somigli
struct Lettura {
    lingua: String,
    titolo: Vec<String>,
    corpo: Vec<String>,
}

fn prodotto(a: &HashMap<&str, f64>, b: &HashMap<&str, f64>) -> f64 {
    let (a, b) = if a.len() < b.len() { (a, b) } else { (b, a) };
    a.iter().map(|(p, x)| x * b.get(p).copied().unwrap_or(0.0)).sum()
}

/// Indici degli articoli, gruppo per gruppo. `v` è in ordine di data.
pub fn raggruppa(v: &[Articolo]) -> Vec<Vec<usize>> {
    let letture: Vec<Vec<Lettura>> = v
        .iter()
        .map(|a| {
            let mut l = vec![Lettura { lingua: a.lingua.clone(), titolo: radici(&super::luoghi::dintorni(&a.titolo)), corpo: radici(&super::testo::senza_coda(&a.sommario).chars().take(220).collect::<String>()) }];
            if !a.tradotto.is_empty() {
                // Con la traduzione, le testate straniere entrano nella stessa storia di quelle italiane
                l.push(Lettura { lingua: "it".into(), titolo: radici(&super::luoghi::dintorni(&a.tradotto)), corpo: vec![] });
            }
            l
        })
        .collect();
    let mut df: HashMap<&str, f64> = HashMap::new();
    for l in &letture {
        let s: HashSet<&str> = l.iter().flat_map(|x| x.titolo.iter().chain(&x.corpo)).map(|x| x.as_str()).collect();
        for p in s {
            *df.entry(p).or_default() += 1.0;
        }
    }
    // Con pochi articoli le frequenze non dicono nulla: si parte da un archivio immaginario
    let n = v.len() as f64 + 200.0;
    let idf = |p: &str| (n / (1.0 + df.get(p).copied().unwrap_or(0.0) + if frequenti().contains(p) { 24.0 } else { 0.0 })).ln().max(0.1);
    let pesi: Vec<Vec<(&str, HashMap<&str, f64>)>> = letture
        .iter()
        .map(|l| {
            l.iter()
                .map(|x| {
                    let mut m: HashMap<&str, f64> = HashMap::new();
                    for p in &x.corpo {
                        m.insert(p, 0.3 * idf(p));
                    }
                    for p in &x.titolo {
                        m.insert(p, idf(p));
                    }
                    let norma = m.values().map(|x| x * x).sum::<f64>().sqrt().max(1e-9);
                    m.values_mut().for_each(|x| *x /= norma);
                    (x.lingua.as_str(), m)
                })
                .collect()
        })
        .collect();
    let somiglia = |i: usize, j: usize| {
        let mut s: f64 = 0.0;
        for (la, a) in &pesi[i] {
            for (lb, b) in &pesi[j] {
                if la == lb {
                    s = s.max(prodotto(a, b));
                }
            }
        }
        // Due terremoti o due scioperi in regioni diverse sono due fatti, anche con le stesse parole
        if !v[i].regione.is_empty() && !v[j].regione.is_empty() && v[i].regione != v[j].regione {
            s *= if !v[i].luogo.is_empty() && !v[j].luogo.is_empty() { 0.35 } else { 0.55 };
        }
        s
    };
    let mut gruppi: Vec<Gruppo> = vec![];
    // Per ogni parola del titolo, gli articoli che la contengono
    let mut indice: HashMap<&str, Vec<usize>> = HashMap::new();
    let mut di: Vec<usize> = Vec::with_capacity(v.len());
    for i in 0..v.len() {
        let mut comuni: HashMap<usize, usize> = HashMap::new();
        let parole: HashSet<&str> = letture[i].iter().flat_map(|l| &l.titolo).map(|x| x.as_str()).collect();
        for p in parole {
            let l = indice.entry(p).or_default();
            for &j in l.iter().rev().take(150) {
                *comuni.entry(j).or_default() += 1;
            }
            l.push(i);
        }
        let mut voti: HashMap<usize, f64> = HashMap::new();
        for (j, c) in comuni {
            if c < 2 || v[i].data - gruppi[di[j]].ultimo > FINESTRA {
                continue;
            }
            let m = voti.entry(di[j]).or_default();
            *m = m.max(somiglia(i, j));
        }
        let scelto = voti.into_iter().filter(|x| x.1 >= SOGLIA).max_by(|a, b| a.1.total_cmp(&b.1).then(b.0.cmp(&a.0))).map(|x| x.0).filter(|&g| {
            // Contro le catene: deve somigliare anche al resto del gruppo, non a un solo articolo.
            // Le testate di un'altra lingua non fanno media.
            let s: Vec<f64> = gruppi[g].art.iter().filter(|&&j| pesi[i].iter().any(|a| pesi[j].iter().any(|b| a.0 == b.0))).map(|&j| somiglia(i, j)).collect();
            s.iter().sum::<f64>() / s.len().max(1) as f64 >= SOGLIA * 0.6
        });
        let g = scelto.unwrap_or_else(|| {
            gruppi.push(Gruppo { art: vec![], ultimo: 0 });
            gruppi.len() - 1
        });
        gruppi[g].art.push(i);
        gruppi[g].ultimo = gruppi[g].ultimo.max(v[i].data);
        di.push(g);
    }
    unisci(v, &letture, &pesi, gruppi.into_iter().map(|g| g.art).collect())
}

/// Seconda passata. I primi articoli su un fatto usano parole diverse e aprono storie separate;
/// quando ognuna ha più versioni, le parole in comune emergono e le storie si riuniscono.
fn unisci<'a>(v: &[Articolo], letture: &'a [Vec<Lettura>], pesi: &[Vec<(&'a str, HashMap<&'a str, f64>)>], g: Vec<Vec<usize>>) -> Vec<Vec<usize>> {
    struct Nucleo<'a> {
        medio: HashMap<&'a str, f64>,
        titolo: HashSet<&'a str>,
        regione: String,
        luoghi: HashSet<String>,
        da: i64,
        a: i64,
    }
    let nuclei: Vec<Nucleo> = g
        .iter()
        .map(|x| {
            let mut m: HashMap<&str, f64> = HashMap::new();
            for (_, p) in x.iter().flat_map(|&i| pesi[i].iter().filter(|p| p.0 == "it")) {
                for (k, w) in p {
                    *m.entry(k).or_default() += w;
                }
            }
            let norma = m.values().map(|x| x * x).sum::<f64>().sqrt().max(1e-9);
            m.values_mut().for_each(|x| *x /= norma);
            Nucleo {
                medio: m,
                titolo: x.iter().flat_map(|&i| letture[i].iter().filter(|l| l.lingua == "it").flat_map(|l| l.titolo.iter().map(|s| s.as_str()))).collect(),
                regione: piu_frequente(x.iter().map(|&i| v[i].regione.as_str())),
                luoghi: x.iter().map(|&i| v[i].luogo.clone()).filter(|l| !l.is_empty()).collect(),
                da: x.iter().map(|&i| v[i].data).min().unwrap_or(0),
                a: x.iter().map(|&i| v[i].data).max().unwrap_or(0),
            }
        })
        .collect();
    let mut indice: HashMap<&str, Vec<usize>> = HashMap::new();
    let mut coppie: Vec<(f64, usize, usize)> = vec![];
    for (i, n) in nuclei.iter().enumerate() {
        let mut comuni: HashMap<usize, usize> = HashMap::new();
        for p in &n.titolo {
            let l = indice.entry(p).or_default();
            for &j in l.iter().rev().take(120) {
                *comuni.entry(j).or_default() += 1;
            }
            l.push(i);
        }
        for (j, c) in comuni {
            let m = &nuclei[j];
            if c < 2 || n.da - m.a > FINESTRA || m.da - n.a > FINESTRA {
                continue;
            }
            let mut s = prodotto(&n.medio, &m.medio);
            if !n.regione.is_empty() && !m.regione.is_empty() {
                // Stesso posto e stesse parole: quasi certamente lo stesso fatto
                s *= if n.regione != m.regione { 0.35 } else if !n.luoghi.is_disjoint(&m.luoghi) { 1.3 } else { 1.0 };
            }
            if s >= UNIONE {
                coppie.push((s, j, i));
            }
        }
    }
    coppie.sort_by(|a, b| b.0.total_cmp(&a.0).then((a.1, a.2).cmp(&(b.1, b.2))));
    let mut capo: Vec<usize> = (0..g.len()).collect();
    let mut g = g;
    fn trova(c: &[usize], mut i: usize) -> usize {
        while c[i] != i {
            i = c[i];
        }
        i
    }
    for (_, a, b) in coppie {
        let (a, b) = (trova(&capo, a), trova(&capo, b));
        if a == b {
            continue;
        }
        // Contro le catene: i due gruppi interi, non solo i loro pezzi, devono somigliarsi
        let campione = |x: &Vec<usize>| x.iter().copied().take(12).collect::<Vec<_>>();
        let (x, y) = (campione(&g[a]), campione(&g[b]));
        let mut t = 0.0;
        for &i in &x {
            for &j in &y {
                t += pesi[i].iter().flat_map(|p| pesi[j].iter().filter(move |q| p.0 == q.0).map(move |q| prodotto(&p.1, &q.1))).fold(0.0, f64::max);
            }
        }
        if t / ((x.len() * y.len()) as f64) < 0.17 {
            continue;
        }
        let (a, b) = (a.min(b), a.max(b));
        let mut altri = std::mem::take(&mut g[b]);
        g[a].append(&mut altri);
        g[a].sort_unstable();
        capo[b] = a;
    }
    g.retain(|x| !x.is_empty());
    g
}

fn piu_frequente<'a>(i: impl Iterator<Item = &'a str>) -> String {
    let mut c: Vec<(&str, usize)> = vec![];
    for x in i.filter(|x| !x.is_empty()) {
        match c.iter_mut().find(|y| y.0 == x) {
            Some(y) => y.1 += 1,
            None => c.push((x, 1)),
        }
    }
    // A parità vince il primo
    let m = c.iter().map(|x| x.1).max().unwrap_or(0);
    c.into_iter().find(|x| x.1 == m).map(|x| x.0.to_string()).unwrap_or_default()
}

pub struct Gusti<'a> {
    pub regioni: &'a [String],
    /// Già semplificate (minuscole, senza accenti)
    pub parole: Vec<String>,
    pub escluse: Vec<String>,
    pub lette: HashSet<String>,
}

pub fn costruisci(v: &[Articolo], ora: i64, g: &Gusti) -> Vec<Storia> {
    let mut r: Vec<Storia> = raggruppa(v)
        .into_iter()
        .filter_map(|ix| {
            let a: Vec<&Articolo> = ix.iter().map(|&i| &v[i]).collect();
            let testo = super::testo::semplice(&a.iter().map(|x| format!(" {} {}", x.titolo, x.sommario)).collect::<String>());
            let trova = |p: &String| testo.match_indices(p.as_str()).any(|(i, _)| !testo[..i].ends_with(|c: char| c.is_alphanumeric()));
            if g.escluse.iter().any(trova) {
                return None;
            }
            // Il titolo di chi pesa di più; mai tagliato, e mai il comunicato di un ente se c'è una testata.
            // A parità, quello con il sommario e poi il più recente.
            let capo = a.iter().max_by_key(|x| (x.lingua == "it", !tronco(&x.titolo), x.testata != "INGV", x.peso, !x.sommario.is_empty(), x.data))?;
            // Il sommario intero più vicino al titolo; uno tagliato solo se non c'è altro
            let sommario = std::iter::once(capo).chain(a.iter().rev().filter(|x| x.lingua == capo.lingua && x.testata != "INGV")).map(|x| senza_coda(&x.sommario)).filter(|s| s.chars().count() >= 60 && !tronco(s)).chain(std::iter::once(senza_coda(&capo.sommario))).chain(a.iter().map(|x| senza_coda(&x.sommario))).find(|s| !s.is_empty()).unwrap_or("").to_string();
            let mut viste: HashMap<&str, i64> = HashMap::new();
            for x in &a {
                let p = viste.entry(&x.testata).or_default();
                *p = (*p).max(x.peso);
            }
            let testate = viste.len();
            let tema = piu_frequente(a.iter().map(|x| x.tema.as_str()));
            let regione = piu_frequente(a.iter().map(|x| x.regione.as_str()));
            let dove = a.iter().find(|x| !x.luogo.is_empty() && (regione.is_empty() || x.regione == regione));
            let (inizio, data) = (a.first()?.data, a.iter().map(|x| x.data).max()?);
            let seguita = g.regioni.contains(&regione) && !regione.is_empty() || g.parole.iter().any(trova);
            // Più testate, più importanza; l'Italia davanti; dimezza ogni sei ore
            let peso: f64 = viste.values().map(|&p| 0.4 + 0.3 * p as f64).sum();
            let eta = (ora - data).max(0) as f64 / 3600.0;
            let frivola = if tema == "gossip" || tema == "sport" { 0.6 } else { 1.0 };
            let punti = peso.powf(1.15) * 0.5f64.powf(eta / 6.0) * if tema == "mondo" { 1.0 } else { 1.35 } * if seguita { 1.4 } else { 1.0 } * frivola;
            let recenti = a.iter().filter(|x| ora - x.data < 5400).map(|x| x.testata.as_str()).collect::<HashSet<_>>().len();
            let mut versioni: Vec<Versione> = a.iter().rev().map(|x| Versione { id: x.id.clone(), testata: x.testata.clone(), titolo: x.titolo.clone(), data: x.data, lingua: x.lingua.clone() }).collect();
            versioni.truncate(40);
            Some(Storia {
                id: a[0].id.clone(),
                titolo: if capo.tradotto.is_empty() { capo.titolo.clone() } else { capo.tradotto.clone() },
                originale: if capo.tradotto.is_empty() { String::new() } else { capo.titolo.clone() },
                sommario,
                tema,
                luogo: dove.map(|x| x.luogo.clone()).unwrap_or_default(),
                lat: dove.map(|x| x.lat).unwrap_or(0.0),
                lon: dove.map(|x| x.lon).unwrap_or(0.0),
                regione,
                lingua: capo.lingua.clone(),
                inizio,
                data,
                testate,
                punti,
                calda: recenti >= 3 && ora - inizio < 4 * 3600,
                seguita,
                letta: a.iter().any(|x| g.lette.contains(&x.id)),
                versioni,
                sentinelle: vec![],
                filo: String::new(),
            })
        })
        .collect();
    r.sort_by(|a, b| b.punti.total_cmp(&a.punti).then(b.data.cmp(&a.data)));
    r
}

#[cfg(test)]
mod prove {
    use super::*;
    pub fn art(n: usize, testata: &str, titolo: &str, sommario: &str) -> Articolo {
        let regione = super::super::luoghi::trova(titolo, sommario, "cronaca", "").map(|l| l.regione).or_else(|| super::super::luoghi::regione_nel_testo(titolo).map(String::from)).unwrap_or_default();
        Articolo { regione, id: format!("a{n}"), testata: testata.into(), titolo: titolo.into(), sommario: sommario.into(), link: format!("https://x/{n}"), data: 1_000_000 + n as i64 * 60, tema: "cronaca".into(), lingua: "it".into(), peso: 2, ..Default::default() }
    }
    #[test]
    fn stesso_fatto() {
        // Ogni riga: numero del fatto e titolo. Titoli scritti per la prova.
        let casi: &[(usize, &str, &str)] = &[
            (1, "Neve sull'Appennino, chiusa l'A1 tra Barberino e Pian del Voglio", "Mezzi pesanti fermi, code di chilometri"),
            (2, "Manovra, il voto finale del Senato slitta al 28 dicembre", ""),
            (1, "Bufera di neve, A1 chiusa in Appennino: tir bloccati", "Autostrada chiusa tra Barberino e Pian del Voglio"),
            (3, "Terremoto ai Campi Flegrei, scossa di magnitudo 2.4", "Avvertita a Pozzuoli"),
            (2, "Senato, slitta il voto finale sulla manovra", "La fiducia attesa dopo Natale"),
            (4, "Incendio in un capannone a Monza, evacuate due palazzine", ""),
            (3, "Campi Flegrei, nuova scossa: magnitudo 2.4 a Pozzuoli", ""),
            (5, "Terremoto in Calabria, scossa di magnitudo 3.1 al largo di Tropea", ""),
            (1, "Autostrada A1 chiusa per neve in Appennino, code e disagi", ""),
            (6, "Incendio in un appartamento a Bari, muore un anziano", ""),
            (4, "Monza, capannone in fiamme: evacuate due palazzine", ""),
            (7, "Roma, sciopero dei mezzi: gli orari di metro e bus", ""),
            (8, "Milano, sciopero dei mezzi il 10 gennaio: orari e fasce garantite", ""),
            (9, "Juventus-Inter 2-1, decide un gol nel recupero", ""),
            (9, "La Juventus batte l'Inter 2-1 con un gol nel recupero", ""),
            (10, "Il governo approva il decreto sulle carceri", ""),
            (11, "Il governo approva il decreto sulle liste d'attesa", ""),
        ];
        let v: Vec<Articolo> = casi.iter().enumerate().map(|(i, c)| art(i, &format!("T{i}"), c.1, c.2)).collect();
        let g = raggruppa(&v);
        for x in &g {
            let f: HashSet<usize> = x.iter().map(|&i| casi[i].0).collect();
            assert!(f.len() == 1, "mescolati: {:?}", x.iter().map(|&i| casi[i].1).collect::<Vec<_>>());
        }
        let uno = g.iter().find(|x| x.contains(&0)).unwrap();
        assert_eq!(uno.len(), 3, "l'A1 deve essere una storia sola");
        assert!(g.len() <= 13, "troppi gruppi: {}", g.len());
    }
    #[test]
    fn storie_riunite() {
        // Fatti inventati, con le differenze di parole viste nei titoli veri
        let casi: &[(usize, &str, &str)] = &[
            (1, "Incendio in una casa di riposo nel Comasco, tre morti", "Le fiamme nella notte a Cabiate, indagini sulle cause"),
            (1, "Rogo in una casa di riposo a Cabiate, tre vittime", "Incendio nella notte nella struttura per anziani"),
            (1, "Incendio in residenza per anziani nel Comasco, salite a tre le vittime", "Il rogo a Cabiate, evacuati gli altri ospiti"),
            (1, "Como, incendio nella residenza per anziani: tre le vittime", "Fiamme a Cabiate"),
            (2, "Uccisa a coltellate in strada a Pescara, fermato il padre", "La vittima aveva 22 anni"),
            (2, "Ragazza di 22 anni uccisa a coltellate in strada nel Pescarese, sospetti sul padre", ""),
            (2, "Pescara, 22enne uccisa in strada dal padre a coltellate", "L'uomo è stato fermato"),
            (3, "Incendio in un deposito di Lecco, nessun ferito", ""),
            (4, "Accoltellato in strada a Teramo, è grave", "Lite tra due uomini"),
            (5, "Anziani truffati nel Comasco, due arresti", "Si fingevano carabinieri"),
        ];
        let v: Vec<Articolo> = casi.iter().enumerate().map(|(i, c)| art(i, &format!("T{i}"), c.1, c.2)).collect();
        let g = raggruppa(&v);
        for x in &g {
            assert!(x.iter().map(|&i| casi[i].0).collect::<HashSet<_>>().len() == 1, "mescolati: {:?}", x.iter().map(|&i| casi[i].1).collect::<Vec<_>>());
        }
        assert_eq!(g.len(), 5, "{:?}", g.iter().map(|x| x.iter().map(|&i| casi[i].1).collect::<Vec<_>>()).collect::<Vec<_>>());
    }
    #[test]
    fn titolo_e_sommario_interi() {
        let mut v = vec![art(0, "INGV", "Evento sismico ai Campi Flegrei e comunicato di sciame", "Dalle ore locali 22:31 è in corso uno sciame sismico nell'area, sono stati ... Read More"), art(1, "A", "Campi Flegrei, sciame sismico in corso: scossa di magnitudo...", ""), art(2, "B", "Sciame sismico ai Campi Flegrei, scossa avvertita a Pozzuoli", "La scossa più forte è stata sentita in tutta l'area, nessun danno segnalato.")];
        v[0].peso = 3;
        let s = costruisci(&v, 1_000_500, &Gusti { regioni: &[], parole: vec![], escluse: vec![], lette: HashSet::new() });
        assert_eq!(s.len(), 1);
        assert!(s[0].titolo.starts_with("Sciame sismico") && s[0].sommario.starts_with("La scossa"));
    }
    #[test]
    fn stranieri_tradotti() {
        let mut v = vec![art(0, "A", "Kiev, colloqui sulla tregua: primo scambio di proposte", ""), art(1, "BBC", "Ceasefire talks resume in Kyiv as sides trade proposals", "")];
        v[1].lingua = "en".into();
        assert_eq!(raggruppa(&v).len(), 2);
        v[1].tradotto = "Kiev, riprendono i colloqui sulla tregua con uno scambio di proposte".into();
        assert_eq!(raggruppa(&v).len(), 1);
        // Chi non è ancora tradotto resta con la versione originale
        v.push(art(2, "Guardian", "Kyiv hosts ceasefire talks as sides trade proposals", ""));
        v[2].lingua = "en".into();
        assert_eq!(raggruppa(&v).len(), 1);
    }
    #[test]
    fn importanza_e_gusti() {
        let mut v = vec![art(0, "A", "Neve sull'Appennino, chiusa l'autostrada", ""), art(1, "B", "Autostrada chiusa in Appennino per neve", "Dettagli"), art(2, "C", "Sagra del torrone a Cremona", ""), art(3, "D", "Oroscopo del giorno, le stelle di oggi", "")];
        v[2].regione = "Lombardia".into();
        let gu = Gusti { regioni: &["Lombardia".into()], parole: vec![], escluse: vec!["oroscopo".into()], lette: HashSet::new() };
        let s = costruisci(&v, 1_000_500, &gu);
        assert_eq!(s.len(), 2);
        assert_eq!((s[0].testate, s[0].sommario.as_str()), (2, "Dettagli"));
        assert!(s[1].seguita && !s[0].seguita);
    }
}
