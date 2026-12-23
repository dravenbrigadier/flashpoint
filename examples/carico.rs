//! Quanto costa raggruppare molte notizie: cargo run --release --example carico -- 6000
use flashpoint::engine::{archivio::Articolo, storie, testo};
fn main() {
    let n: usize = std::env::args().nth(1).and_then(|x| x.parse().ok()).unwrap_or(6000);
    let p: Vec<&str> = "governo manovra senato voto decreto terremoto scossa incendio capannone polizia arrestato processo sentenza ospedale medici scuola studenti treni sciopero borsa banche energia bollette mercato calcio derby allenatore sindaco comune provincia strada ponte lavori cantiere mare porto nave turisti museo teatro festival cinema attore cantante premio ricerca satellite batteria robot azienda fabbrica operai contratto pensioni inflazione guerra tregua colloqui ministro presidente ambasciata missili confine aiuti rifugiati clima pioggia neve vento allerta fiume frana montagna escursionista soccorso elicottero anziani truffa telefono hacker dati password".split(' ').collect();
    let mut s = 7u64;
    let mut r = |m: usize| { s = s.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407); ((s >> 33) as usize) % m };
    let v: Vec<Articolo> = (0..n).map(|i| {
        let t: Vec<String> = (0..9).map(|_| if r(3) == 0 { format!("nome{}", r(4000)) } else { p[r(p.len())].into() }).collect();
        let c: Vec<&str> = (0..30).map(|_| p[r(p.len())]).collect();
        Articolo { id: i.to_string(), testata: format!("T{}", r(60)), titolo: t.join(" "), sommario: c.join(" "), link: i.to_string(), data: 1_000_000 + i as i64 * 28, tema: "cronaca".into(), lingua: "it".into(), peso: 2, ..Default::default() }
    }).collect();
    let t = std::time::Instant::now();
    let _ = testo::radici("x");
    let g = storie::raggruppa(&v);
    println!("{n} articoli, {} storie, {:?}", g.len(), t.elapsed());
    let t = std::time::Instant::now();
    let c: Vec<Vec<String>> = [["hacker", "truffa", "password"], ["ospedale", "medici", "ricerca"]].iter().map(|x| x.iter().map(|s| s.to_string()).collect()).collect();
    println!("domanda: {} pertinenti in {:?}", flashpoint::engine::ragiona::pertinenti(&v, &c, 9_000_000).len(), t.elapsed());
}
