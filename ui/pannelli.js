'use strict'
const Pannelli = (() => {
  let ritorno = null, aperta = null
  const croce = () => el('button', { class: 'icona', 'aria-label': 'Chiudi', title: 'Chiudi', onclick: () => chiudi() }, (() => { const s = svg('m4 4 12 12M16 4 4 16'); s.style.width = '18px'; return s })())
  function chiudi() {
    const p = $$('.pagina').pop(), s = $('#scheda')
    if (!s.hidden) { s.hidden = true; $('#velo').hidden = true; aperta = null }
    else if (p) p.remove()
    else return false
    ritorno?.focus?.(); ritorno = null
    return true
  }
  // ---- la notizia ----
  async function scheda(s) {
    const b = $('#scheda')
    if (b.hidden) ritorno = document.activeElement
    aperta = s.id; s.letta = true
    const versioni = el('div'), ia = el('div')
    b.replaceChildren(
      el('div', { class: 'testa-s' }, el('div', { class: 'meta' }, [TEMI[s.tema], s.luogo || s.regione, fa(s.data)].filter(Boolean).join(', ')), croce()),
      el('h2', null, s.titolo), s.originale ? el('div', { class: 'meta' }, 'Titolo originale: ' + s.originale) : '', el('p', null, s.sommario), ia,
      el('h3', null, s.testate > 1 ? `Come la raccontano ${s.testate} testate` : 'La fonte'), versioni)
    b.hidden = false; b.scrollTop = 0; $('#velo').hidden = false; b.querySelector('.icona').focus({ preventScroll: true })
    $$(`[data-id="${s.id}"]`).forEach(x => x.classList.add('letta'))
    const riga = v => el('article', { class: 'versione' }, el('div', null, el('strong', null, v.testata), el('span', { class: 'meta' }, fa(v.data))), el('p', { class: 't' }, v.titolo), v.sommario && s.testate > 1 ? el('p', null, v.sommario) : null,
      el('button', { class: 'lega', onclick: () => chiama('apri', { id: v.id }).catch(avviso) }, 'Leggi su ' + v.testata))
    versioni.replaceChildren(...s.versioni.map(riga))
    try {
      const d = await chiama('dettagli', { id: s.id })
      if (aperta !== s.id) return
      if (d.versioni.length) versioni.replaceChildren(...d.versioni.map(riga))
      bloccoIa(ia, s, d.riassunto)
    } catch (e) { if (aperta === s.id) avviso(e) }
  }
  function bloccoIa(box, s, testo) {
    const nome = S.ia ? `${S.ia.nome}, ${S.ia.modello}` : ''
    if (testo) return box.replaceChildren(el('div', { class: 'ia' }, el('p', null, testo), el('div', { class: 'meta' }, `Riassunto scritto dall'IA sul tuo PC${nome ? ' (' + nome + ')' : ''} dai testi qui sotto. Può sbagliare: per i dettagli apri le fonti.`)))
    if (!S.ia) return
    const b = el('button', { class: 'vuoto-b', onclick: async () => {
      b.disabled = true; b.textContent = "L'IA sta leggendo le versioni"
      try { const t = await chiama('riassumi', { id: s.id }); if (aperta === s.id) bloccoIa(box, s, t) } catch (e) { avviso(e); b.disabled = false; b.textContent = 'Riassumi con l’IA locale' }
    } }, 'Riassumi con l’IA locale')
    box.replaceChildren(el('div', { class: 'ia' }, b))
  }
  // ---- pagine intere ----
  function pagina(titolo, ...comandi) {
    $$('.pagina').forEach(p => p.remove())
    ritorno = document.activeElement
    const c = el('div', { class: 'corpo' }), p = el('div', { class: 'pagina', role: 'dialog', 'aria-label': titolo }, el('header', null, el('h2', null, titolo), ...comandi, croce()), c)
    document.body.append(p); p.querySelector('header .icona:last-child').focus({ preventScroll: true })
    return c
  }
  const dataLunga = g => { const d = new Date(g + 'T12:00'); return d.toLocaleDateString('it-IT', { weekday: 'long', day: 'numeric', month: 'long', year: 'numeric' }) }
  const oggi = () => { const d = new Date(); return `${d.getFullYear()}-${due(d.getMonth() + 1)}-${due(d.getDate())}` }
  // ---- riepilogo ----
  async function riepilogo(giorno = '', rifai = false) {
    const giorni = el('select', { 'aria-label': 'Giorno', onchange: e => riepilogo(e.target.value) })
    const rif = el('button', { class: 'vuoto-b', onclick: () => riepilogo(giorno || oggi(), true) }, 'Aggiorna il riepilogo')
    const c = pagina('Riepilogo del giorno', giorni, rif, el('button', { class: 'vuoto-b', onclick: () => print() }, 'Stampa o salva in PDF'))
    c.append(el('div', { class: 'attesa' }, el('h3', null, 'Preparo la pagina'), el('p', { id: 'passo' }, S.ia ? 'L’IA locale può impiegare qualche minuto.' : 'Scelgo le notizie più importanti.')))
    giorni.append(el('option', { value: giorno || oggi() }, dataLunga(giorno || oggi())))
    let r
    try { r = await chiama('riepilogo', { giorno, rifai }) } catch (e) {
      if (c.isConnected) c.replaceChildren(el('div', { class: 'attesa' }, el('h3', null, 'Il riepilogo non è pronto'), el('p', null, String(e))))
      return
    }
    if (!c.isConnected) return
    const v = r.riepilogo
    giorni.replaceChildren(...[...new Set([oggi(), v.giorno, ...r.giorni])].sort().reverse().map(g => el('option', { value: g, selected: g === v.giorno }, dataLunga(g))))
    const apri = x => { const s = S.storie.find(s => s.id === x.id); s ? scheda(s) : chiama('apri', { id: x.id }).catch(avviso) }
    const sotto = x => el('div', { class: 'meta' }, [x.luogo, x.testate > 1 ? testate(x.testate) : x.fonte].filter(Boolean).join(', '))
    const d = dataLunga(v.giorno)
    c.replaceChildren(el('div', { class: 'giornale' },
      el('div', { class: 'capo' }, el('h1', null, 'Flashpoint'), el('p', null, `${d[0].toUpperCase() + d.slice(1)}. ${num(v.notizie)} notizie da ${v.testate} testate, aggiornato alle ${ora(v.creato)}`)),
      v.apertura ? el('div', { class: 'intro' + (v.apertura.length > 320 ? ' due' : '') }, v.apertura) : null,
      el('div', { class: 'principali' }, ...v.principali.map(x => el('article', null, el('button', { onclick: () => apri(x) }, el('h3', null, x.titolo)), x.testo ? el('p', { class: 't' }, x.testo) : null, sotto(x)))),
      el('div', { class: 'sezioni' }, ...v.sezioni.map(z => el('section', null, el('h3', null, TEMI[z.tema]), ...z.voci.map(x => el('article', null, el('button', { onclick: () => apri(x) }, el('h4', null, x.titolo)), sotto(x)))))),
      v.modello ? el('p', { class: 'meta', style: 'margin-top:22px' }, `Apertura e testi principali scritti dall'IA sul tuo PC (${v.modello}) a partire dalle notizie raccolte. Possono contenere errori.`) : null))
  }
  // ---- scelte ----
  const salva = async o => { try { S = await chiama('metti_opzioni', { opzioni: o }); mostra() } catch (e) { avviso(e) } }
  const cambia = f => { const o = structuredClone(S.opzioni); f(o); S.opzioni = o; return salva(o) }
  const spunta = (testo, si, f, extra) => el('label', { class: 'spunta', title: extra }, el('input', { type: 'checkbox', checked: si, onchange: e => f(e.target.checked) }), el('span', null, testo))
  const alterna = (l, x, si) => si ? [...new Set([...l, x])] : l.filter(y => y !== x)
  const SEZ = { argomenti: 'Argomenti', interessi: 'Cosa seguo', fonti: 'Fonti', ia: 'IA locale', programma: 'Programma' }
  function scelte(quale = 'argomenti') {
    const c = pagina('Le tue scelte'), nav = el('nav'), corpo = el('div')
    c.append(el('div', { class: 'scelte' }, nav, corpo))
    const vai = k => {
      nav.replaceChildren(...Object.entries(SEZ).map(([x, n]) => el('button', { 'aria-pressed': String(x === k), onclick: () => vai(x) }, n)))
      corpo.replaceChildren(...{ argomenti, interessi, fonti, ia: iaLocale, programma }[k](() => vai(k))); c.scrollTop = 0
    }
    vai(quale)
  }
  const argomenti = () => [el('h3', null, 'Argomenti'), el('p', { class: 'aiuto' }, 'Quelli spenti spariscono dalla prima pagina, dalla mappa e dal riepilogo, e le loro fonti non vengono più lette.'),
    el('div', { class: 'griglia' }, ...Object.entries(TEMI).map(([k, n]) => spunta(n, !S.opzioni.temi_spenti.includes(k), si => cambia(o => o.temi_spenti = alterna(o.temi_spenti, k, !si)))))]
  function parole(campo, segna, ridisegna) {
    const agg = () => { const v = i.value.trim(); if (v.length < 2) return; cambia(o => o[campo] = [...new Set([...o[campo], v])]).then(ridisegna) }
    const i = el('input', { class: 'campo', placeholder: segna, 'aria-label': segna, onkeydown: e => { if (e.key === 'Enter') agg() } })
    return [el('div', { class: 'fila' }, i, el('button', { class: 'vuoto-b', onclick: agg }, 'Aggiungi')), el('div', { class: 'parole' }, ...S.opzioni[campo].map(p => el('button', { title: 'Togli', 'aria-label': 'Togli ' + p, onclick: () => cambia(o => o[campo] = o[campo].filter(x => x !== p)).then(ridisegna) }, p, ' ', svg('m5 5 10 10M15 5 5 15'))))]
  }
  const interessi = rid => [el('h3', null, 'Cosa seguo'), el('p', { class: 'aiuto' }, 'Le notizie che riguardano queste regioni o contengono queste parole salgono in prima pagina e si raccolgono in “Per me”.'),
    el('h4', null, 'Regioni'), el('div', { class: 'griglia' }, ...[...S.regioni].sort().map(r => spunta(r, S.opzioni.regioni.includes(r), si => cambia(o => o.regioni = alterna(o.regioni, r, si))))),
    el('h4', null, 'Parole da seguire'), ...parole('parole', 'Per esempio: phishing, Alta velocità, Lazio', rid),
    el('h4', null, 'Parole da nascondere'), ...parole('escluse', 'Le notizie che le contengono non si vedono più', rid)]
  function fonti(rid) {
    const att = S.fonti.filter(f => !S.opzioni.fonti_spente.includes(f.id)), ok = att.filter(f => f.stato?.ok).length, guaste = att.filter(f => f.stato && !f.stato.ok).length
    const url = el('input', { class: 'campo', placeholder: 'Indirizzo del feed, per esempio https://www.sito.it/feed/', 'aria-label': 'Indirizzo del feed' }), nome = el('input', { class: 'campo', placeholder: 'Nome (facoltativo)', 'aria-label': 'Nome' })
    const te = el('select', { 'aria-label': 'Argomento' }, el('option', { value: 'auto' }, 'Argomento: decide Flashpoint'), ...Object.entries(TEMI).map(([k, n]) => el('option', { value: k }, n)))
    const re = el('select', { 'aria-label': 'Regione' }, el('option', { value: '' }, 'Tutta Italia'), ...[...S.regioni].sort().map(r => el('option', null, r)))
    const b = el('button', { class: 'pieno', onclick: async () => {
      if (!url.value.trim()) return url.focus()
      b.disabled = true; b.textContent = 'Provo a leggerla'
      try { await chiama('aggiungi_fonte', { url: url.value, nome: nome.value, tema: te.value, regione: re.value }); S = await chiama('stato'); mostra(); rid(); avviso('Fonte aggiunta.') } catch (e) { avviso(e); b.disabled = false; b.textContent = 'Aggiungi' }
    } }, 'Aggiungi')
    const gr = new Map(); for (const f of S.fonti) { const k = f.mia ? 'Le tue fonti' : f.testata; gr.set(k, [...gr.get(k) || [], f]) }
    const riga = (f, solo) => { const si = !S.opzioni.fonti_spente.includes(f.id)
      return el('div', { class: 'fonte' }, spunta(f.mia ? f.testata : solo ? `${f.testata}` : f.nome, si, x => cambia(o => o.fonti_spente = alterna(o.fonti_spente, f.id, !x)), f.url),
        f.mia ? el('button', { class: 'lega', onclick: async () => { try { await chiama('togli_fonte', { id: f.id }); S = await chiama('stato'); mostra(); rid() } catch (e) { avviso(e) } } }, 'Togli') : !si ? el('span', { class: 'meta' }, 'spenta') : !f.stato ? el('span', { class: 'meta' }, 'non ancora letta') : f.stato.ok ? el('span', { class: 'meta' }, f.lingua === 'en' ? 'in inglese' : 'funziona') : el('span', { class: 'guasto' }, f.stato.errore)) }
    const molte = [], singole = []
    for (const [k, v] of gr) (v.length > 1 || k === 'Le tue fonti' ? molte : singole).push([k, v])
    const rotte = att.filter(f => f.stato && !f.stato.ok)
    const copia = async () => { try { await navigator.clipboard.writeText(`Flashpoint ${S.versione}, fonti che non rispondono\n` + rotte.map(f => `${f.testata}, ${f.nome}: ${f.stato.errore} (${f.url})`).join('\n')); avviso('Elenco copiato.') } catch { avviso('Non riesco a copiare l’elenco.') } }
    molte.sort((a, b) => (b[0] === 'Le tue fonti') - (a[0] === 'Le tue fonti'))
    return [el('h3', null, 'Fonti'), el('p', { class: 'aiuto' }, `Feed gratuiti pubblicati dalle testate e dagli enti. ${ok} rispondono${guaste ? `, ${guaste} no: Flashpoint riprova a ogni raccolta, oppure puoi spegnerle` : ''}.`),
      el('h4', null, 'Aggiungi una fonte'), el('div', { class: 'fila' }, url), el('div', { class: 'fila', style: 'margin-top:10px' }, nome, te, re, b),
      rotte.length ? el('div', { class: 'gruppo-f' }, el('div', { class: 'fila', style: 'margin-bottom:8px' }, el('h4', { style: 'margin:0;flex:1' }, 'Non rispondono'), el('button', { class: 'vuoto-b', onclick: copia }, 'Copia l’elenco')), ...rotte.map(f => riga({ ...f, testata: f.testata + ', ' + f.nome }, true))) : '',
      ...molte.map(([k, v]) => el('div', { class: 'gruppo-f' }, el('h4', null, k), ...v.map(f => riga(f)))), el('div', { class: 'gruppo-f' }, el('h4', null, 'Altre testate'), ...singole.sort((a, b) => a[0].localeCompare(b[0])).map(([, v]) => riga(v[0], true)))]
  }
  function iaLocale(rid) {
    const o = S.opzioni, ind = el('input', { class: 'campo', value: o.ia_url, placeholder: 'Vuoto: la cerca da solo', 'aria-label': 'Indirizzo', onchange: e => cambia(o => o.ia_url = e.target.value.trim()).then(rid) })
    const prova = el('button', { class: 'vuoto-b', onclick: async () => { prova.disabled = true; prova.textContent = 'Cerco'; try { S.ia = await chiama('cerca_ia') } catch (e) { avviso(e) } rid() } }, 'Cerca di nuovo')
    return [el('h3', null, 'IA locale'), el('p', { class: 'aiuto' }, 'Se sul PC è acceso Strata, Ollama, Basalt o LM Studio, Flashpoint lo usa per i riassunti, il riepilogo e i titoli stranieri. I testi non escono dal servizio che scegli.'),
      spunta('Usa l’IA locale', o.ia, si => cambia(o => o.ia = si).then(rid)), spunta('Traduci in italiano i titoli stranieri', o.traduci, si => cambia(o => o.traduci = si)),
      el('h4', null, 'Stato'), el('div', { class: 'fila' }, el('span', null, !o.ia ? 'Spenta.' : S.ia ? `Collegata a ${S.ia.nome}.` : 'Nessuna IA trovata: tutto il resto funziona lo stesso.'), o.ia ? prova : null),
      S.ia ? el('h4', null, 'Modello') : null, S.ia ? el('select', { 'aria-label': 'Modello', onchange: e => cambia(o => o.ia_modello = e.target.value).then(rid) }, ...S.ia.modelli.map(m => el('option', { selected: m === S.ia.modello }, m))) : null,
      el('h4', null, 'Indirizzo del servizio'), ind, el('p', { class: 'meta', style: 'margin-top:8px' }, 'Per un altro computer di casa, per esempio http://192.168.1.20:8080')].filter(Boolean)
  }
  // Le note su GitHub sono in Markdown: qui bastano le righe, senza i segni
  const leggibile = t => t.replace(/\r/g, '').replace(/^#+\s*/gm, '').replace(/^[-*]\s+/gm, '• ').replace(/\*\*|`/g, '').replace(/\*([^*\n]+)\*/g, '$1').replace(/\[([^\]]+)\]\([^)]*\)/g, '$1').replace(/^SHA-256:.*$/gm, '').trim()
  function aggiornamento(rid) {
    const box = el('div')
    const cerca = el('button', { class: 'vuoto-b', onclick: async () => {
      cerca.disabled = true; cerca.textContent = 'Controllo'
      try { if (await cercaNuova(false)) return rid(); cerca.replaceWith(el('span', { class: 'meta' }, 'Hai già l’ultima versione.')) } catch (e) { avviso(e); cerca.disabled = false; cerca.textContent = 'Controlla adesso' }
    } }, 'Controlla adesso')
    if (!nuova) box.append(el('div', { class: 'fila' }, el('span', null, `Hai la versione ${S.versione}.`), cerca))
    else {
      const barra = el('div', { class: 'barra', hidden: true }, el('i')), passo = el('p', { class: 'meta', id: 'passo-agg' })
      const b = el('button', { class: 'pieno', onclick: async () => {
        b.disabled = true; barra.hidden = false; passo.textContent = 'Scarico la nuova versione.'
        try { await chiama('installa_aggiornamento'); passo.textContent = 'Flashpoint si chiude e si riapre aggiornato.' } catch (e) { avviso(e); b.disabled = false; barra.hidden = true; passo.textContent = '' }
      } }, 'Aggiorna e riapri')
      box.append(el('p', null, `È uscita la versione ${nuova.versione}, ${num(nuova.peso / 1048576, 1)} MB. Hai la ${S.versione}. Scelte, notizie e riepiloghi restano.`), nuova.note ? el('div', { class: 'novita' }, leggibile(nuova.note)) : '', el('div', { class: 'fila' }, b), barra, passo)
    }
    return [el('h4', null, 'Aggiornamento'), box, spunta('Cerca da solo le nuove versioni, una volta al giorno', S.opzioni.aggiornamenti, si => cambia(o => o.aggiornamenti = si))]
  }
  function programma(rid) {
    const o = S.opzioni, sc = (et, val, voci, f) => el('div', null, el('h4', null, et), el('select', { 'aria-label': et, onchange: e => f(e.target.value) }, ...voci.map(([v, n]) => el('option', { value: String(v), selected: String(v) === String(val) }, n))))
    return [el('h3', null, 'Programma'), ...aggiornamento(rid),
      sc('Cerca notizie ogni', o.minuti, [[5, '5 minuti'], [10, '10 minuti'], [20, '20 minuti'], [30, '30 minuti'], [60, 'Un’ora']], v => cambia(o => o.minuti = +v)),
      sc('Prepara il riepilogo', o.ora_riepilogo, [[24, 'Solo quando lo chiedo'], ...[7, 8, 12, 13, 18, 19, 20, 21, 22].map(h => [h, `Ogni giorno alle ${h}`])], v => cambia(o => o.ora_riepilogo = +v)),
      sc('Dimensione del testo', o.testo, [['normale', 'Normale'], ['grande', 'Grande']], v => cambia(o => o.testo = v)),
      el('h4', null, 'Informazioni'), el('p', { class: 'aiuto' }, `Flashpoint ${S.versione}. Il riepilogo automatico si prepara se il programma è aperto. Le notizie restano sul PC per due settimane, i riepiloghi per sempre.`),
      el('p', { class: 'aiuto' }, 'Titoli e sommari appartengono alle rispettive testate e qui si leggono come in un normale lettore RSS. Dati: INGV; Dipartimento della Protezione Civile (CC-BY 4.0); GDACS; CISA; Banca centrale europea. Confini delle regioni: ISTAT, openpolis (CC-BY). Carta del mondo: Natural Earth.')]
  }
  return { scheda, chiudi, scelte, riepilogo }
})()
