//! Diagnosi del collegamento all'IA: `ia` cerca su questo computer, `ia <indirizzo> [chiave] [openai|anthropic]` prova quello.
use flashpoint::engine::{ia, porte};
fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    let p = |i: usize| a.get(i).cloned().unwrap_or_default();
    if a.is_empty() {
        println!("porte aperte: {:?}", porte::aperte());
        let t = std::time::Instant::now();
        println!("{}\nin {:?}", ia::trova().iter().map(|t| format!("{} {} ({})", t.nome, t.url, t.dettaglio)).collect::<Vec<_>>().join("\n"), t.elapsed());
        return;
    }
    let t = std::time::Instant::now();
    match ia::collega(&ia::Voluto { indirizzo: p(0), chiave: p(1), formato: p(2), ..Default::default() }) {
        Ok(s) => println!("{} {} {:?} {:?} {}\n{:?}", s.nome, s.url, s.formato, s.modelli, s.nota, ia::saluta(&s)),
        Err(g) => println!("{} {}", g.titolo, g.aiuto),
    }
    println!("in {:?}", t.elapsed());
}
