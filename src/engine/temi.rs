//! Argomento di un articolo: dalla fonte, dalle etichette, dall'indirizzo o dalle parole.
use super::testo::semplice;

pub const TEMI: [&str; 9] = ["cronaca", "politica", "mondo", "cyber", "emergenze", "economia", "tecnologia", "sport", "gossip"];

/// Prevalgono anche sull'argomento della fonte: una truffa via SMS è cyber anche se sta in Cronaca
const CYBER: &[&str] = &["hacker", "ransomware", "phishing", "smishing", "malware", "cyber", "attacco informatico", "attacchi informatici", "data breach", "spyware", "ddos", "vulnerabilita critica", "truffa online", "truffe online", "polizia postale", "furto di dati", "dati rubati", "deepfake", "csirt", "zero-day", "botnet"];
const EMERGENZE: &[&str] = &["terremoto", "scossa di", "scosse di", "sciame sismico", "allerta meteo", "allerta rossa", "allerta arancione", "allerta gialla", "alluvione", "esondazione", "esonda", "nubifragio", "frana ", "frane ", "valanga", "tsunami", "protezione civile", "incendio boschivo", "eruzione", "tromba d'aria", "bradisismo", "mareggiata", "maltempo", "earthquake"];

const VOCI: &[(&str, &[&str])] = &[
    ("sport", &["serie a", "serie b", "champions", "europa league", "coppa italia", "calcio", "gol ", "allenatore", "calciomercato", "formula 1", "motogp", "ferrari in pista", "tennis", "sinner", "atp", "wta", "ciclismo", "giro d'italia", "olimpi", "nba", "volley", "basket", "nazionale azzurra", "rugby", "mondiali", "slalom", "discesa libera", "juventus", "inter ", "milan "]),
    ("politica", &["governo", "meloni", "schlein", "parlamento", "senato", "montecitorio", "palazzo chigi", "ministro", "ministra", "premier", "mattarella", "quirinale", "elezioni", "referendum", "decreto", "manovra", "opposizione", "maggioranza", "fratelli d'italia", "forza italia", "salvini", "tajani", "conte ", "partito democratico", "consiglio dei ministri", "disegno di legge", "sondaggi", "deputat", "senator"]),
    ("mondo", &["ucraina", "putin", "zelensky", "trump", "gaza", "israele", "hamas", "casa bianca", "nato ", "russia", "cina", "iran", "medio oriente", "macron", "onu ", "unione europea", "parigi", "londra", "washington", "mosca", "pechino", "kiev", "stati uniti", "bruxelles"]),
    ("economia", &["borsa", "spread", "inflazione", "bce", "pil ", "bollette", "mercati ", "piazza affari", "tassi", "bitcoin", "stipendi", "pensioni", "inps", "benzina", "dazi", "bankitalia", "btp", "aziende", "industria", "export", "occupazione", "sindacati", "istat"]),
    ("tecnologia", &["intelligenza artificiale", "smartphone", "iphone", "android", "google", "openai", "chatgpt", "startup", "nasa", "spazio", "satellite", "scienziati", "ricercatori", "robot", "microsoft", "app ", "whatsapp"]),
    ("gossip", &["grande fratello", "isola dei famosi", "royal", "gossip", "influencer", "fidanzat", "matrimonio vip", "sanremo", "red carpet", "uomini e donne", "ballando con le stelle", "belen", "fedez", "ferragni", "temptation"]),
];

const ETICHETTE: &[(&str, &[&str])] = &[
    ("cyber", &["cybersecurity", "cybersicurezza", "sicurezza-informatica", "security"]),
    ("politica", &["politica", "politics"]),
    ("mondo", &["esteri", "estero", "mondo", "world", "europa", "internazionale"]),
    ("economia", &["economia", "finanza", "lavoro", "soldi", "business", "economy", "mercati"]),
    ("sport", &["sport", "calcio", "serie-a", "tennis", "motori-sport", "formula-1", "motogp"]),
    ("tecnologia", &["tecnologia", "tech", "scienza", "scienze", "science", "innovazione", "spazio"]),
    ("gossip", &["gossip", "spettacolo", "spettacoli", "vip", "people", "televisione", "tv", "lifestyle", "costume"]),
    ("cronaca", &["cronaca", "cronache", "italia", "attualita"]),
];

fn contiene(t: &str, voci: &[&str]) -> bool {
    // Inizio di parola: "cina" non deve trovarsi in "vicina"
    voci.iter().any(|v| t.match_indices(v).any(|(i, _)| !t[..i].ends_with(|c: char| c.is_alphanumeric())))
}

pub fn decidi(fonte: &str, titolo: &str, sommario: &str, categorie: &[String], link: &str) -> &'static str {
    let t = format!("{} ", semplice(titolo));
    let base = TEMI.iter().copied().find(|x| *x == fonte);
    if matches!(base, None | Some("cronaca" | "economia" | "politica" | "tecnologia")) {
        if contiene(&t, CYBER) {
            return "cyber";
        }
        if contiene(&t, EMERGENZE) {
            return "emergenze";
        }
    }
    if let Some(b) = base {
        return b;
    }
    // La parte dell'indirizzo senza il titolo: /2026/12/23/politica/...
    let mut pezzi: Vec<String> = link.split('/').skip(3).filter(|p| p.len() < 24).map(semplice).collect();
    pezzi.pop();
    pezzi.extend(categorie.iter().map(|c| semplice(c).replace(' ', "-")));
    // "Italia" e "Cronaca" sono etichette generiche: prima si guarda se c'è di meglio
    for (tema, v) in ETICHETTE {
        if pezzi.iter().any(|p| v.contains(&p.as_str())) && *tema != "cronaca" {
            return tema;
        }
    }
    let tutto = format!("{t}{} ", semplice(sommario));
    let conta = |v: &[&str]| v.iter().filter(|x| contiene(&t, &[x])).count() * 2 + v.iter().filter(|x| contiene(&tutto, &[x])).count();
    let m = VOCI.iter().map(|(n, v)| (conta(v), *n)).max_by_key(|x| x.0).unwrap();
    if m.0 >= 2 { m.1 } else { "cronaca" }
}

#[cfg(test)]
mod prove {
    use super::decidi;
    #[test]
    fn argomenti() {
        let d = |f: &str, t: &str| decidi(f, t, "", &[], "");
        assert_eq!(d("cronaca", "Falsi SMS dei corrieri, allarme phishing"), "cyber");
        assert_eq!(d("auto", "Scossa di terremoto in Calabria"), "emergenze");
        assert_eq!(d("auto", "Manovra, il governo pone la fiducia"), "politica");
        assert_eq!(d("auto", "Donna salvata da una vicina di casa"), "cronaca");
        assert_eq!(d("sport", "Maltempo, rinviata la partita"), "sport");
        assert_eq!(decidi("auto", "Titolo", "", &[], "https://x.it/2026/12/politica/titolo-lungo/"), "politica");
        assert_eq!(decidi("auto", "Titolo", "", &["Esteri".into()], "https://x.it/a"), "mondo");
    }
}
