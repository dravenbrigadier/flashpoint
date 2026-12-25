# Novità

## 0.7.1 (25 dicembre 2026)

- **Microsoft Defender** segnalava l'installer 0.7.0 come `Trojan:Script/Wacatac.H!ml`, un giudizio automatico. Ora il programma è compilato da GitHub su Windows, con gli strumenti Microsoft, e l'installer non è compresso. A ogni compilazione viene analizzato da Defender, installato e aperto.
- **Provenienza verificabile**: per ogni file si può controllare da quale codice è stato compilato.
- Il programma non ha più una DLL a parte. Le funzioni sono quelle della 0.7.0.

## 0.7.0 (24 dicembre 2026)

- **Scheda cyber**, dall'argomento *Cyber*: chi è stato colpito, settore, a chi è attribuito, metodo e codici CVE, con i filtri per tipo e per l'Italia. Le falle nel catalogo CISA di quelle già sfruttate sono segnate in rosso. Le notizie sulla stessa vittima stanno in un caso solo. Il registro dura un anno e raccoglie anche gli attacchi raccontati in cronaca.
- **Il filo della storia**, dentro ogni notizia: *Ricostruisci la vicenda* mette in ordine gli sviluppi degli ultimi 14 giorni e dice che cosa c'è di nuovo da quando l'hai letta. Gli articoli usciti dopo sono segnati.
- **Storie seguite**: *Segui questa storia* aggiunge da solo gli sviluppi, li mostra in *Per me* e li conserva finché vuoi, fino a venti storie.
- **Angoli ciechi**, da *Tutto* e *Mondo*: che cosa racconta solo la stampa estera e che cosa solo quella italiana.
- **Agenti IA**: quattro strumenti in più, tredici in tutto.
- **Controllo senza IA** anche qui: i nomi che nel testo non ci sono si tolgono, le frasi con numeri o nomi senza riscontro si scartano, i passi di una storia sono sempre titoli delle testate.

## 0.6.0 (23 dicembre 2026)

- **Accesso per gli agenti IA**: un server MCP dentro Flashpoint, che si accende e si spegne con il programma. Hermes, Claude Code e gli altri agenti hanno nove strumenti: ultime notizie, ricerca, versioni di ogni testata, sentinelle, riepilogo, dati dal vivo, argomenti e fonti, domande e confronto con l'IA locale.
- **Senza MCP**: gli stessi strumenti con semplici richieste HTTP, descritti in `/openapi.json`.
- **Solo lettura e solo da questo computer**. L'accesso dalla rete di casa si accende a parte, con una chiave.
- In *Le tue scelte, Agenti IA* ci sono le istruzioni da copiare e le ultime richieste ricevute.

## 0.5.0 (23 dicembre 2026)

Con l'IA locale collegata:

- **Chiedi alle notizie**: una domanda nella casella *Cerca*, poi Invio. L'IA cerca nelle ultime due settimane e risponde con il numero dell'articolo accanto a ogni frase. Si può continuare con altre domande sullo stesso argomento.
- **Sentinelle**, in *Cosa seguo*: descrivi un argomento a parole, fino a otto. Le notizie giuste arrivano in *Per me* con il motivo, e nel riepilogo del giorno. *Non c'entra* toglie quelle sbagliate e serve da esempio per le successive.
- **Confronta le testate**, dentro la notizia: che cosa non coincide, che cosa è in comune, che cosa riporta una sola testata.
- **Controllo senza IA**: numeri e nomi delle risposte si cercano negli articoli citati. Quelli che non ci sono vengono sottolineati nelle risposte e scartati nel confronto.
- Le domande hanno la precedenza sui lavori in sottofondo.

## 0.4.0 (23 dicembre 2026)

- **IA locale, stato chiaro**: la pagina dice se è collegata, a quale servizio, con quale modello, e una domanda di prova lo conferma. Se non riesce dice perché: servizio spento, porta della pagina web al posto delle API, chiave mancante o sbagliata, nessun modello, avvio in corso.
- **Un pallino in alto**: verde se l'IA è collegata, rosso se l'indirizzo scelto non risponde. Quando il servizio si riaccende Flashpoint si ricollega da solo.
- **Cerca su questo computer** guarda tutte le porte aperte, non più soltanto tre, anche quando un indirizzo è già scritto.
- **Endpoint OpenAI e Anthropic**, con chiave facoltativa. Il formato si riconosce da solo o si sceglie. Anche Ollama ora passa da qui.
- Se il servizio ha più modelli si usa quello già in memoria.

## 0.3.0 (23 dicembre 2026)

- **Aggiornamento automatico**: Flashpoint cerca le nuove versioni su GitHub una volta al giorno e le segnala in alto. Con un clic scarica il file, ne controlla l'impronta SHA-256, si aggiorna e si riapre.
- In *Le tue scelte*, *Programma*, si può controllare subito o spegnere la ricerca.

## 0.2.0 (23 dicembre 2026)

- **Prima pagina più ariosa**: l'apertura in grande, poche notizie intere ai lati, tre riquadri in basso. Il resto è in *Elenco* e *Mostra tutte*.
- **Meno ripetizioni**: due storie sullo stesso fatto si riuniscono anche quando le testate usano parole diverse.
- **Allerte della Protezione Civile**: ora si leggono anche quando il bollettino arriva in più invii.
- **Titoli e sommari**: si preferiscono quelli interi, senza "Read More" e simili.
- **Terremoti**: uno sciame conta come un posto solo, con la scossa più forte.
- "Nel Comasco" e simili vengono riconosciuti come luoghi.

## 0.1.0 (23 dicembre 2026)

Prima versione.
