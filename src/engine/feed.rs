//! Lettura di RSS, RDF e Atom. Tollerante: se il file è rovinato a metà, tiene quello che ha già letto.
use super::testo::simbolo;
use quick_xml::events::{BytesStart, Event};
use quick_xml::Reader;
use std::collections::HashMap;

#[derive(Default, Debug, Clone)]
pub struct Elemento {
    pub titolo: String,
    pub link: String,
    pub testo: String,
    pub data: String,
    pub categorie: Vec<String>,
    /// Campi con prefisso, come gdacs:alertlevel
    pub altri: HashMap<String, String>,
}

/// Da byte a testo, secondo la codifica dichiarata
pub fn decodifica(b: &[u8], tipo: &str) -> String {
    let cerca = |s: &str, chiave: &str| -> Option<String> {
        let s = s.to_ascii_lowercase();
        let i = s.find(chiave)? + chiave.len();
        let v: String = s[i..].trim_start_matches(['=', ' ', '"', '\'']).chars().take_while(|c| c.is_ascii_alphanumeric() || *c == '-' || *c == '_').collect();
        (!v.is_empty()).then_some(v)
    };
    let testa = String::from_utf8_lossy(&b[..b.len().min(200)]).into_owned();
    // La dichiarazione nel file è più affidabile dell'intestazione del sito
    let nome = cerca(&testa, "encoding").or_else(|| cerca(tipo, "charset")).unwrap_or_else(|| "utf-8".into());
    let enc = encoding_rs::Encoding::for_label(nome.as_bytes()).unwrap_or(encoding_rs::UTF_8);
    // Dichiarato altro, ma in realtà UTF-8: succede spesso
    if enc != encoding_rs::UTF_8 && !b.is_ascii() {
        if let Ok(s) = std::str::from_utf8(b) {
            return s.trim_start_matches('\u{feff}').into();
        }
    }
    enc.decode(b).0.into_owned()
}

/// Una "&" che non apre un riferimento farebbe fermare la lettura
fn ripara(s: &str) -> String {
    let mut o = String::with_capacity(s.len() + 64);
    let mut resto = s;
    while let Some(i) = resto.find('&') {
        // Dentro CDATA la "&" è già lecita
        if let Some(c) = resto.find("<![CDATA[").filter(|&c| c < i) {
            let fine = resto[c..].find("]]>").map(|f| c + f + 3).unwrap_or(resto.len());
            o.push_str(&resto[..fine]);
            resto = &resto[fine..];
            continue;
        }
        o.push_str(&resto[..i]);
        let t = &resto[i + 1..];
        let fine = t.find(';').filter(|&j| j > 0 && j <= 10 && t.as_bytes()[..j].iter().all(|c| c.is_ascii_alphanumeric() || *c == b'#'));
        o.push_str(if fine.is_some() { "&" } else { "&amp;" });
        resto = t;
    }
    o.push_str(resto);
    o
}

fn attributo(e: &BytesStart, nome: &str) -> Option<String> {
    e.attributes().with_checks(false).flatten().find(|a| a.key.as_ref() == nome).map(|a| super::testo::pulisci(&a.value))
}

pub fn leggi(xml: &str) -> Result<Vec<Elemento>, String> {
    let xml = ripara(xml.trim_start_matches('\u{feff}').trim_start());
    let mut r = Reader::from_str(&xml);
    let c = r.config_mut();
    c.check_end_names = false;
    c.allow_unmatched_ends = true;
    let (mut tutti, mut ora): (Vec<Elemento>, Option<Elemento>) = (vec![], None);
    // Dentro un articolo: nome del campo aperto, profondità e testo raccolto
    let (mut campo, mut prof, mut buf) = (String::new(), 0usize, String::new());
    let mut radice = false;
    loop {
        match r.read_event() {
            Ok(Event::Start(e)) => {
                let nome = e.name().as_ref().to_string();
                let n = nome.rsplit(':').next().unwrap_or("").to_lowercase();
                radice |= ["rss", "rdf", "feed"].contains(&n.as_str());
                if ora.is_none() {
                    if n == "item" || n == "entry" {
                        ora = Some(Elemento::default());
                        prof = 0;
                    }
                    continue;
                }
                prof += 1;
                if prof == 1 {
                    campo = nome.to_lowercase();
                    buf.clear();
                    apri(ora.as_mut().unwrap(), &campo, &e);
                } else if prof == 2 && nome.starts_with("geo:") {
                    campo = nome.to_lowercase();
                    buf.clear();
                } else {
                    buf.push(' ');
                }
            }
            Ok(Event::Empty(e)) => {
                if let Some(o) = ora.as_mut().filter(|_| prof == 0) {
                    apri(o, &e.name().as_ref().to_lowercase(), &e);
                }
            }
            Ok(Event::Text(t)) if ora.is_some() && prof > 0 => buf.push_str(&t),
            Ok(Event::CData(t)) if ora.is_some() && prof > 0 => buf.push_str(&t),
            Ok(Event::GeneralRef(t)) if ora.is_some() && prof > 0 => {
                let n = t.to_string();
                buf.push_str(&simbolo(&n).unwrap_or_else(|| format!("&{n};")));
            }
            Ok(Event::End(_)) => {
                let Some(o) = ora.as_mut() else { continue };
                if prof == 0 {
                    tutti.extend(ora.take());
                    continue;
                }
                if prof == 1 || (prof == 2 && campo.starts_with("geo:")) {
                    chiudi(o, &campo, buf.trim());
                    buf.clear();
                }
                prof -= 1;
            }
            Ok(Event::Eof) => break,
            Err(e) if tutti.is_empty() => return Err(format!("non è un feed leggibile ({e})")),
            Err(_) => break,
            _ => {}
        }
        if tutti.len() >= 400 {
            break;
        }
    }
    if !radice {
        return Err("la pagina non è un feed RSS o Atom".into());
    }
    Ok(tutti)
}

fn apri(o: &mut Elemento, campo: &str, e: &BytesStart) {
    match campo {
        // Atom: l'indirizzo sta in un attributo
        "link" => {
            let rel = attributo(e, "rel").unwrap_or_else(|| "alternate".into());
            if let Some(h) = attributo(e, "href").filter(|_| rel == "alternate" && o.link.is_empty()) {
                o.link = h;
            }
        }
        "category" => o.categorie.extend(attributo(e, "term")),
        _ => {}
    }
}

fn chiudi(o: &mut Elemento, campo: &str, t: &str) {
    if t.is_empty() {
        return;
    }
    match campo {
        "title" => o.titolo = t.into(),
        "link" if o.link.is_empty() => o.link = t.into(),
        "guid" | "id" if o.link.is_empty() && t.starts_with("http") => o.link = t.into(),
        "description" | "summary" => o.testo = t.into(),
        "content:encoded" | "content" if o.testo.is_empty() => o.testo = t.into(),
        "pubdate" | "published" | "dc:date" => o.data = t.into(),
        "updated" if o.data.is_empty() => o.data = t.into(),
        "category" | "dc:subject" => o.categorie.push(t.into()),
        c if c.contains(':') => {
            o.altri.insert(c.into(), t.into());
        }
        _ => {}
    }
}

#[cfg(test)]
mod prove {
    use super::*;
    #[test]
    fn rss() {
        let v = leggi(r#"<?xml version="1.0"?><rss xmlns:gdacs="x"><channel><title>Sito</title><item><title><![CDATA[Neve & gelo]]></title><link>https://a.it/x?a=1&b=2</link><description>Perch&eacute; <b>oggi</b> &lt;i&gt;no&lt;/i&gt;</description><category>Cronaca</category><pubDate>mar, 22 dic 2026 19:23:24 GMT</pubDate><gdacs:alertlevel>Red</gdacs:alertlevel><geo:Point><geo:lat>41.9</geo:lat><geo:long>12.5</geo:long></geo:Point></item><item><title>Due</title><guid>https://a.it/2</guid></item></channel></rss>"#).unwrap();
        assert_eq!(v.len(), 2);
        assert_eq!(v[0].titolo, "Neve & gelo");
        assert_eq!(v[0].link, "https://a.it/x?a=1&b=2");
        assert_eq!(crate::engine::testo::pulisci(&v[0].testo), "Perché oggi no");
        assert_eq!(v[0].altri["gdacs:alertlevel"], "Red");
        assert_eq!((v[0].altri["geo:lat"].as_str(), v[0].altri["geo:long"].as_str()), ("41.9", "12.5"));
        assert_eq!(v[1].link, "https://a.it/2");
    }
    #[test]
    fn atom_e_rovinati() {
        let v = leggi(r#"<feed xmlns="http://www.w3.org/2005/Atom"><title>X</title><entry><title type="html">Uno</title><link rel="self" href="https://a/self"/><link href="https://a/1"/><published>2026-12-22T10:00:00Z</published><category term="Tech"/></entry></feed>"#).unwrap();
        assert_eq!((v[0].link.as_str(), v[0].categorie[0].as_str()), ("https://a/1", "Tech"));
        assert_eq!(leggi("<rss><channel><item><title>Ok</title></item><item><title>rotto").unwrap().len(), 1);
        assert!(leggi("<html><body>Accesso negato</body></html>").is_err());
        assert!(leggi("").is_err());
    }
    #[test]
    fn codifiche() {
        assert_eq!(decodifica(b"<?xml version='1.0' encoding='ISO-8859-1'?>citt\xe0", ""), "<?xml version='1.0' encoding='ISO-8859-1'?>città");
        assert_eq!(decodifica("città".as_bytes(), "text/xml; charset=iso-8859-1"), "città");
    }
}
