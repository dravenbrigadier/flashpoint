//! Date dei feed. Non tutti rispettano lo standard: Sky TG24, per esempio, scrive giorni e mesi in italiano.
use chrono::{DateTime, Local, NaiveDate, NaiveDateTime, NaiveTime, TimeZone, Utc};

pub fn adesso() -> i64 {
    Utc::now().timestamp()
}

/// "mercoledì 23 dicembre 2026, ore 13:05"
pub fn per_esteso(t: i64) -> String {
    use chrono::{Datelike, Timelike};
    const G: [&str; 7] = ["lunedì", "martedì", "mercoledì", "giovedì", "venerdì", "sabato", "domenica"];
    const M: [&str; 12] = ["gennaio", "febbraio", "marzo", "aprile", "maggio", "giugno", "luglio", "agosto", "settembre", "ottobre", "novembre", "dicembre"];
    let Some(d) = Local.timestamp_opt(t, 0).single() else { return String::new() };
    format!("{} {} {} {}, ore {}:{:02}", G[d.weekday().num_days_from_monday() as usize], d.day(), M[d.month0() as usize], d.year(), d.hour(), d.minute())
}
/// "2026-12-23T13:05:00+01:00"
pub fn iso(t: i64) -> String {
    Local.timestamp_opt(t, 0).single().map(|d| d.to_rfc3339()).unwrap_or_default()
}
pub fn ora_minuti(t: i64) -> String {
    Local.timestamp_opt(t, 0).single().map(|d| d.format("%H:%M").to_string()).unwrap_or_default()
}

fn mese(s: &str) -> Option<u32> {
    let k: String = s.chars().take(3).collect::<String>().to_lowercase();
    Some(match k.as_str() {
        "gen" | "jan" => 1,
        "feb" => 2,
        "mar" => 3,
        "apr" => 4,
        "mag" | "may" => 5,
        "giu" | "jun" => 6,
        "lug" | "jul" => 7,
        "ago" | "aug" => 8,
        "set" | "sep" => 9,
        "ott" | "oct" => 10,
        "nov" => 11,
        "dic" | "dec" => 12,
        _ => return None,
    })
}

/// Differenza da Greenwich in secondi
fn fuso(s: &str) -> Option<i32> {
    let u = s.to_uppercase();
    Some(match u.as_str() {
        "Z" | "GMT" | "UT" | "UTC" | "WET" => 0,
        "CET" | "BST" | "WEST" => 3600,
        "CEST" | "EET" => 7200,
        "EST" => -5 * 3600,
        "EDT" => -4 * 3600,
        "PST" => -8 * 3600,
        "PDT" => -7 * 3600,
        _ => {
            let segno = match u.chars().next()? {
                '+' => 1,
                '-' => -1,
                _ => return None,
            };
            let n: String = u.chars().filter(|c| c.is_ascii_digit()).collect();
            if n.len() != 4 {
                return None;
            }
            segno * (n[..2].parse::<i32>().ok()? * 3600 + n[2..].parse::<i32>().ok()? * 60)
        }
    })
}

fn ora(s: &str) -> Option<NaiveTime> {
    let mut p = s.split(':');
    let h = p.next()?.parse().ok()?;
    let m = p.next()?.parse().ok()?;
    let sec = p.next().and_then(|x| x.split('.').next()?.parse().ok()).unwrap_or(0);
    NaiveTime::from_hms_opt(h, m, sec)
}

fn componi(d: NaiveDate, t: NaiveTime, f: Option<i32>) -> Option<i64> {
    let n = NaiveDateTime::new(d, t);
    match f {
        Some(f) => Some(n.and_utc().timestamp() - f as i64),
        // Senza fuso: ora del computer
        None => Local.from_local_datetime(&n).earliest().map(|x| x.timestamp()),
    }
}

pub fn leggi(s: &str) -> Option<i64> {
    let s = s.trim();
    if let Ok(d) = DateTime::parse_from_rfc3339(s) {
        return Some(d.timestamp());
    }
    // 2026-12-22T18:00:10, 2026-12-22 18:00, 2026-12-22
    if s.len() >= 10 && s.as_bytes()[4] == b'-' && s.is_char_boundary(10) {
        if let Ok(d) = NaiveDate::parse_from_str(&s[..10], "%Y-%m-%d") {
            let resto = s[10..].trim_start_matches(['T', ' ']);
            let fine = resto.find(['+', '-', 'Z', ' ']).unwrap_or(resto.len());
            return componi(d, ora(&resto[..fine]).unwrap_or(NaiveTime::MIN), fuso(resto[fine..].trim()));
        }
    }
    // mar, 22 dic 2026 19:23:24 GMT
    let p: Vec<&str> = s.split([' ', ',']).filter(|x| !x.is_empty()).collect();
    let i = p.iter().position(|x| x.len() <= 2 && x.parse::<u32>().is_ok())?;
    let g: u32 = p[i].parse().ok()?;
    let m = mese(p.get(i + 1)?)?;
    let mut a: i32 = p.get(i + 2)?.parse().ok()?;
    if a < 100 {
        a += 2000;
    }
    componi(NaiveDate::from_ymd_opt(a, m, g)?, p.get(i + 3).and_then(|x| ora(x)).unwrap_or(NaiveTime::MIN), p.get(i + 4).and_then(|x| fuso(x)))
}

/// Giorno locale nel formato 2026-12-23
pub fn giorno(t: i64) -> String {
    Local.timestamp_opt(t, 0).single().map(|d| d.format("%Y-%m-%d").to_string()).unwrap_or_default()
}
pub fn ora_locale() -> u32 {
    use chrono::Timelike;
    Local::now().hour()
}
/// Inizio e fine del giorno locale
pub fn limiti(giorno: &str) -> Option<(i64, i64)> {
    let d = NaiveDate::parse_from_str(giorno, "%Y-%m-%d").ok()?;
    let da = |d: NaiveDate| Local.from_local_datetime(&d.and_time(NaiveTime::MIN)).earliest().map(|x| x.timestamp());
    Some((da(d)?, da(d.succ_opt()?)?))
}

#[cfg(test)]
mod prove {
    use super::leggi;
    #[test]
    fn date() {
        let t = leggi("Tue, 22 Dec 2026 19:23:24 GMT").unwrap();
        assert_eq!(leggi("mar, 22 dic 2026 19:23:24 GMT"), Some(t));
        assert_eq!(leggi("Tue, 22 Dec 2026 20:23:24 +0100"), Some(t));
        assert_eq!(leggi("2026-12-22T19:23:24Z"), Some(t));
        assert_eq!(leggi("2026-12-22T20:23:24.120+01:00"), Some(t));
        assert_eq!(leggi("22 Dec 26 14:23:24 EST"), Some(t));
        assert_eq!(leggi("dom, 1 mar 2026 10:00:00 +0100"), leggi("Sun, 01 Mar 2026 09:00:00 GMT"));
        assert_eq!(leggi("ieri"), None);
        assert_eq!(leggi(""), None);
    }
}
