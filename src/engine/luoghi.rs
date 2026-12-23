//! Dove è successo: riconosce comuni, regioni e Paesi nei titoli.
use std::collections::HashMap;
use std::sync::OnceLock;

#[derive(Clone, Debug, PartialEq)]
pub struct Luogo {
    pub nome: String,
    /// Vuota per i luoghi fuori dall'Italia
    pub regione: String,
    pub lat: f64,
    pub lon: f64,
}

struct Comune {
    l: Luogo,
    capoluogo: bool,
}
struct Carta {
    comuni: HashMap<String, Comune>,
    regioni: Vec<&'static str>,
    mondo: HashMap<String, Luogo>,
}

/// Comuni che sono anche parole o nomi comuni: contano solo se il testo dice "a …", "di …"
const AMBIGUI: &[&str] = &["Fermo", "Massa", "Prato", "Potenza", "Lecco", "Como", "Lodi", "Enna", "Trani", "Asti", "Siena", "Carrara", "Andria", "Imperia", "Cesena", "Latina", "Matera"];
/// Mai: troppo spesso sono altro
const ESCLUSI: &[&str] = &["Vita", "Sale", "Rivoli", "Lula", "Trump", "Paese", "Mira", "Lei", "Re", "Dro", "Ne", "Santa Lucia", "Natale", "Meta", "Capo", "Porto", "Santo Stefano", "Bene", "Riva", "Corte", "Ala", "Lago", "Campo", "Marano", "Ultimo", "Tempo", "Premier", "Scala", "Torre", "Fiume", "Calcio", "Moncalvo", "Rho", "Costa", "Venere", "Donato", "Marino", "Leonessa", "Vittoria", "Pace", "Valle", "Salve", "Mese", "Arena", "Rosa", "Bianchi", "Gallo", "Cervo", "Villa", "Castello", "San Marino", "Palma", "Martina", "Bella", "Verdi", "Alba", "Aurora", "Italia", "Europa"];

fn carta() -> &'static Carta {
    static C: OnceLock<Carta> = OnceLock::new();
    C.get_or_init(|| {
        let regioni: Vec<&str> = include_str!("../../assets/regioni.txt").lines().collect();
        let mut comuni: HashMap<String, Comune> = HashMap::new();
        for r in include_str!("../../assets/comuni.tsv").lines() {
            let c: Vec<&str> = r.split('\t').collect();
            let [nome, reg, lat, lon, cap] = c[..] else { continue };
            let capoluogo = cap == "1";
            if ESCLUSI.contains(&nome) {
                continue;
            }
            let regione = regioni[reg.parse::<usize>().unwrap_or(0)].to_string();
            let nomi: &[&str] = match nome {
                "Reggio di Calabria" => &["Reggio Calabria", "Reggio di Calabria"],
                "Reggio nell'Emilia" => &["Reggio Emilia", "Reggio nell'Emilia"],
                _ => &[nome],
            };
            for n in nomi {
                let l = Luogo { nome: nomi[0].into(), regione: regione.clone(), lat: lat.parse().unwrap_or(0.0), lon: lon.parse().unwrap_or(0.0) };
                // Omonimi (Samone, Livo…): resta il primo, ma mai al posto di un capoluogo
                if capoluogo || !comuni.contains_key(*n) {
                    comuni.insert(n.to_string(), Comune { l, capoluogo });
                }
            }
        }
        for (n, lat, lon) in [("Campi Flegrei", 40.83, 14.14), ("Vesuvio", 40.82, 14.43), ("Etna", 37.75, 14.99), ("Stromboli", 38.79, 15.21), ("Lampedusa", 35.5, 12.6), ("Ischia", 40.73, 13.9)] {
            let regione = if ["Etna", "Stromboli", "Lampedusa"].contains(&n) { "Sicilia" } else { "Campania" };
            comuni.insert(n.into(), Comune { l: Luogo { nome: n.into(), regione: regione.into(), lat, lon }, capoluogo: true });
        }
        let mut mondo = HashMap::new();
        for r in include_str!("../../assets/mondo.tsv").lines() {
            let c: Vec<&str> = r.split('|').collect();
            let [nome, parole, lat, lon] = c[..] else { continue };
            for p in parole.split(',') {
                mondo.insert(p.to_string(), Luogo { nome: nome.into(), regione: String::new(), lat: lat.parse().unwrap_or(0.0), lon: lon.parse().unwrap_or(0.0) });
            }
        }
        Carta { comuni, regioni, mondo }
    })
}

pub fn regioni() -> &'static [&'static str] {
    &carta().regioni
}
pub fn capoluoghi() -> String {
    carta().comuni.iter().filter(|c| c.1.capoluogo).map(|c| c.0.as_str()).chain(carta().regioni.iter().copied()).collect::<Vec<_>>().join(" ")
}
pub fn comune(nome: &str) -> Option<&'static Luogo> {
    carta().comuni.get(nome).map(|c| &c.l)
}

/// Parole con la parola che le precede. Gli apostrofi separano ("dell'Aquila" -> dell, Aquila)
/// tranne quando fanno parte del nome ("L'Aquila").
fn parole(t: &str) -> Vec<(String, bool)> {
    let t = t.replace('’', "'").replace("dell'Aquila", "di L_Aquila").replace("dall'Aquila", "da L_Aquila").replace("nell'Aquila", "in L_Aquila").replace("all'Aquila", "a L_Aquila").replace("L'Aquila", "L_Aquila").replace(" l'Aquila", " L_Aquila");
    let mut v = vec![];
    let mut inizio = true;
    for p in t.split_whitespace() {
        let mut resto = p;
        while !resto.is_empty() {
            let fine = resto.find(|c: char| !(c.is_alphanumeric() || c == '_' || c == '-')).unwrap_or(resto.len());
            if fine > 0 {
                v.push((resto[..fine].replace('_', "'"), inizio));
                inizio = false;
            }
            let Some(c) = resto[fine..].chars().next() else { break };
            if ".:!?\"«“|".contains(c) {
                inizio = true;
            }
            resto = &resto[fine + c.len_utf8()..];
        }
    }
    v
}

const DOPO: &[&str] = &["a", "ad", "di", "da", "in", "tra", "e", "per", "verso", "vicino"];
/// "via Roma", "Banca di Asti", "Inter-Torino": non è il luogo del fatto
const NON_DOPO: &[&str] = &["via", "viale", "piazza", "corso", "largo", "università", "banca", "tribunale"];

const DINTORNI: &str = "Comasco:Como Pescarese:Pescara Milanese:Milano Torinese:Torino Bergamasco:Bergamo Bresciano:Brescia Varesotto:Varese Pavese:Pavia Cremonese:Cremona Mantovano:Mantova Lecchese:Lecco Lodigiano:Lodi Novarese:Novara Vercellese:Vercelli Cuneese:Cuneo Astigiano:Asti Alessandrino:Alessandria Biellese:Biella Genovese:Genova Savonese:Savona Imperiese:Imperia Spezzino:La_Spezia Veronese:Verona Padovano:Padova Vicentino:Vicenza Trevigiano:Treviso Veneziano:Venezia Bellunese:Belluno Udinese:Udine Pordenonese:Pordenone Triestino:Trieste Goriziano:Gorizia Bolognese:Bologna Modenese:Modena Reggiano:Reggio_Emilia Parmense:Parma Piacentino:Piacenza Ferrarese:Ferrara Ravennate:Ravenna Riminese:Rimini Forlivese:Forlì Fiorentino:Firenze Pisano:Pisa Senese:Siena Aretino:Arezzo Grossetano:Grosseto Livornese:Livorno Pistoiese:Pistoia Pratese:Prato Perugino:Perugia Ternano:Terni Anconetano:Ancona Maceratese:Macerata Pesarese:Pesaro Ascolano:Ascoli_Piceno Viterbese:Viterbo Reatino:Rieti Frusinate:Frosinone Aquilano:L'Aquila Teramano:Teramo Chietino:Chieti Casertano:Caserta Napoletano:Napoli Salernitano:Salerno Beneventano:Benevento Barese:Bari Leccese:Lecce Foggiano:Foggia Brindisino:Brindisi Tarantino:Taranto Potentino:Potenza Materano:Matera Cosentino:Cosenza Catanzarese:Catanzaro Reggino:Reggio_Calabria Vibonese:Vibo_Valentia Crotonese:Crotone Messinese:Messina Catanese:Catania Palermitano:Palermo Siracusano:Siracusa Ragusano:Ragusa Trapanese:Trapani Agrigentino:Agrigento Nisseno:Caltanissetta Ennese:Enna Cagliaritano:Cagliari Sassarese:Sassari Nuorese:Nuoro Salento:Lecce Cilento:Salerno Brianza:Monza";

/// "nel Comasco" diventa "a Como": serve al luogo e a riconoscere due titoli sullo stesso fatto
pub fn dintorni(t: &str) -> String {
    static D: OnceLock<HashMap<&'static str, String>> = OnceLock::new();
    let d = D.get_or_init(|| DINTORNI.split(' ').filter_map(|x| x.split_once(':')).map(|(a, b)| (a, b.replace('_', " "))).collect());
    let mut o: Vec<String> = vec![];
    for p in t.replace("nell'", "nel ").replace("nell’", "nel ").split(' ') {
        let nudo = p.trim_end_matches(|c: char| !c.is_alphanumeric());
        match d.get(nudo).filter(|_| o.last().is_some_and(|x| ["nel", "in"].contains(&x.to_lowercase().as_str()))) {
            Some(c) => {
                o.pop();
                o.push(format!("a {c}{}", &p[nudo.len()..]));
            }
            None => o.push(p.into()),
        }
    }
    o.join(" ")
}

fn italia(t: &str) -> Option<Luogo> {
    let c = carta();
    let t = &dintorni(t);
    let p = parole(t);
    let mut migliore: Option<(i32, Luogo)> = None;
    for i in 0..p.len() {
        if !p[i].0.starts_with(|c: char| c.is_uppercase()) {
            continue;
        }
        for n in (1..=4.min(p.len() - i)).rev() {
            let nome = p[i..i + n].iter().map(|x| x.0.as_str()).collect::<Vec<_>>().join(" ");
            let Some(k) = c.comuni.get(&nome) else { continue };
            let prima = if i > 0 && !p[i].1 { p[i - 1].0.to_lowercase() } else { String::new() };
            if NON_DOPO.contains(&prima.as_str()) {
                break;
            }
            let prep = DOPO.contains(&prima.as_str());
            // "Roma, incendio…": luogo a inizio titolo seguito da virgola o due punti
            let apre = p[i].1 && t.replace('’', "'").find(&nome).is_some_and(|a| t.replace('’', "'")[a + nome.len()..].starts_with([',', ':']));
            let punti = match (k.capoluogo, AMBIGUI.contains(&nome.as_str())) {
                (true, false) => 2 + prep as i32 * 2 + apre as i32 * 2,
                (true, true) if prep || apre => 3,
                (false, _) if (prep && prima != "e" && prima != "per" || apre) && nome.chars().count() >= 5 => 3 + (n > 1) as i32,
                _ => 0,
            };
            if punti > 0 && migliore.as_ref().is_none_or(|m| punti > m.0) {
                migliore = Some((punti, k.l.clone()));
            }
            break;
        }
    }
    migliore.map(|m| m.1)
}

/// Regione nominata nel testo
pub fn regione_nel_testo(t: &str) -> Option<&'static str> {
    let u = t.replace('’', "'");
    carta().regioni.iter().copied().find(|r| {
        let mut base = vec![*r];
        match *r {
            "Trentino-Alto Adige" => base.extend(["Trentino", "Alto Adige"]),
            "Friuli-Venezia Giulia" => base.extend(["Friuli", "Friuli Venezia Giulia"]),
            "Emilia-Romagna" => base.extend(["Emilia Romagna", "Romagna"]),
            _ => {}
        }
        base.iter().any(|b| {
            u.match_indices(b).any(|(i, _)| {
                let d = u[i + b.len()..].chars().next();
                let p = u[..i].chars().next_back();
                !d.is_some_and(|c| c.is_alphanumeric()) && !p.is_some_and(|c| c.is_alphanumeric())
            })
        })
    })
}

fn mondo(t: &str) -> Option<Luogo> {
    let c = carta();
    let p = parole(t);
    let mut generico = None;
    for i in 0..p.len() {
        for n in (1..=3.min(p.len() - i)).rev() {
            let nome = p[i..i + n].iter().map(|x| x.0.as_str()).collect::<Vec<_>>().join(" ");
            // "in" e "us" minuscoli non sono luoghi: il confronto distingue le maiuscole
            if let Some(l) = c.mondo.get(&nome) {
                // Stati Uniti e Bruxelles compaiono ovunque: valgono se non c'è un posto più preciso
                if l.nome == "Stati Uniti" || l.nome == "Bruxelles" {
                    generico.get_or_insert(l.clone());
                } else {
                    return Some(l.clone());
                }
                break;
            }
        }
    }
    generico
}

/// `regione`: quella della fonte, se è locale
pub fn trova(titolo: &str, sommario: &str, tema: &str, regione: &str) -> Option<Luogo> {
    if tema == "mondo" {
        return mondo(titolo).or_else(|| mondo(sommario));
    }
    // Nello sport le città sono quasi sempre squadre
    if tema == "sport" || tema == "gossip" {
        return None;
    }
    let ok = |l: &Luogo| regione.is_empty() || l.regione == regione;
    italia(titolo).filter(ok).or_else(|| italia(sommario).filter(ok))
}

#[cfg(test)]
mod prove {
    use super::*;
    fn n(t: &str) -> String {
        trova(t, "", "cronaca", "").map(|l| l.nome).unwrap_or_default()
    }
    #[test]
    fn italiani() {
        assert_eq!(n("Incendio in un capannone a Sesto San Giovanni"), "Sesto San Giovanni");
        assert_eq!(n("Roma, chiusa la metro"), "Roma");
        assert_eq!(n("Rapina in via Roma, due arresti"), "");
        assert_eq!(n("Terremoto all'Aquila, gente in strada"), "L'Aquila");
        assert_eq!(n("Terremoto nel centro dell’Aquila"), "L'Aquila");
        assert_eq!(n("Fermo del sospettato dopo la fuga"), "");
        assert_eq!(n("Sfida tra Potenza e resistenza"), "Potenza");
        assert_eq!(n("Esplosione a Reggio Calabria"), "Reggio Calabria");
        assert_eq!(n("Sciame sismico ai Campi Flegrei"), "Campi Flegrei");
        assert_eq!(n("Incendio in una casa di riposo nel Comasco, tre morti"), "Como");
        assert_eq!(n("Frana nell'Aquilano: strada chiusa"), "L'Aquila");
        assert_eq!(n("Vita da pendolare: la storia di Marco"), "");
        assert!(trova("Il Napoli batte il Torino", "", "sport", "").is_none());
        assert!(trova("Da Milano a casa", "", "cronaca", "Lazio").is_none());
    }
    #[test]
    fn regioni_e_mondo() {
        assert_eq!(regione_nel_testo("Allerta meteo in Emilia Romagna"), Some("Emilia-Romagna"));
        assert_eq!(regione_nel_testo("Marchetti eletto sindaco"), None);
        let m = |t: &str| trova(t, "", "mondo", "").map(|l| l.nome).unwrap_or_default();
        assert_eq!(m("Trump: accordo vicino su Gaza"), "Gaza");
        assert_eq!(m("Trump firma il decreto"), "Stati Uniti");
        assert_eq!(m("Storm hits us hard"), "");
        assert_eq!(m("Corea del Sud, arrestato l'ex presidente"), "Corea del Sud");
        assert_eq!(regioni().len(), 20);
    }
}
