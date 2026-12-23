<p align="center"><img src="docs/copertina.jpg" alt="Flashpoint" width="100%"></p>

<p align="center">
  <img src="https://img.shields.io/badge/versione-0.3.0-ff5b45?style=for-the-badge&labelColor=14100f" alt="versione 0.3.0">
  <img src="https://img.shields.io/badge/Windows-10%20%7C%2011-b07b45?style=for-the-badge&labelColor=14100f" alt="Windows 10 | 11">
  <img src="https://img.shields.io/badge/Rust-Tauri%202-b07b45?style=for-the-badge&labelColor=14100f&logo=rust&logoColor=white" alt="Rust, Tauri 2">
  <a href="LICENSE"><img src="https://img.shields.io/badge/licenza-MIT-b07b45?style=for-the-badge&labelColor=14100f" alt="MIT"></a>
</p>

<p align="center">
  <a href="https://github.com/dravenbrigadier/flashpoint/releases/latest"><b>Scarica l'ultima versione</b></a> ·
  <a href="#cosa-fa">Cosa fa</a> ·
  <a href="#fonti">Fonti</a> ·
  <a href="#compilare">Compilare</a> ·
  <a href="README.en.md">English</a>
</p>

---

**Flashpoint** raccoglie le notizie da fonti libere, prima dall'Italia e poi dal mondo, e mette insieme gli articoli che parlano dello stesso fatto. Programma per Windows 10 e 11, scritto in Rust con Tauri 2.

<table>
<tr>
<td width="50%"><img src="docs/schermate/01-prima-pagina.jpg" alt="Prima pagina, con l'Italia che si accende dove ci sono notizie"><p align="center"><sub>Prima pagina, con l'Italia che si accende dove ci sono notizie</sub></p></td>
<td width="50%"><img src="docs/schermate/02-notizia.jpg" alt="La stessa notizia nelle diverse testate"><p align="center"><sub>La stessa notizia nelle diverse testate</sub></p></td>
</tr>
<tr>
<td><img src="docs/schermate/03-mondo.jpg" alt="Le notizie dal mondo"><p align="center"><sub>Le notizie dal mondo</sub></p></td>
<td><img src="docs/schermate/04-riepilogo.jpg" alt="Il riepilogo del giorno"><p align="center"><sub>Il riepilogo del giorno</sub></p></td>
</tr>
</table>

Le notizie e le testate nelle immagini sono inventate.

## Installare

1. Scarica `Flashpoint-Setup-<versione>.exe` dalla [pagina delle versioni](https://github.com/dravenbrigadier/flashpoint/releases/latest) e aprilo. Non servono permessi di amministratore.
2. Windows può avvisare che l'autore è sconosciuto, perché il programma non è firmato: *Ulteriori informazioni*, poi *Esegui comunque*.
3. La prima raccolta dura circa un minuto. In *Le tue scelte* si decidono argomenti, regioni, parole e fonti.

## Cosa fa

- **Prima pagina**: le notizie più importanti in alto, secondo quante testate ne parlano e da quanto tempo.
- **Mappa**: l'Italia di notte si accende dove ci sono notizie. Un clic su una regione mostra solo le sue; per gli esteri c'è la carta del mondo.
- **Confronto**: ogni notizia si apre con le versioni di tutte le testate e il collegamento all'articolo.
- **Per me**: regioni e parole da seguire, parole da nascondere, argomenti e fonti da accendere o spegnere, fonti proprie.
- **Dati dal vivo**: terremoti, allerte della Protezione Civile, emergenze nel mondo, vulnerabilità sfruttate, cambi dell'euro.
- **Riepilogo del giorno**: una pagina da leggere, stampare o salvare in PDF.
- **IA locale, se c'è**: riassunti, apertura del riepilogo e traduzione dei titoli con Strata, Basalt, Ollama o LM Studio. Senza, funziona tutto il resto.
- **Aggiornamento**: il programma cerca le nuove versioni una volta al giorno, controlla l'impronta del file, si aggiorna e si riapre. Si può spegnere.

## Fonti

L'elenco è in [`assets/fonti.json`](assets/fonti.json) e si rigenera con `tools/fonti.py`: feed RSS e Atom pubblicati da agenzie, quotidiani, televisioni ed enti. Lo stato di ognuno si vede in *Le tue scelte, Fonti*.

Titoli e sommari appartengono alle testate. Alcune, come ANSA, permettono l'uso dei feed solo a singole persone ed enti senza scopo di lucro, in un lettore RSS e non su siti web: Flashpoint li legge e li conserva solo sul computer di chi lo usa.

| Dati | Da chi | Licenza |
| --- | --- | --- |
| Terremoti | INGV, servizio FDSN | CC-BY 4.0 |
| Allerte | Dipartimento della Protezione Civile | CC-BY 4.0 |
| Emergenze nel mondo | GDACS | vedi gdacs.org |
| Vulnerabilità sfruttate | CISA, catalogo KEV | pubblico dominio |
| Cambi | Banca centrale europea | riproducibili citando la fonte |
| Confini di regioni e comuni | ISTAT, openpolis | CC-BY 4.0 |
| Carta del mondo | Natural Earth | pubblico dominio |
| Caratteri | Bodoni Moda, Instrument Sans | SIL OFL 1.1 |

## Dove stanno i dati

In `%APPDATA%\Flashpoint\notizie.db`: notizie per due settimane, scelte, riepiloghi. Nulla viene inviato altrove, a parte le richieste ai siti delle fonti, a GitHub per gli aggiornamenti e all'IA che scegli.

## Compilare

- Su Windows: `build.bat` (serve [Rust](https://rustup.rs) con gli strumenti di Visual Studio).
- Da Linux, con l'installer: `tools/windows.sh`.
- Prove: `cargo test --lib`. Per provare senza rete ci sono notizie inventate in `tools/prova.py` e un'anteprima nel browser in `examples/anteprima.rs`.

## Origine

L'idea viene da [World Monitor](https://github.com/koala73/worldmonitor). Flashpoint è scritto da zero e non ne contiene il codice. Licenza [MIT](LICENSE).
