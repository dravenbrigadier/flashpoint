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
    const versioni = el('div'), ia = el('div'), segnali = el('div'), storia = el('div'), nuove = el('div')
    b.replaceChildren(
      el('div', { class: 'testa-s' }, el('div', { class: 'meta' }, [TEMI[s.tema], s.luogo || s.regione, fa(s.data)].filter(Boolean).join(', ')), croce()),
      el('h2', null, s.titolo), s.originale ? el('div', { class: 'meta' }, 'Titolo originale: ' + s.originale) : '', nuove, el('p', null, s.sommario), segnali, ia, storia,
      el('h3', null, s.testate > 1 ? `Come la raccontano ${s.testate} testate` : 'La fonte'), versioni)
    segnalata(segnali, s)
    b.hidden = false; b.scrollTop = 0; $('#velo').hidden = false; b.querySelector('.icona').focus({ preventScroll: true })
    $$(`[data-id="${s.id}"]`).forEach(x => x.classList.add('letta'))
    let letta = 0
    const riga = v => el('article', { class: 'versione' }, el('div', null, el('strong', null, v.testata, letta && v.data > letta ? el('span', { class: 'nuovo' }, 'nuovo') : null), el('span', { class: 'meta' }, fa(v.data))), el('p', { class: 't' }, v.titolo), v.sommario && s.testate > 1 ? el('p', null, v.sommario) : null,
      el('button', { class: 'lega', onclick: () => chiama('apri', { id: v.id }).catch(avviso) }, 'Leggi su ' + v.testata))
    versioni.replaceChildren(...s.versioni.map(riga))
    try {
      const d = await chiama('dettagli', { id: s.id })
      if (aperta !== s.id) return
      // Si segnala solo a chi torna dopo un po', non a chi riapre la scheda appena chiusa
      if (d.letta_il && Date.now() / 1000 - d.letta_il > 1800) letta = d.letta_il
      const n = letta ? d.versioni.filter(v => v.data > letta).length : 0
      if (n) nuove.replaceChildren(el('div', { class: 'dopo' }, `Dall’ultima volta che l’hai aperta, ${fa(letta)}: ${n === 1 ? 'un articolo nuovo' : n + ' articoli nuovi'}.`))
      if (d.versioni.length) versioni.replaceChildren(...d.versioni.map(riga))
      bloccoFilo(storia, s, letta)
      bloccoIa(ia, s, d)
    } catch (e) { if (aperta === s.id) avviso(e) }
  }
  // ---- il filo della storia ----
  const giornoDi = t => { const d = new Date(t * 1000), o = new Date(), ieri = new Date(o - 864e5); return d.toDateString() === o.toDateString() ? 'Oggi' : d.toDateString() === ieri.toDateString() ? 'Ieri' : (x => x[0].toUpperCase() + x.slice(1))(d.toLocaleDateString('it-IT', { weekday: 'long', day: 'numeric', month: 'long' })) }
  const apriPasso = p => { const s = S.storie.find(s => s.id === p.id || s.versioni.some(v => v.id === p.id)); s ? scheda(s) : chiama('apri', { id: p.id }).catch(avviso) }
  // Un giorno, poi i suoi passi: il titolo è sempre quello di una testata
  function linea(passi) {
    const r = []; let g = ''
    for (const p of passi) {
      const x = giornoDi(p.data)
      if (x !== g) { r.push(el('li', { class: 'giorno' }, x)); g = x }
      r.push(el('li', { class: 'passo' + (p.qui ? ' qui' : '') + (p.nuovo ? ' fresco' : '') }, el('button', { 'aria-current': p.qui ? 'true' : null, onclick: () => p.qui || apriPasso(p) }, el('b', null, p.titolo), el('span', { class: 'meta' }, [p.qui ? 'questa notizia' : p.testate > 1 ? testate(p.testate) : p.testata, 'ore ' + ora(p.data)].join(', ')))))
    }
    return el('ol', { class: 'linea' }, ...r)
  }
  function bloccoFilo(box, s, letta) {
    const seguo = () => S.storie.find(x => x.id === s.id)?.filo || s.filo
    const segui = el('button', { class: 'vuoto-b' })
    const scrivi = () => { segui.textContent = seguo() ? 'Non seguirla più' : 'Segui questa storia'; segui.title = seguo() ? '' : 'Flashpoint raccoglie da solo gli sviluppi e li conserva finché vuoi' }
    segui.onclick = async () => { const si = !seguo(); segui.disabled = true; try { S = await chiama('segui', { id: s.id, si }); if (!si) s.filo = ''; mostra(); avviso(si ? 'Ora segui questa storia: gli sviluppi arrivano in “Per me”.' : 'Non segui più questa storia.') } catch (e) { avviso(e) } segui.disabled = false; scrivi() }
    scrivi()
    const vedi = el('button', { class: 'vuoto-b', onclick: async () => {
      vedi.disabled = true; vedi.textContent = S.ia ? 'L’IA sta ricostruendo' : 'Cerco nei giorni scorsi'
      try {
        const f = await chiama('filo', { id: s.id, da: letta })
        if (aperta !== s.id) return
        const c = f.cambiato
        corpo.replaceChildren(...[c ? el('div', { class: 'cambiato' }, el('h4', null, c.da ? `Da quando l’hai letta, ${fa(c.da)}` : 'L’ultimo sviluppo'), ...c.frasi.map(x => el('p', null, x.testo, ' ', el('span', { class: 'chi-lo-dice' }, ...nomi(x.fonti))))) : null,
          f.passi.length > 1 ? linea(f.passi) : el('p', { class: 'meta' }, 'Nelle ultime due settimane non trovo altre notizie su questa vicenda. Se la segui, gli sviluppi si aggiungono qui.'),
          el('p', { class: 'meta' }, f.con_ia ? 'I titoli sono quelli delle testate: l’IA locale sceglie quali appartengono alla stessa vicenda e può sbagliare.' : 'Senza IA locale si collegano solo le notizie che si somigliano molto.')].filter(Boolean))
        vedi.remove()
      } catch (e) { avviso(e); vedi.disabled = false; vedi.textContent = 'Ricostruisci la vicenda' }
    } }, 'Ricostruisci la vicenda')
    const corpo = el('div')
    box.replaceChildren(el('h3', null, 'Il filo della storia'), corpo, el('div', { class: 'fila', style: 'margin-top:10px' }, vedi, segui))
  }
  async function fili() {
    const c = pagina('Storie seguite')
    let v
    try { v = (await chiama('fili')).fili } catch (e) { return avviso(e) }
    if (!c.isConnected) return
    S.fili.forEach(f => f.nuove = 0); mostra()
    if (!v.length) return c.replaceChildren(el('div', { class: 'attesa' }, el('h3', null, 'Non segui ancora nessuna storia'), el('p', null, 'Apri una notizia e premi “Segui questa storia”: Flashpoint raccoglie gli sviluppi e li conserva finché vuoi.')))
    c.replaceChildren(el('div', { class: 'fili' }, ...v.map(f => {
      const tutti = f.passi, breve = tutti.length > 6, box = el('div')
      const disegna = si => box.replaceChildren(linea(si ? tutti : tutti.slice(-5)), breve && !si ? el('button', { class: 'lega', onclick: () => disegna(true) }, `Mostra anche i ${tutti.length - 5} passi precedenti`) : '')
      disegna(false)
      const art = el('article', null, el('header', null, el('h3', null, f.titolo), el('div', { class: 'meta' }, [f.nuove ? el('span', { class: 'seguita' }, f.nuove === 1 ? 'Uno sviluppo nuovo. ' : f.nuove + ' sviluppi nuovi. ') : null, `Seguita dal ${new Date(f.dal * 1000).toLocaleDateString('it-IT', { day: 'numeric', month: 'long' })}`].filter(Boolean)),
        el('button', { class: 'lega', onclick: async () => { try { S = await chiama('segui', { id: f.id, si: false }); mostra(); art.remove(); if (!$('.fili article')) fili() } catch (e) { avviso(e) } } }, 'Non seguirla più')), box)
      return art
    })))
  }
  // ---- angoli ciechi ----
  async function angoli(rifai = false) {
    const di_nuovo = el('button', { class: 'vuoto-b', disabled: true, onclick: () => angoli(true) }, 'Ricontrolla')
    const c = pagina('Angoli ciechi', di_nuovo)
    if (!S.ia) return c.replaceChildren(serveIa('Per confrontare notizie in lingue diverse serve l’IA locale.'))
    c.replaceChildren(el('div', { class: 'attesa' }, el('h3', null, 'Confronto le testate'), el('p', { id: 'passo-a' }, 'Può servire un minuto.')))
    let v
    try { v = await chiama('angoli', { rifai }) } catch (e) { if (c.isConnected) { di_nuovo.disabled = false; c.replaceChildren(el('div', { class: 'attesa' }, el('h3', null, 'Il confronto non è riuscito'), el('p', null, String(e)))) } return }
    if (!c.isConnected) return
    di_nuovo.disabled = false
    const voce = x => el('article', null, el('button', { onclick: () => apriPasso(x) }, el('h3', null, x.titolo)), x.sommario ? el('p', null, x.sommario) : null, el('div', { class: 'meta' }, `${x.testate.join(', ')}. ${(t => t[0].toUpperCase() + t.slice(1))(fa(x.data))}`))
    const lato = (t, spiega, l, niente) => el('section', null, el('h2', null, t), el('p', { class: 'aiuto' }, spiega), ...(l.length ? l.map(voce) : [el('p', { class: 'niente' }, niente)]))
    c.replaceChildren(el('div', { class: 'angoli' },
      lato('Ne parla l’estero, non l’Italia', 'Raccontate da almeno due testate straniere e da nessuna italiana.', v.estero, 'Nelle ultime 48 ore le testate italiane hanno raccontato tutto quello che c’è su almeno due straniere.'),
      lato('Ne parla l’Italia, non l’estero', 'Notizie dal mondo riprese da almeno tre testate italiane e da nessuna straniera.', v.italia, 'Nelle ultime 48 ore non trovo notizie dal mondo raccontate solo in Italia.'),
      el('p', { class: 'meta' }, `Ultime 48 ore, controllate ${fa(v.quando)}. Il confronto riguarda ${v.testate_estere} testate straniere e ${v.testate_italiane} italiane, quelle che Flashpoint legge: altre possono averne parlato. Le notizie uscite da meno di tre ore non contano ancora. L’IA locale può sbagliare.`)))
  }
  const passoAngoli = t => { const p = $('#passo-a'); if (p) p.textContent = t + '.' }
  const serveIa = t => el('div', { class: 'attesa' }, el('h3', null, 'Serve l’IA locale'), el('p', null, t), el('button', { class: 'pieno', style: 'margin-top:16px', onclick: () => scelte('ia') }, 'Collega l’IA'))
  // ---- scheda cyber ----
  const TIPI = { attacco: 'Attacchi', falla: 'Falle', truffa: 'Truffe', indagine: 'Indagini' }
  let cy = { tipo: '', italia: false, giorni: 30 }, ridisegnaCasi = null
  function cyber() {
    const periodo = el('select', { 'aria-label': 'Periodo', onchange: e => { cy.giorni = +e.target.value; carica() } }, ...[[7, 'Ultimi 7 giorni'], [30, 'Ultimi 30 giorni'], [90, 'Ultimi tre mesi'], [366, 'Ultimo anno']].map(([v, n]) => el('option', { value: v, selected: v === cy.giorni }, n)))
    const c = pagina('Scheda cyber', periodo), box = el('div', { class: 'cyber' })
    c.append(box)
    let v = null
    async function carica() { try { v = await chiama('casi', { giorni: cy.giorni }); if (c.isConnected) disegna() } catch (e) { avviso(e) } }
    const campo = (n, x) => x ? el('div', null, el('dt', null, n), el('dd', null, x)) : null
    const falla = f => el('button', { class: 'cve' + (f.sfruttata ? ' usata' : ''), title: f.sfruttata ? `${f.prodotto}: nel catalogo CISA delle falle già sfruttate dal ${f.dal.split('-').reverse().join('/')}` : 'Apri la descrizione', onclick: () => ente('https://nvd.nist.gov/vuln/detail/' + f.cve) }, el('b', null, f.cve), f.sfruttata ? el('span', null, f.ransomware ? 'già sfruttata, anche nei ransomware' : 'già sfruttata') : null)
    const caso = x => el('article', { class: 'caso' }, el('time', null, new Date(x.data * 1000).toLocaleDateString('it-IT', { day: 'numeric', month: 'short' }), el('span', { class: 'meta' }, { attacco: 'attacco', falla: 'falla', truffa: 'truffa', indagine: 'indagine' }[x.tipo])),
      el('div', null, el('button', { onclick: () => apriPasso(x.notizie[0]) }, el('h3', null, x.colpito || x.titolo)), x.colpito ? el('p', null, x.titolo) : null,
        x.settore || x.attore || x.metodo ? el('dl', null, campo('Settore', x.settore), campo(x.tipo === 'indagine' ? 'Nome' : 'Attribuito a', x.attore), campo('Come', x.metodo)) : null,
        x.falle.length ? el('div', { class: 'cve-l' }, ...x.falle.slice(0, 6).map(falla), x.falle.length > 6 ? el('span', { class: 'meta' }, `e altre ${x.falle.length - 6}`) : null) : null,
        el('div', { class: 'meta' }, x.notizie.length > 1 ? [`${x.notizie.length} notizie: `, ...x.notizie.slice(0, 4).map((n, i) => el('button', { class: 'chi', title: n.titolo, onclick: () => apriPasso(n) }, (i ? ', ' : '') + n.testata + ' ' + new Date(n.data * 1000).toLocaleDateString('it-IT', { day: 'numeric', month: 'short' })))] : x.notizie[0].testate > 1 ? testate(x.notizie[0].testate) : x.notizie[0].testata)))
    function disegna() {
      const tutti = v.casi.filter(x => !cy.italia || x.italia), l = tutti.filter(x => !cy.tipo || x.tipo === cy.tipo), n = t => tutti.filter(x => x.tipo === t).length
      const lettura = v.da_leggere ? `L’IA sta leggendo le notizie: ${v.letti} di ${v.da_leggere}.` : v.errore ? `La lettura si è interrotta: ${v.errore} Riprende alla prossima raccolta.` : !S.ia ? 'L’IA locale non è collegata: si vedono solo le falle con un codice CVE.' : ''
      const lato = (t, x) => x.length ? el('section', null, el('h4', null, t), ...x.map(y => el('div', { class: 'dato' }, el('span', null, y.nome), el('strong', null, y.casi)))) : null
      const gravi = tutti.flatMap(x => x.falle.filter(f => f.sfruttata)).length, alto = c.scrollTop
      box.replaceChildren(el('div', null,
        el('div', { class: 'fila' }, el('div', { class: 'scambio', role: 'group', 'aria-label': 'Tipo' }, el('button', { 'aria-pressed': String(!cy.tipo), onclick: () => { cy.tipo = ''; disegna() } }, `Tutti ${tutti.length}`), ...Object.entries(TIPI).map(([k, t]) => el('button', { 'aria-pressed': String(cy.tipo === k), onclick: () => { cy.tipo = k; disegna() } }, `${t} ${n(k)}`))), spunta('Solo Italia', cy.italia, si => { cy.italia = si; disegna() })),
        lettura ? el('p', { class: 'meta', role: 'status', style: 'margin-top:12px' }, lettura) : null,
        ...(l.length ? l.slice(0, 150).map(caso) : [el('p', { class: 'niente' }, v.da_leggere ? 'I primi casi compaiono qui tra poco.' : 'Nessun caso con queste scelte.')])),
        el('aside', null, lato('Settori più colpiti', v.settori), lato('Nomi citati', v.gruppi), gravi ? el('p', { class: 'grave' }, gravi === 1 ? 'Una falla di questo elenco è già sfruttata.' : `${gravi} falle di questo elenco sono già sfruttate.`) : null,
          el('p', { class: 'meta' }, `Settore, nomi e metodo li ricava l’IA locale da titoli e sommari. I nomi che nel testo non ci sono vengono tolti, e quello che la notizia non dice manca. ${v.dal ? `Il registro parte dal ${new Date(v.dal * 1000).toLocaleDateString('it-IT', { day: 'numeric', month: 'long' })} e dura un anno. ` : ''}Falle sfruttate: catalogo CISA.`)))
      c.scrollTop = alto
    }
    ridisegnaCasi = () => { if (c.isConnected) carica() }
    carica()
  }
  const passoCasi = () => ridisegnaCasi?.()
  function segnalata(box, s) {
    box.replaceChildren(...(s.sentinelle || []).map(x => el('div', { class: 'segnale' }, el('div', null, el('strong', null, 'Sentinella: ' + x.testo), x.motivo ? el('p', null, x.motivo + '.') : null),
      el('button', { class: 'lega', title: 'Toglie la segnalazione e lo ricorda per le prossime', onclick: async () => {
        try { S = await chiama('non_c_entra', { id: s.id, testo: x.testo }); mostra(); s.sentinelle = s.sentinelle.filter(y => y !== x); segnalata(box, s) } catch (e) { avviso(e) }
      } }, 'Non c’entra'))))
  }
  const nomi = f => f.map(x => el('button', { class: 'chi', title: 'Apri l’articolo, ' + fa(x.data), onclick: () => chiama('apri', { id: x.id }).catch(avviso) }, x.testata))
  function confronto(c) {
    const gruppo = (t, spiega, v) => v.length ? el('section', null, el('h4', null, t), spiega ? el('p', { class: 'meta' }, spiega) : null, ...v) : null
    const fatto = x => el('div', { class: 'fatto' }, el('p', null, x.testo), el('div', { class: 'chi-lo-dice' }, ...nomi(x.fonti)))
    const niente = !c.comune.length && !c.solo.length && !c.contrasti.length
    return el('div', { class: 'confronto' }, niente ? el('p', null, 'Le versioni sono troppo brevi o troppo simili: non c’è nulla di sicuro da confrontare.') : null,
      gruppo('Non coincidono', 'Dal più vecchio al più recente: a volte è solo un aggiornamento.', c.contrasti.map(x => el('div', { class: 'fatto' }, el('div', { class: 'su' }, x.su), ...x.versioni.map(v => el('div', { class: 'lato' }, el('time', null, ora(Math.max(...v.fonti.map(f => f.data)))), el('div', null, el('p', null, v.dice), el('div', { class: 'chi-lo-dice' }, ...nomi(v.fonti)))))))),
      gruppo('In comune', '', c.comune.map(fatto)), gruppo('Lo riporta una sola testata', '', c.solo.map(fatto)),
      el('p', { class: 'meta' }, `L’IA ha confrontato i testi di ${c.testate} testate. Numeri e nomi che non tornano con le fonti sono stati scartati.`))
  }
  function bloccoIa(box, s, d) {
    const nome = S.ia ? `${S.ia.nome}, ${S.ia.modello}` : ''
    const parti = []
    if (d.riassunto) parti.push(el('p', null, d.riassunto), el('div', { class: 'meta' }, `Riassunto scritto dall’IA locale${nome ? ' (' + nome + ')' : ''} dai testi qui sotto. Può sbagliare: per i dettagli apri le fonti.`))
    if (d.confronto) parti.push(confronto(d.confronto))
    const fa = (testo, attesa, comando, campo) => {
      const b = el('button', { class: 'vuoto-b', onclick: async () => {
        $$('button', azioni).forEach(x => x.disabled = true); b.textContent = attesa
        try { const r = await chiama(comando, { id: s.id }); if (aperta === s.id) bloccoIa(box, s, { ...d, [campo]: r }) } catch (e) { avviso(e); $$('button', azioni).forEach(x => x.disabled = false); b.textContent = testo }
      } }, testo)
      return b
    }
    const azioni = el('div', { class: 'fila' })
    if (S.ia && !d.riassunto) azioni.append(fa('Riassumi', 'L’IA sta leggendo', 'riassumi', 'riassunto'))
    if (S.ia && !d.confronto && s.testate > 1) azioni.append(fa('Confronta le testate', 'L’IA sta confrontando', 'confronta', 'confronto'))
    if (azioni.children.length) parti.push(azioni)
    box.replaceChildren(...(parti.length ? [el('div', { class: 'ia' }, ...parti)] : []))
  }
  // ---- domande all'archivio ----
  let colloquio = []
  function esempi() {
    const r = S.opzioni.regioni[0], v = ['Che cosa è successo oggi in Italia?', r ? `Che cosa è successo questa settimana in ${r}?` : 'Quali sono le notizie più importanti della settimana?']
    if (!S.opzioni.temi_spenti.includes('cyber')) v.push('Quali attacchi informatici ci sono stati in Italia negli ultimi giorni?')
    const c = S.storie.find(s => s.testate > 3 && s.luogo && s.tema !== 'mondo')
    if (c) v.push(`Che cosa sappiamo su: ${c.titolo.replace(/[.?!]$/, '')}?`)
    return v.slice(0, 4)
  }
  function domande(testo = '') {
    const da_capo = el('button', { class: 'vuoto-b', onclick: () => { colloquio = []; disegna(); campo.focus() } }, 'Ricomincia')
    const c = pagina('Chiedi alle notizie', da_capo)
    const campo = el('input', { class: 'campo', 'aria-label': 'Domanda', placeholder: 'Per esempio: che cosa è successo questa settimana con la manovra?', maxlength: '500', onkeydown: e => { if (e.key === 'Enter' && !e.isComposing) chiedi(campo.value) } })
    const invia = el('button', { class: 'pieno', onclick: () => chiedi(campo.value) }, 'Chiedi'), lista = el('div')
    c.append(el('div', { class: 'domande' }, el('div', { class: 'fila chiedi' }, campo, invia), lista))
    async function chiedi(t) {
      t = t.trim()
      if (t.length < 3 || invia.disabled) return
      const prima = colloquio.filter(x => x.r?.trovato).slice(-2).map(x => ({ domanda: x.domanda, risposta: x.r.frasi.map(f => f.testo).join(' ') })), x = { domanda: t }
      colloquio.push(x); campo.value = ''; invia.disabled = da_capo.disabled = true; disegna(); c.scrollTop = 0
      try { x.r = await chiama('domanda', { domanda: t, prima }) } catch (e) { x.errore = String(e) }
      invia.disabled = da_capo.disabled = false; disegna(); if (c.isConnected) campo.focus()
    }
    const apri = f => { const s = S.storie.find(s => s.id === f.id || s.versioni.some(v => v.id === f.id)); s ? scheda(s) : chiama('apri', { id: f.id }).catch(avviso) }
    function risposta(x) {
      const r = x.r
      if (x.errore) return el('p', { class: 'esito' }, x.errore)
      if (!r) return el('p', { class: 'esito aspetta', role: 'status' }, el('i', { class: 'lume' }), el('span', { class: 'passo-d' }, 'Capisco che cosa cercare'))
      const giorni = Math.max(1, Math.ceil((Date.now() / 1000 - r.da) / 86400)), dove = `${num(r.archivio)} articoli ${giorni === 1 ? 'dell’ultimo giorno' : `degli ultimi ${giorni} giorni`}`
      if (!r.trovato) return el('p', { class: 'esito' }, `Tra ${dove} non trovo di che rispondere. Prova con altre parole o con una domanda meno precisa: Flashpoint conserva due settimane di notizie.`)
      const n = new Map(r.fonti.map(f => [f.n, f])), par = []
      for (const f of r.frasi) {
        if (f.capo || !par.length) par.push(el('p'))
        const incerta = !f.fonti.length || f.dubbi.length
        par.at(-1).append(el('span', { class: incerta ? 'incerta' : null, title: !incerta ? null : f.fonti.length ? 'Non trovo nelle fonti: ' + f.dubbi.join(', ') : 'L’IA non ha indicato da dove viene' }, f.testo),
          ...f.fonti.filter(k => n.has(k)).map(k => el('button', { class: 'nota', title: n.get(k).testata + ': ' + n.get(k).titolo, 'aria-label': 'Fonte ' + k + ', ' + n.get(k).testata, onclick: () => apri(n.get(k)) }, k)), ' ')
      }
      const dubbi = [...new Set(r.frasi.filter(f => f.fonti.length).flatMap(f => f.dubbi))], senza = r.frasi.some(f => !f.fonti.length)
      return el('div', { class: 'risposta' }, el('div', { class: 'parla' }, ...par,
        dubbi.length || senza ? el('p', { class: 'attento' }, [dubbi.length ? `Da verificare: ${dubbi.join(', ')}. Non ${dubbi.length > 1 ? 'compaiono' : 'compare'} nelle fonti citate.` : '', senza ? 'Le frasi sottolineate senza numero non hanno una fonte.' : ''].filter(Boolean).join(' ')) : null,
        el('p', { class: 'meta' }, `${r.lette} articoli letti, scelti tra ${dove}. Risposta dell’IA locale (${r.modello}): può sbagliare, i numeri portano alle fonti.`)),
        el('ol', { class: 'fonti-d' }, ...r.fonti.map(f => el('li', null, el('button', { onclick: () => apri(f) }, el('b', null, f.n), el('span', null, f.titolo, el('span', { class: 'meta' }, `${f.testata}, ${fa(f.data)}`)))))))
    }
    function disegna() {
      da_capo.hidden = !colloquio.length
      if (!S.ia) { invia.disabled = true; lista.replaceChildren(el('div', { class: 'attesa' }, el('h3', null, 'Serve l’IA locale'), el('p', null, statoIa().righe[0]), el('button', { class: 'pieno', style: 'margin-top:16px', onclick: () => scelte('ia') }, 'Collega l’IA'))); return }
      // L'ultima domanda in cima, le precedenti sotto
      lista.replaceChildren(...(colloquio.length ? [...colloquio].reverse().map(x => el('article', null, el('h3', null, x.domanda), risposta(x)))
        : [el('p', { class: 'invito' }, 'L’IA cerca nelle ultime due settimane di notizie e risponde citando gli articoli. Puoi continuare con altre domande sullo stesso argomento.'), el('div', { class: 'esempi' }, ...esempi().map(t => el('button', { onclick: () => chiedi(t) }, t)))]))
    }
    disegna(); campo.focus()
    if (testo) chiedi(testo)
  }
  const passoDomanda = t => { const p = $('.passo-d'); if (p) p.textContent = t }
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
      v.sentinelle?.length ? el('div', { class: 'sezioni' }, ...v.sentinelle.map(z => el('section', null, el('h3', null, 'Sentinella: ' + z.tema), ...z.voci.map(x => el('article', null, el('button', { onclick: () => apri(x) }, el('h4', null, x.titolo)), sotto(x)))))) : null,
      v.modello ? el('p', { class: 'meta', style: 'margin-top:22px' }, `Apertura e testi principali scritti dall'IA sul tuo PC (${v.modello}) a partire dalle notizie raccolte. Possono contenere errori.`) : null))
  }
  // ---- scelte ----
  const salva = async o => { try { S = await chiama('metti_opzioni', { opzioni: o }); mostra() } catch (e) { avviso(e) } }
  const cambia = f => { const o = structuredClone(S.opzioni); f(o); S.opzioni = o; return salva(o) }
  const spunta = (testo, si, f, extra) => el('label', { class: 'spunta', title: extra }, el('input', { type: 'checkbox', checked: si, onchange: e => f(e.target.checked) }), el('span', null, testo))
  const alterna = (l, x, si) => si ? [...new Set([...l, x])] : l.filter(y => y !== x)
  const SEZ = { argomenti: 'Argomenti', interessi: 'Cosa seguo', fonti: 'Fonti', ia: 'IA locale', agenti: 'Agenti IA', programma: 'Programma' }
  function scelte(quale = 'argomenti') {
    const c = pagina('Le tue scelte'), nav = el('nav'), corpo = el('div')
    c.append(el('div', { class: 'scelte' }, nav, corpo))
    const vai = k => {
      nav.replaceChildren(...Object.entries(SEZ).map(([x, n]) => el('button', { 'aria-pressed': String(x === k), onclick: () => vai(x) }, n)))
      corpo.replaceChildren(...{ argomenti, interessi, fonti, ia: iaLocale, agenti, programma }[k](() => vai(k))); c.scrollTop = 0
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
  function sentinelle(rid) {
    const v = S.opzioni.sentinelle, max = 8
    const i = el('input', { class: 'campo', placeholder: 'Per esempio: attacchi informatici a ospedali, comuni o ministeri italiani', 'aria-label': 'Nuova sentinella', maxlength: '240', onkeydown: e => { if (e.key === 'Enter') agg() } })
    const agg = () => { const t = i.value.trim(); if (t.length < 4) return i.focus(); if (v.some(x => semplice(x.testo) === semplice(t))) return avviso('Questa sentinella c’è già.'); cambia(o => o.sentinelle = [...o.sentinelle, { testo: t, spenta: false }]).then(rid) }
    const quante = t => S.storie.filter(s => s.sentinelle.some(x => x.testo === t)).length
    const riga = x => { const n = quante(x.testo)
      return el('div', { class: 'fonte' }, spunta(x.testo, !x.spenta, si => cambia(o => o.sentinelle.find(y => y.testo === x.testo).spenta = !si).then(rid)), el('div', { class: 'fila' }, el('span', { class: 'meta', 'data-sentinella': x.testo }, x.spenta ? 'spenta' : n === 1 ? 'una notizia' : n ? n + ' notizie' : 'nessuna notizia'), el('button', { class: 'lega', 'aria-label': 'Togli ' + x.testo, onclick: () => cambia(o => o.sentinelle = o.sentinelle.filter(y => y.testo !== x.testo)).then(rid) }, 'Togli'))) }
    return [el('h4', null, 'Sentinelle'), el('p', { class: 'meta', style: 'margin-bottom:10px;max-width:62ch' }, 'Descrivi a parole che cosa vuoi tenere d’occhio. L’IA locale legge ogni notizia, capisce di che cosa parla anche se usa altre parole e ti dice perché l’ha scelta.'),
      v.length < max ? el('div', { class: 'fila' }, i, el('button', { class: 'vuoto-b', onclick: agg }, 'Aggiungi')) : el('p', { class: 'meta' }, `Hai raggiunto il massimo di ${max}.`),
      v.length ? el('div', { style: 'margin-top:12px' }, ...v.map(riga)) : null,
      v.length ? el('p', { class: 'meta', id: 'lettura', style: 'margin-top:8px' }, lettura()) : null].filter(Boolean)
  }
  const lettura = () => { const [f, t] = S.sentinelle_lette || [0, 0]; return !S.ia ? 'L’IA locale non è collegata: le sentinelle ripartono quando torna.' : t ? `L’IA sta leggendo le notizie: ${f} di ${t}.` : S.sentinelle_errore ? `La lettura si è interrotta: ${S.sentinelle_errore} Riprende alla prossima raccolta.` : 'Le notizie delle ultime 48 ore sono state lette.' }
  // Aggiorna i conteggi senza ridisegnare la pagina, dove l'utente può star scrivendo
  function passoSentinelle() {
    const l = $('#lettura'); if (!l) return
    l.textContent = lettura()
    $$('[data-sentinella]').forEach(x => { const n = S.storie.filter(s => s.sentinelle.some(y => y.testo === x.dataset.sentinella)).length; if (x.textContent !== 'spenta') x.textContent = n === 1 ? 'una notizia' : n ? n + ' notizie' : 'nessuna notizia' })
  }
  const interessi = rid => [el('h3', null, 'Cosa seguo'), el('p', { class: 'aiuto' }, 'Le notizie che scegli qui salgono in prima pagina e si raccolgono in “Per me”.'),
    ...sentinelle(rid),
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
  // Quello che si vede dell'IA: un solo riquadro di stato, sempre con il motivo
  const FORMATI = { openai: 'OpenAI', anthropic: 'Anthropic' }
  function statoIa() {
    const o = S.opzioni, g = S.ia_guasto
    if (!o.ia) return { tipo: 'spenta', titolo: 'Spenta', righe: ['Riassunti e traduzioni non vengono fatti. Tutto il resto funziona.'] }
    if (S.ia) return { tipo: 'si', titolo: 'Collegata a ' + (S.ia.nome === 'IA locale' ? 'un’IA locale' : S.ia.nome), righe: [`Modello ${S.ia.modello}`, `${S.ia.url}, formato ${FORMATI[S.ia.formato]}`, S.ia.nota] }
    if (!g) return { tipo: 'attesa', titolo: 'Controllo in corso', righe: ['Provo il collegamento.'] }
    return { tipo: g.attesa ? 'attesa' : 'no', titolo: g.attesa ? 'In attesa' : 'Non collegata', righe: [g.titolo + ' ' + g.aiuto, g.url] }
  }
  function iaLocale() {
    const o = S.opzioni, box = el('div')
    let esito = null, trovati = null, lavoro = '', giro = 0
    const ind = el('input', { class: 'campo', value: o.ia_url, placeholder: 'http://127.0.0.1:8080', 'aria-label': 'Indirizzo', spellcheck: 'false' })
    const chiave = el('input', { class: 'campo', type: 'password', value: o.ia_chiave, placeholder: 'Solo se il servizio la chiede', 'aria-label': 'Chiave', autocomplete: 'off' })
    const formato = el('select', { 'aria-label': 'Formato' }, ...Object.entries({ '': 'Lo capisce da solo', ...FORMATI }).map(([k, n]) => el('option', { value: k, selected: k === o.ia_formato }, n)))
    const modello = el('div'), stato = el('div', { class: 'ia-stato', role: 'status' }), elenco = el('div', { style: 'max-width:760px' })
    const conta = s => s < 1 ? 'meno di un secondo' : s < 60 ? num(s, s < 10 ? 1 : 0) + ' secondi' : Math.round(s / 60) + (s < 90 ? ' minuto' : ' minuti')
    // Una domanda vera: è la prova che il modello scrive, non solo che la porta è aperta
    async function domanda() {
      const io = ++giro
      esito = null; lavoro = `Ho trovato ${S.ia.nome}. Aspetto la risposta del modello: se deve caricarsi può volerci qualche minuto.`; disegna()
      try { const r = await chiama('prova_ia'); if (io === giro) esito = { ok: true, testo: `Ha risposto alla domanda di prova in ${conta(r.secondi)}.` } } catch (e) { if (io === giro) esito = { testo: 'La domanda di prova non è riuscita. ' + e } }
      if (io !== giro) return
      lavoro = ''; try { S = await chiama('stato'); mostra() } catch { } disegna()
    }
    async function collega() {
      const io = ++giro
      esito = null; lavoro = ind.value.trim() ? 'Provo ' + ind.value.trim() : 'Provo le porte abituali di questo computer'; disegna()
      await cambia(o => { o.ia = true; o.ia_url = ind.value.trim(); o.ia_chiave = chiave.value.trim(); o.ia_formato = formato.value })
      try { S = await chiama('cerca_ia'); mostra() } catch (e) { avviso(e) }
      if (io !== giro) return
      lavoro = ''; S.ia ? domanda() : disegna()
    }
    async function cerca() {
      const io = ++giro
      esito = trovati = null; lavoro = 'Guardo le porte aperte su questo computer'; disegna()
      let v = []
      try { v = await chiama('trova_ia') } catch (e) { avviso(e) }
      if (io !== giro) return
      lavoro = ''; trovati = v
      if (v.length === 1) return usa(v[0])
      disegna()
    }
    function usa(t) {
      if (t.url !== ind.value.trim()) chiave.value = ''   // la chiave di un servizio non va a un altro
      if (t.url !== S.opzioni.ia_url) S.opzioni.ia_modello = ''
      ind.value = t.url; formato.value = ''
      if (!t.chiave) return collega()
      collega().then(() => chiave.focus())
    }
    const invio = e => { if (e.key === 'Enter') collega() }
    ind.onkeydown = chiave.onkeydown = invio
    const bottone = (classe, testo, f) => el('button', { class: classe, disabled: !!lavoro, onclick: f }, testo)
    function disegna() {
      const v = lavoro ? { tipo: 'attesa', titolo: 'Un momento', righe: [lavoro + '.'.repeat(!/[.]$/.test(lavoro))] } : statoIa()
      if (!lavoro && esito && S.ia) { v.righe.push(esito.testo); if (!esito.ok) { v.tipo = 'no'; v.titolo = 'Collegata, ma non scrive' } }
      stato.className = 'ia-stato ' + v.tipo
      stato.replaceChildren(el('i', { class: 'lume', 'aria-hidden': 'true' }), el('div', null, el('strong', null, v.titolo), ...v.righe.filter(Boolean).map(r => el('p', null, r))),
        !lavoro && S.opzioni.ia ? S.ia ? bottone('vuoto-b', 'Prova con una domanda', domanda) : bottone('vuoto-b', 'Riprova', collega) : '')
      elenco.replaceChildren(...(trovati && !lavoro ? trovati.length ? trovati.length > 1 ? [el('h4', null, 'Trovati su questo computer'), ...trovati.map(t => el('div', { class: 'fonte' }, el('div', null, el('div', null, t.nome), el('div', { class: 'meta' }, [t.url, t.dettaglio].filter(Boolean).join(', '))), S.ia?.url === t.url ? el('span', { class: 'meta' }, 'in uso') : bottone('vuoto-b', 'Usa questo', () => usa(t))))] : []
        : [el('p', { class: 'aiuto', style: 'margin-top:12px' }, 'Nessun servizio con endpoint OpenAI o Anthropic su questo computer. Se è avviato su un altro, scrivi qui sopra il suo indirizzo, per esempio http://192.168.1.20:8080.')] : []))
      $$('button', azioni).forEach(b => b.disabled = !!lavoro)
      const scegli = m => cambia(o => o.ia_modello = m).then(() => { esito = null; disegna() })
      modello.replaceChildren(...(S.ia && S.ia.modelli.length > 1 ? [el('label', { class: 'voce' }, el('span', null, 'Modello'), el('select', { disabled: !!lavoro, onchange: e => scegli(e.target.value) }, ...S.ia.modelli.map(m => el('option', { value: m, selected: m === S.ia.modello }, m))))]
        : /non è un'IA/.test(S.ia_guasto?.titolo || '') || (S.ia && S.opzioni.ia_modello && S.ia.modelli.length === 1) ? [el('label', { class: 'voce' }, el('span', null, 'Modello'), el('input', { class: 'campo', value: S.opzioni.ia_modello, placeholder: 'Nome, se il servizio non dà l’elenco', onchange: e => scegli(e.target.value.trim()) }))] : []))
    }
    const azioni = el('div', { class: 'fila', style: 'margin-top:14px' }, el('button', { class: 'pieno', onclick: collega }, 'Collega'), el('button', { class: 'vuoto-b', onclick: cerca }, 'Cerca su questo computer'))
    box.append(el('h3', null, 'IA locale'), el('p', { class: 'aiuto' }, 'Riassunti, apertura del riepilogo e titoli stranieri in italiano. Va bene qualunque servizio con endpoint OpenAI o Anthropic: Basalt, Strata, Ollama, LM Studio. I testi delle notizie vanno solo all’indirizzo che scegli.'),
      stato, spunta('Usa l’IA locale', o.ia, si => { giro++; lavoro = ''; esito = null; cambia(o => o.ia = si).then(disegna) }), spunta('Traduci in italiano i titoli stranieri', o.traduci, si => cambia(o => o.traduci = si)),
      el('h4', null, 'Collegamento'), el('div', { class: 'modulo' }, el('label', { class: 'voce' }, el('span', null, 'Indirizzo'), ind), el('label', { class: 'voce' }, el('span', null, 'Chiave'), chiave), el('label', { class: 'voce' }, el('span', null, 'Formato'), formato), modello), azioni, elenco)
    disegna()
    // Finché la pagina è aperta segue lo stato: basta avviare il servizio e diventa verde da solo
    let occupato = false
    const t = setInterval(async () => {
      if (!box.isConnected) return clearInterval(t)
      if (occupato || lavoro || !S.opzioni.ia || (S.ia && !S.ia.nota)) return
      const io = giro; occupato = true
      try { const n = await chiama('cerca_ia'); if (io !== giro || !box.isConnected) return; const prima = !!S.ia; S = n; if (!!S.ia !== prima) { esito = null; mostra() } if (!box.contains(document.activeElement) || document.activeElement.tagName !== 'SELECT') disegna() } catch { } finally { occupato = false }
    }, 5000)
    return [box]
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
  // ---- accesso per gli agenti ----
  let perChi = 'hermes'
  const istruzioni = (chi, base, chiave) => ({
    hermes: ['In ~/.hermes/config.yaml, poi /reload mcp:', `mcp_servers:\n  flashpoint:\n    url: "${base}/mcp"` + (chiave ? `\n    headers:\n      Authorization: "Bearer ${chiave}"` : '')],
    claude: ['Nel terminale:', `claude mcp add --transport http flashpoint ${base}/mcp` + (chiave ? ` --header "Authorization: Bearer ${chiave}"` : '')],
    altri: ['Nella configurazione MCP dell’agente:', JSON.stringify({ mcpServers: { flashpoint: { type: 'http', url: base + '/mcp', ...(chiave ? { headers: { Authorization: 'Bearer ' + chiave } } : {}) } } }, null, 2)],
    http: ['Per script e agenti senza MCP. L’elenco completo è in /openapi.json:', `curl ${chiave ? `-H "Authorization: Bearer ${chiave}" ` : ''}"${base}/api/ultime_notizie?argomento=cyber&ore=24"`],
  }[chi])
  const richieste = a => a.ultime.length ? a.ultime.map(x => el('div', { class: 'dato' }, el('span', null, x.chi), el('span', { class: 'meta' }, `${a.strumenti.find(s => s.nome === x.strumento)?.titolo || x.strumento}, ${fa(x.quando)}`))) : [el('p', { class: 'meta' }, 'Nessuna finora.')]
  function agenti(rid) {
    const o = S.opzioni, a = S.agenti, casa = o.agenti_rete && a.di_casa, base = casa || a.indirizzo, chiave = casa ? o.agenti_chiave : ''
    const copia = async (t, che) => { try { await navigator.clipboard.writeText(t); avviso(che + ' copiat' + (che === 'Chiave' ? 'a.' : 'e.')) } catch { avviso('Non riesco a copiare: seleziona il testo e premi Ctrl+C.') } }
    const v = !o.agenti ? ['spenta', 'Spento', ['Nessun agente può leggere le notizie.']] : a.errore ? ['no', 'Non attivo', [a.errore]] : ['si', 'Attivo', [casa ? `Risponde a questo computer e, con la chiave, agli altri di casa su ${a.di_casa}` : `Risponde solo a questo computer, su ${a.indirizzo}`]]
    const [dove, testo] = istruzioni(perChi, base, chiave)
    const porta = el('input', { class: 'campo', type: 'number', min: '1024', max: '65535', style: 'width:110px', value: String(o.agenti_porta), 'aria-label': 'Porta', onchange: e => { const n = +e.target.value; if (!Number.isInteger(n) || n < 1024 || n > 65535) { avviso('La porta va da 1024 a 65535.'); return rid() } cambia(o => o.agenti_porta = n).then(rid) } })
    return [el('h3', null, 'Agenti IA'), el('p', { class: 'aiuto' }, 'Un agente come Hermes o Claude può leggere le notizie raccolte qui e usarle nelle sue risposte. L’accesso si accende con Flashpoint, si spegne quando lo chiudi e permette solo di leggere.'),
      el('div', { class: 'ia-stato ' + v[0], role: 'status' }, el('i', { class: 'lume', 'aria-hidden': 'true' }), el('div', null, el('strong', null, v[1]), ...v[2].map(r => el('p', null, r)))),
      spunta('Permetti agli agenti di leggere le notizie', o.agenti, si => cambia(o => o.agenti = si).then(rid)),
      ...(!o.agenti ? [] : [
        el('h4', null, 'Collega un agente'), el('div', { class: 'scambio scelta-a', role: 'group', 'aria-label': 'Agente' }, ...Object.entries({ hermes: 'Hermes', claude: 'Claude Code', altri: 'Altri con MCP', http: 'Senza MCP' }).map(([k, n]) => el('button', { 'aria-pressed': String(k === perChi), onclick: () => { perChi = k; rid() } }, n))),
        el('p', { class: 'meta', style: 'margin:10px 0 6px' }, dove), el('pre', { class: 'codice', tabindex: '0' }, testo), el('button', { class: 'vuoto-b', style: 'margin-top:10px', onclick: () => copia(testo, 'Istruzioni') }, 'Copia'),
        el('h4', null, 'Che cosa può fare'), el('p', { class: 'aiuto', style: 'margin:0' }, a.strumenti.map(s => s.titolo).join(', ') + '. Alcuni usano la tua IA locale.'),
        el('h4', null, 'Ultime richieste'), el('div', { id: 'richieste', style: 'max-width:760px' }, ...richieste(a)),
        el('h4', null, 'Altri computer di casa'), spunta('Rispondi anche agli altri computer della rete', o.agenti_rete, si => cambia(o => o.agenti_rete = si).then(rid)),
        el('p', { class: 'meta', style: 'max-width:62ch' }, o.agenti_rete ? 'Windows può chiederti di permettere Flashpoint nel firewall: consenti solo le reti private. La chiave viaggia in chiaro, quindi usala solo nella rete di casa e non aprire questa porta sul router.' : 'Serve se l’agente gira su un altro PC, su un NAS o in WSL. Chi si collega deve avere una chiave, che Flashpoint crea da solo.'),
        o.agenti_rete ? el('div', { class: 'fila', style: 'margin-top:10px' }, el('button', { class: 'vuoto-b', onclick: () => copia(o.agenti_chiave, 'Chiave') }, 'Copia la chiave'), el('button', { class: 'vuoto-b', onclick: () => cambia(o => o.agenti_chiave = '').then(rid) }, 'Cambia la chiave')) : null,
        el('label', { class: 'voce', style: 'margin-top:18px' }, el('span', null, 'Porta'), porta)].filter(Boolean))]
  }
  const passoAgenti = a => { if (S) S.agenti = a; const r = $('#richieste'); if (r) r.replaceChildren(...richieste(a)) }
  function programma(rid) {
    const o = S.opzioni, sc = (et, val, voci, f) => el('div', null, el('h4', null, et), el('select', { 'aria-label': et, onchange: e => f(e.target.value) }, ...voci.map(([v, n]) => el('option', { value: String(v), selected: String(v) === String(val) }, n))))
    return [el('h3', null, 'Programma'), ...aggiornamento(rid),
      sc('Cerca notizie ogni', o.minuti, [[5, '5 minuti'], [10, '10 minuti'], [20, '20 minuti'], [30, '30 minuti'], [60, 'Un’ora']], v => cambia(o => o.minuti = +v)),
      sc('Prepara il riepilogo', o.ora_riepilogo, [[24, 'Solo quando lo chiedo'], ...[7, 8, 12, 13, 18, 19, 20, 21, 22].map(h => [h, `Ogni giorno alle ${h}`])], v => cambia(o => o.ora_riepilogo = +v)),
      sc('Dimensione del testo', o.testo, [['normale', 'Normale'], ['grande', 'Grande']], v => cambia(o => o.testo = v)),
      el('h4', null, 'Informazioni'), el('p', { class: 'aiuto' }, `Flashpoint ${S.versione}. Il riepilogo automatico si prepara se il programma è aperto. Le notizie restano sul PC per due settimane, i riepiloghi per sempre.`),
      el('p', { class: 'aiuto' }, 'Titoli e sommari appartengono alle rispettive testate e qui si leggono come in un normale lettore RSS. Dati: INGV; Dipartimento della Protezione Civile (CC-BY 4.0); GDACS; CISA; Banca centrale europea. Confini delle regioni: ISTAT, openpolis (CC-BY). Carta del mondo: Natural Earth.')]
  }
  return { scheda, chiudi, scelte, riepilogo, statoIa, domande, passoDomanda, passoSentinelle, passoAgenti, cyber, passoCasi, fili, angoli, passoAngoli }
})()
