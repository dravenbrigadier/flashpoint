//! Pulizia dei testi e parole significative.
use std::collections::HashSet;
use std::sync::OnceLock;

/// Riferimento HTML senza `&` e `;`: "agrave", "#39", "#x2019"
pub fn simbolo(e: &str) -> Option<String> {
    if let Some(n) = e.strip_prefix('#') {
        let c = match n.strip_prefix(['x', 'X']) {
            Some(h) => u32::from_str_radix(h, 16).ok()?,
            None => n.parse().ok()?,
        };
        // Alcuni siti usano ancora i codici di Windows
        let c = match c {
            0x91 | 0x92 => 0x2019,
            0x93 => 0x201C,
            0x94 => 0x201D,
            0x96 | 0x97 => 0x2013,
            0x85 => 0x2026,
            0x80 => 0x20AC,
            c => c,
        };
        return char::from_u32(c).map(|c| c.to_string());
    }
    Some(
        match e {
            "amp" => "&", "lt" => "<", "gt" => ">", "quot" => "\"", "apos" => "'", "nbsp" | "ensp" | "emsp" | "thinsp" => " ",
            "agrave" => "à", "egrave" => "è", "eacute" => "é", "igrave" => "ì", "ograve" => "ò", "ugrave" => "ù",
            "Agrave" => "À", "Egrave" => "È", "Eacute" => "É", "Igrave" => "Ì", "Ograve" => "Ò", "Ugrave" => "Ù",
            "aacute" => "á", "iacute" => "í", "oacute" => "ó", "uacute" => "ú", "ntilde" => "ñ", "ccedil" => "ç",
            "auml" => "ä", "ouml" => "ö", "uuml" => "ü", "Uuml" => "Ü", "Ouml" => "Ö", "euml" => "ë", "iuml" => "ï", "szlig" => "ß",
            "acirc" => "â", "ecirc" => "ê", "icirc" => "î", "ocirc" => "ô", "ucirc" => "û", "oslash" => "ø", "aring" => "å",
            "rsquo" | "lsquo" | "sbquo" => "’", "ldquo" | "bdquo" => "“", "rdquo" => "”", "laquo" => "«", "raquo" => "»",
            "ndash" | "mdash" => "–", "hellip" => "…", "euro" => "€", "pound" => "£", "deg" => "°", "middot" => "·", "bull" => "•",
            "copy" => "©", "reg" => "®", "trade" => "™", "times" => "×", "shy" | "zwnj" | "zwj" => "",
            _ => return None,
        }
        .into(),
    )
}

fn sciogli(s: &str) -> String {
    let mut o = String::with_capacity(s.len());
    let mut r = s;
    while let Some(i) = r.find('&') {
        o.push_str(&r[..i]);
        r = &r[i..];
        match r[1..].find(';').filter(|&j| j <= 10).and_then(|j| simbolo(&r[1..=j]).map(|x| (j, x))) {
            Some((j, x)) => {
                o.push_str(&x);
                r = &r[j + 2..];
            }
            None => {
                o.push('&');
                r = &r[1..];
            }
        }
    }
    o.push_str(r);
    o
}

/// Toglie i marcatori HTML e gli spazi di troppo. Il risultato è sempre testo semplice.
pub fn pulisci(s: &str) -> String {
    let s = sciogli(s);
    let mut o = String::with_capacity(s.len());
    let mut r = s.as_str();
    while let Some(i) = r.find('<') {
        o.push_str(&r[..i]);
        let t = &r[i..];
        let basso = t.get(1..8).unwrap_or("").to_lowercase();
        let salta = ["script", "style"].into_iter().find(|n| basso.starts_with(n)).map(|n| format!("</{n}"));
        // Un "<" isolato ("spread < 100") non è un marcatore
        if !t[1..].starts_with(|c: char| c.is_ascii_alphabetic() || c == '/' || c == '!') {
            o.push('<');
            r = &t[1..];
            continue;
        }
        let da = salta.and_then(|f| t.to_ascii_lowercase().find(&f)).unwrap_or(0);
        match t[da..].find('>') {
            Some(j) => {
                o.push(' ');
                r = &t[da + j + 1..];
            }
            None => r = "",
        }
    }
    o.push_str(r);
    // Doppia codifica (&amp;egrave;): un secondo passaggio
    let o = if o.contains('&') { sciogli(&o) } else { o };
    let mut v = o.split_whitespace().collect::<Vec<_>>().join(" ");
    for (a, b) in [(" ,", ","), (" .", "."), (" ;", ";"), (" :", ":")] {
        v = v.replace(a, b);
    }
    v
}

/// Accorcia alla fine di una frase, o di una parola se la frase è troppo lunga
pub fn accorcia(s: &str, max: usize) -> String {
    if s.chars().count() <= max {
        return s.into();
    }
    let t: String = s.chars().take(max).collect();
    if let Some(i) = t.rfind(". ").filter(|&i| i > t.len() / 2) {
        return t[..=i].into();
    }
    format!("{}…", t[..t.rfind(' ').unwrap_or(t.len())].trim_end_matches([',', ';', ':']))
}

/// Toglie le aggiunte automatiche in fondo ai sommari ("Read More", "L'articolo … proviene da …")
pub fn senza_coda(s: &str) -> &str {
    let mut s = s.trim();
    for inizio in ["L'articolo ", "L’articolo ", "The post "] {
        if let Some(i) = s.rfind(inizio).filter(|&i| ["proviene da", "sembra essere il primo", "appeared first on"].iter().any(|x| s[i..].contains(x))) {
            s = s[..i].trim_end();
        }
    }
    const CODE: &[&str] = &["read more", "leggi tutto", "leggi di più", "leggi anche", "leggi l'articolo", "leggi l’articolo", "continua a leggere", "continua", "[…]", "[...]", "»", ">>"];
    while let Some(c) = CODE.iter().find(|c| s.len() > c.len() && s.is_char_boundary(s.len() - c.len()) && s[s.len() - c.len()..].to_lowercase() == **c) {
        let resto = s[..s.len() - c.len()].trim_end();
        // "La trattativa continua" finisce davvero così
        if *c == "continua" && !resto.ends_with(['.', '…', '!', '?']) {
            break;
        }
        s = resto;
    }
    s
}
pub fn tronco(s: &str) -> bool {
    s.ends_with('…') || s.ends_with("...")
}

pub fn semplice(s: &str) -> String {
    s.chars()
        .flat_map(|c| c.to_lowercase())
        .map(|c| match c {
            'à' | 'á' | 'â' | 'ä' | 'ã' | 'å' => 'a',
            'è' | 'é' | 'ê' | 'ë' => 'e',
            'ì' | 'í' | 'î' | 'ï' => 'i',
            'ò' | 'ó' | 'ô' | 'ö' | 'ø' => 'o',
            'ù' | 'ú' | 'û' | 'ü' => 'u',
            'ç' => 'c',
            'ñ' => 'n',
            '’' | '‘' => '\'',
            c => c,
        })
        .collect()
}

const VUOTE: &str = "alla allo alle agli dalla dallo dalle dagli della dello delle degli nella nello nelle negli sulla sullo sulle sugli una uno gli che chi cui non con per tra fra piu meno come dove quando ecco anche ancora dopo prima senza verso contro sotto sopra solo sono era erano stato stata stati state essere aveva hanno abbiamo suo sua suoi sue loro questo questa questi queste quello quella quelli quelle tutto tutta tutti tutte ogni altro altra altri altre nuovo nuova nuovi nuove video foto diretta ultime ultima notizie notizia news oggi ieri domani cosa perche chi ore ora anni anno giorni giorno fine poi gia due tre via fuori the and for with from that this after over says said will has have are was were his her their its into about more new who what why how not but amid than been they you out all can could would";

/// Parola che da sola non dice nulla ("della", "ancora")
pub fn vuota(p: &str) -> bool {
    p.chars().count() < 2 || vuote().contains(p)
}
fn vuote() -> &'static HashSet<&'static str> {
    static V: OnceLock<HashSet<&'static str>> = OnceLock::new();
    V.get_or_init(|| VUOTE.split(' ').collect())
}

/// Modi diversi di dire la stessa cosa nei titoli
fn uniforma(s: &str) -> String {
    let mut t = format!(" {} ", s.split(|c: char| !c.is_alphanumeric()).filter(|x| !x.is_empty()).collect::<Vec<_>>().join(" "));
    for (a, b) in [
        ("casa di riposo", "rsa"), ("casa per anziani", "rsa"), ("residenza per anziani", "rsa"), ("struttura per anziani", "rsa"), ("ospizio", "rsa"),
        ("rogo", "incendio"), ("fiamme", "incendio"), ("sisma", "terremoto"), ("scossa", "terremoto"), ("scosse", "terremoto"),
        ("vittima", "morto"), ("vittime", "morti"), ("muore", "morto"), ("muoiono", "morti"), ("decessi", "morti"), ("deceduto", "morto"),
        ("stati uniti", "usa"), ("palazzo chigi", "governo"), ("esecutivo", "governo"), ("kyiv", "kiev"), ("coltello", "coltellate"), ("accoltellato", "coltellate"), ("accoltellata", "coltellate"),
        ("cdm", "consiglio dei ministri"), ("ok", "via libera"),
    ] {
        t = t.replace(&format!(" {a} "), &format!(" {b} "));
    }
    // "22enne" e "22 anni"
    t.split(' ').map(|p| p.strip_suffix("enne").or_else(|| p.strip_suffix("enni")).filter(|x| x.len() == 2 && x.bytes().all(|b| b.is_ascii_digit())).unwrap_or(p)).collect::<Vec<_>>().join(" ")
}

/// Radice di una parola già semplificata
pub fn radice(p: &str) -> String {
    if p.bytes().all(|b| b.is_ascii_digit()) {
        return p.to_string();
    }
    let t: String = p.chars().take(8).collect();
    let r = t.trim_end_matches(['a', 'e', 'i', 'o', 's']);
    // valico / valichi, albergo / alberghi
    let r = if r.ends_with("ch") || r.ends_with("gh") { &r[..r.len() - 1] } else { r };
    if r.len() >= 3 { r.to_string() } else { t }
}

/// Parole che distinguono una notizia, ridotte alla radice: "sequestrati" e "sequestrate" coincidono
pub fn radici(s: &str) -> Vec<String> {
    let mut v: Vec<String> = uniforma(&semplice(s))
        .split(|c: char| !c.is_alphanumeric())
        .filter(|p| (p.len() > 2 || (p.len() == 2 && p.bytes().any(|b| b.is_ascii_digit()))) && !vuote().contains(p))
        .map(radice)
        .collect();
    v.sort();
    v.dedup();
    v
}

#[cfg(test)]
mod prove {
    use super::*;
    #[test]
    fn pulizia() {
        assert_eq!(pulisci("<p>Perch&eacute; l&#8217;accordo <b>slitta</b>.</p><script>alert(1)</script> Fine"), "Perché l’accordo slitta. Fine");
        assert_eq!(pulisci("&lt;img src=x onerror=alert(1)&gt;Testo"), "Testo");
        assert_eq!(pulisci("spread < 100 &amp; tassi"), "spread < 100 & tassi");
        assert_eq!(pulisci("citt&amp;agrave;"), "città");
        assert_eq!(pulisci("<a href='x"), "");
        assert_eq!(accorcia("Una frase abbastanza lunga. Poi il resto che non ci sta", 35), "Una frase abbastanza lunga.");
        assert_eq!(accorcia("àèìòù àèìòù àèìòù", 8), "àèìòù…");
        assert_eq!(senza_coda("Lo sciame prosegue ... Read More"), "Lo sciame prosegue ...");
        assert_eq!(senza_coda("Testo utile. L'articolo Titolo proviene da Sito."), "Testo utile.");
        assert_eq!(senza_coda("La trattativa continua"), "La trattativa continua");
        assert_eq!(senza_coda("È finita così. Continua a leggere"), "È finita così.");
        assert_eq!(radici("Sequestrati 20 chili"), radici("sequestrate 20 chilo"));
    }
}
