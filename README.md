<p align="center"><img src="docs/copertina.jpg" alt="Flashpoint" width="100%"></p>

<p align="center">
  <img src="https://img.shields.io/badge/versione-0.7.1-ff5b45?style=for-the-badge&labelColor=14100f" alt="versione 0.7.1">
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
- **Chiedi alle notizie**: scrivi una domanda nella casella *Cerca* e premi Invio. L'IA locale cerca nelle ultime due settimane e risponde citando gli articoli.
- **Sentinelle**: descrivi a parole che cosa vuoi tenere d'occhio. L'IA legge ogni notizia, segnala quelle giuste in *Per me* e dice perché.
- **Confronto tra testate**: che cosa dicono in comune, che cosa riporta una sola e dove non coincidono.
- **Scheda cyber**: un registro che dura un anno. Chi è stato colpito, in quale settore, da chi, come, con quale falla, e se la falla è nel catalogo CISA di quelle già sfruttate.
- **Il filo della storia**: come una vicenda si è sviluppata negli ultimi 14 giorni e che cosa c'è di nuovo da quando l'hai letta. Se segui una storia, gli sviluppi si aggiungono da soli e restano finché vuoi.
- **Angoli ciechi**: le notizie dal mondo raccontate solo dalla stampa estera o solo da quella italiana, tra le testate che Flashpoint legge.
- **IA locale, se c'è**: serve per le funzioni qui sopra che la nominano, per la scheda cyber e gli angoli ciechi, per i riassunti, l'apertura del riepilogo e la traduzione dei titoli. Va bene qualunque servizio con endpoint OpenAI o Anthropic, come Basalt, Strata, Ollama e LM Studio. Senza, funziona tutto il resto.
- **Accesso per gli agenti IA**: Hermes, Claude Code e gli altri agenti leggono le notizie raccolte, con MCP o con semplici richieste HTTP.
- **Aggiornamento**: il programma cerca le nuove versioni una volta al giorno, controlla l'impronta del file, si aggiorna e si riapre. Si può spegnere.

## Collegare l'IA locale

In *Le tue scelte, IA locale* premi *Cerca su questo computer*: Flashpoint guarda le porte aperte e riconosce i servizi di IA. Oppure scrivi l'indirizzo e premi *Collega*: una domanda di prova conferma che il modello risponde. Se non riesce, la pagina dice perché.

| | Endpoint usati |
| --- | --- |
| OpenAI | `/v1/models`, `/v1/chat/completions` |
| Anthropic | `/v1/models`, `/v1/messages` |

- **Basalt** risponde di solito su `http://127.0.0.1:8080`. Se è avviato con `web-port`, serve la porta delle API (`port`), non quella della pagina.
- **Su un altro computer** Basalt va avviato con `host` `0.0.0.0` e `api-key`; nell'indirizzo va il numero di quel computer, per esempio `http://192.168.1.20:8080`.
- Il pallino *IA* in alto è verde quando è collegata, rosso quando l'indirizzo scelto non risponde.

### Come si controlla l'IA

L'IA può sbagliare, quindi il programma ricontrolla senza usarla. Nelle risposte sottolinea le frasi senza fonte e quelle con numeri o nomi che non compaiono negli articoli citati. Nel confronto e nelle novità di una storia le scarta. Nella scheda cyber toglie i nomi che nel testo non ci sono e lascia il campo vuoto. I passi di una storia sono titoli delle testate, mai riscritti. Il controllo non vede tutto: un fatto riportato male con parole e numeri giusti passa. Per le fonti in inglese si controllano solo i numeri. Quasi tutti i feed danno solo titolo e sommario, e l'IA legge quelli.

## Agenti IA

Dentro Flashpoint c'è un server MCP. Si accende con il programma, si spegne quando lo chiudi e permette solo di leggere. In *Le tue scelte, Agenti IA* ci sono le istruzioni pronte da copiare; per Hermes, per esempio:

```yaml
mcp_servers:
  flashpoint:
    url: "http://127.0.0.1:8717/mcp"
```

| Strumento | Che cosa dà |
| --- | --- |
| `ultime_notizie` | le più importanti delle ultime ore o di un giorno, per argomento e regione |
| `cerca_notizie` | ricerca negli ultimi 14 giorni, con sinonimi |
| `leggi_notizia` | le versioni di tutte le testate, con i link |
| `segnalate` | quello che hanno trovato le sentinelle, con il motivo |
| `riepilogo_del_giorno` | il riepilogo già preparato |
| `dati_dal_vivo` | terremoti, allerte, falle sfruttate, emergenze, cambi |
| `casi_cyber` | la scheda cyber, per periodo e tipo |
| `storie_seguite` | le vicende che segui, con gli sviluppi nuovi |
| `argomenti_e_fonti` | che cosa c'è nell'archivio |
| `filo_della_storia` | i passi di una vicenda e le novità; meglio con l'IA locale |
| `chiedi`, `confronta_testate`, `angoli_ciechi` | le funzioni di Flashpoint che usano la tua IA locale |

- Versioni MCP: dalla 2024-11-05 alla 2026-07-28, trasporto HTTP.
- Senza MCP: `http://127.0.0.1:8717/api/<strumento>`, descritto in `/openapi.json`.
- Risponde solo al computer su cui gira e rifiuta le richieste delle pagine web. L'accesso dalla rete di casa si accende a parte e chiede una chiave, che viaggia in chiaro: non aprire la porta su Internet.
- Titoli e sommari sono scritti da altri. Un agente che può anche agire (inviare, cancellare, eseguire comandi) dovrebbe chiedere conferma.
- Le condizioni delle testate valgono anche per gli agenti: vedi *Fonti*.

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

In `%APPDATA%\Flashpoint\notizie.db`: notizie per due settimane, giudizi delle sentinelle, scelte (anche le chiavi dell'IA e degli agenti, non cifrate), riepiloghi. Nulla viene inviato altrove, a parte le richieste ai siti delle fonti, a GitHub per gli aggiornamenti e all'IA che scegli.

## Compilare

- Su Windows: `build.bat` (serve [Rust](https://rustup.rs) con gli strumenti di Visual Studio).
- Da Linux, con l'installer: `tools/windows.sh`.
- Dalla 0.7.1 l'installer delle Release è compilato da GitHub su Windows, a partire da questo codice ([Windows](.github/workflows/windows.yml)). Per verificare da dove viene il file: `gh attestation verify Flashpoint-Setup-0.7.1.exe --repo dravenbrigadier/flashpoint`.
- Prove: `cargo test --lib --tests`. Per capire perché un'IA non si collega: `cargo run --example ia -- http://127.0.0.1:8080`. Per provare senza rete ci sono notizie inventate in `tools/prova.py` e un'anteprima nel browser in `examples/anteprima.rs`.

## Origine

L'idea viene da [World Monitor](https://github.com/koala73/worldmonitor). Flashpoint è scritto da zero e non ne contiene il codice. Licenza [MIT](LICENSE).
