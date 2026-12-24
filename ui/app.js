'use strict'
let S = null, tema = 'tutto', regione = '', parola = '', viste = {}, strati = { terremoti: true, allerte: true }, tutteUltime = false
try { strati = { ...strati, ...JSON.parse(localStorage.strati || '{}') } } catch { }
const CON_MAPPA = ['tutto', 'perme', 'cronaca', 'politica', 'emergenze', 'mondo']
const vistaDi = t => parola ? 'elenco' : viste[t] || (CON_MAPPA.includes(t) ? 'mappa' : 'elenco')

const testate = n => n === 1 ? 'una testata' : n + ' testate'
const dove = s => s.luogo || s.regione || TEMI[s.tema]
function meta(s, conOra = true) {
  const f = s.testate === 1 ? s.versioni[0].testata : s.testate + ' fonti'
  return el('div', { class: 'meta' }, s.seguita && tema !== 'perme' ? el('span', { class: 'seguita' }, s.sentinelle.length ? 'Sentinella. ' : s.filo ? 'Storia seguita. ' : 'Seguita. ') : null, [dove(s), f, conOra && fa(s.data)].filter(Boolean).join(', '))
}
function storia(s, tipo = '') {
  return el('button', { class: `storia ${tipo} ${s.letta ? 'letta' : ''}`, 'data-id': s.id, onclick: () => Pannelli.scheda(s) },
    s.calda && tipo === 'prima' ? el('div', { class: 'calda' }, 'In evoluzione da ' + durata(s.inizio)) : null,
    el('h3', null, s.calda && tipo !== 'prima' ? el('i', { class: 'calda', title: 'In evoluzione' }) : null, s.titolo), s.sommario && tipo !== 'corta' ? el('p', null, s.sommario) : null, tema === 'perme' && s.sentinelle.length ? el('div', { class: 'perche' }, s.sentinelle[0].motivo || s.sentinelle[0].testo) : null, meta(s))
}
function durata(t) { const m = Math.round((Date.now() / 1000 - t) / 60); return m < 60 ? m + ' minuti' : m < 90 ? "un'ora" : Math.round(m / 60) + ' ore' }

function filtrate() {
  // Si cerca l'inizio delle parole: "neve" non deve trovare "Benevento"
  const parole = t => ' ' + semplice(t).replace(/[^\p{L}\p{N}]+/gu, ' ').trim(), q = parole(parola).split(' ').filter(Boolean)
  return S.storie.filter(s => (tema === 'tutto' || (tema === 'perme' ? s.seguita : s.tema === tema)) && (!regione || s.regione === regione) &&
    (!q.length || (s._t ||= parole([s.titolo, s.originale, s.sommario, s.luogo, s.regione, ...s.versioni.map(v => v.titolo + ' ' + v.testata)].join(' '))) && q.every(p => s._t.includes(' ' + p))))
}

function mostra() {
  if (!S) return
  const spenti = S.opzioni.temi_spenti
  document.documentElement.style.setProperty('--c', S.opzioni.testo === 'grande' ? 1.14 : 1)
  if (spenti.includes(tema)) tema = 'tutto'
  const nuove = S.storie.filter(s => s.sentinelle.length && !s.letta).length
  $('#temi').replaceChildren(...[['tutto', 'Tutto'], ['perme', nuove ? `Per me (${nuove})` : 'Per me'], ...Object.entries(TEMI).filter(([k]) => !spenti.includes(k))].map(([k, n]) =>
    el('button', { 'aria-pressed': String(tema === k), onclick: () => { tema = k; regione = k === 'mondo' ? '' : regione; mostra(); tutteUltime = false } }, n)))
  stato()
  // Con l'IA collegata la stessa casella serve anche a chiedere
  const ch = $('#chiedi'); ch.hidden = !S.ia || parola.length < 3; $('#cerca').placeholder = S.ia ? 'Cerca o chiedi' : 'Cerca'
  if (!ch.hidden) ch.replaceChildren('Chiedi all’IA: ', el('span', null, `“${parola}”`))
  const v = filtrate(), vista = vistaDi(tema), mondo = tema === 'mondo'
  $('#centro').className = vista + (mondo ? ' mondo' : '')
  $$('[data-vista]').forEach(b => { b.setAttribute('aria-pressed', String(b.dataset.vista === vista)); b.disabled = !!parola })
  $('#strati').hidden = mondo
  $$('[data-strato]').forEach(b => b.setAttribute('aria-pressed', String(!!strati[b.dataset.strato])))
  // Le pagine speciali stanno accanto all'argomento a cui appartengono
  const seguite = S.fili.length, novita = S.fili.reduce((n, f) => n + f.nuove, 0)
  $('#pagine').replaceChildren(...[tema === 'cyber' && ['Scheda cyber', () => Pannelli.cyber()], ['tutto', 'mondo'].includes(tema) && !spenti.includes('mondo') && ['Angoli ciechi', () => Pannelli.angoli()],
    seguite && ['tutto', 'perme'].includes(tema) && [novita ? `Storie seguite (${novita})` : 'Storie seguite', () => Pannelli.fili()]].filter(Boolean).map(([n, f]) => el('button', { onclick: f }, n)))
  $('#filtro').replaceChildren(...regione ? [el('button', { title: 'Torna a tutte le regioni', onclick: () => { regione = ''; mostra() } }, regione, svg('m5 5 10 10M15 5 5 15'))] : [])

  // Il piede per primo: la sua altezza decide quanto spazio resta alle colonne
  piede(mondo)
  // Prima colonna: l'apertura e poche altre, intere. Il resto sta in "Elenco".
  const a = $('#apertura .pila')
  let viste1 = 0
  // I pulsanti occupano spazio: devono esserci già quando si misura
  $('#apertura .altre').hidden = vista === 'elenco'; $('#ultime .altre').hidden = false
  if (!v.length) a.replaceChildren(vuoto())
  else {
    a.replaceChildren(...v.slice(0, 5).map((s, i) => storia(s, i === 0 ? 'prima' : 'corta')))
    viste1 = adatta(a)
  }
  $('#apertura .altre').hidden = vista === 'elenco' || v.length <= viste1
  const resto = v.slice(viste1, viste1 + 90), e = $('#elenco'), altoE = e.scrollTop
  e.replaceChildren(el('div', { class: 'colonne' }, ...resto.map(s => storia(s, 'testo'))))
  if (!resto.length && v.length) e.append(el('p', { class: 'niente' }, 'Le notizie di questa scelta sono tutte nella colonna a sinistra.'))
  e.scrollTop = altoE

  $('#titolo-ultime').textContent = parola ? 'In ordine di tempo' : regione ? 'Ultime, ' + regione : { tutto: "Ultime dall'Italia", mondo: 'Ultime dal mondo', perme: 'Ultime per me' }[tema] || 'Ultime, ' + TEMI[tema]
  const u = $('#ultime .pila'), altoU = u.scrollTop
  // Con "Tutto" gli esteri hanno il loro spazio in basso
  const per_ora = v.filter(s => tema !== 'tutto' || parola || s.tema !== 'mondo').sort((x, y) => y.data - x.data), oggi = new Date().toDateString()
  u.replaceChildren(...per_ora.slice(0, tutteUltime ? 120 : 9).map(s => el('button', { class: 'riga ' + (s.letta ? 'letta' : ''), onclick: () => Pannelli.scheda(s) },
    el('time', null, new Date(s.data * 1000).toDateString() === oggi ? ora(s.data) : 'ieri'), el('span', null, el('b', null, s.titolo), meta(s, false)))))
  u.classList.toggle('scorre', tutteUltime)
  const viste2 = tutteUltime ? 0 : adatta(u), alt = $('#ultime .altre')
  alt.textContent = tutteUltime ? 'Mostra solo le ultime' : 'Mostra tutte'
  alt.hidden = !tutteUltime && per_ora.length <= viste2
  u.scrollTop = altoU
  mappa(v, mondo)
}
// Tiene solo le notizie che entrano intere nella colonna; almeno una resta sempre
function adatta(pila) {
  const fine = pila.getBoundingClientRect().bottom + 1, f = [...pila.children]
  let n = f.length
  while (n > 1 && f[n - 1].getBoundingClientRect().bottom > fine) f[--n].remove()
  return n
}
function vuoto() {
  if (S.in_corso && !S.storie.length) return el('div', { class: 'niente' }, el('h3', null, 'Raccolgo le prime notizie'), el('p', null, 'La prima volta serve circa un minuto. Compariranno qui man mano che le fonti rispondono.'))
  if (tema === 'perme' && !S.opzioni.regioni.length && !S.opzioni.parole.length && !S.opzioni.sentinelle.length && !S.fili.length) return el('div', { class: 'niente' }, el('h3', null, 'Qui trovi solo quello che segui'), el('p', null, 'Scegli le regioni e le parole che ti interessano, o descrivi un argomento all’IA locale: le notizie giuste arrivano qui e salgono in prima pagina.'), el('button', { class: 'pieno', onclick: () => Pannelli.scelte('interessi') }, 'Scegli cosa seguire'))
  if (!S.storie.length) return el('div', { class: 'niente' }, el('h3', null, 'Nessuna notizia'), el('p', null, 'Nessuna fonte ha risposto. Controlla la connessione a Internet, poi riprova.'), el('button', { class: 'pieno', onclick: aggiorna }, 'Riprova'))
  if (tema === 'perme' && !parola && !regione) return el('div', { class: 'niente' }, el('h3', null, 'Ancora niente per te'), el('p', null, S.sentinelle_lette?.[1] ? 'L’IA sta leggendo le notizie per le tue sentinelle.' : 'Nelle ultime 48 ore nessuna notizia riguarda quello che segui.'))
  return el('div', { class: 'niente' }, el('h3', null, 'Nessuna notizia con questi filtri'), el('p', null, parola ? `Nelle ultime 48 ore nessuno ha scritto di “${parola}”.` : 'Prova con un altro argomento o torna a tutte le regioni.'))
}
function svg(d) { const s = document.createElementNS('http://www.w3.org/2000/svg', 'svg'), p = document.createElementNS('http://www.w3.org/2000/svg', 'path'); s.setAttribute('viewBox', '0 0 20 20'); s.setAttribute('aria-hidden', 'true'); s.style.width = '14px'; p.setAttribute('d', d); s.append(p); return s }

function mappa(v, mondo) {
  const l = new Map(), regioni = {}
  // La regione scelta filtra le liste, ma la mappa resta tutta accesa
  const base = regione ? (() => { const r = regione; regione = ''; const x = filtrate(); regione = r; return x })() : v
  for (const s of base) {
    if ((s.tema === 'mondo') !== mondo) continue
    if (s.regione) regioni[s.regione] = (regioni[s.regione] || 0) + 1
    if (!s.luogo) continue
    const k = l.get(s.luogo) || { nome: s.luogo, lat: s.lat, lon: s.lon, peso: 0, storie: 0, titolo: s.titolo, id: s.id, calda: false }
    k.peso += s.testate; k.storie++
    if (s.calda && !k.calda) { k.calda = true; k.titolo = s.titolo; k.id = s.id }
    l.set(s.luogo, k)
  }
  Mappa.metti({
    mondo, luoghi: [...l.values()], regioni, scelta: regione,
    terremoti: !mondo && strati.terremoti ? forti() : [], allerte: !mondo && strati.allerte ? S.allerte.v?.oggi || [] : []
  })
}
// Sulla mappa: ultime 24 ore, un cerchio per posto
function forti() {
  const p = new Map(), da = Date.now() / 1000 - 86400
  for (const t of S.terremoti.v || []) if (t.data > da && !(p.get(t.luogo)?.magnitudo >= t.magnitudo)) p.set(t.luogo, t)
  return [...p.values()]
}
Mappa.suLuogo = l => { const s = S.storie.find(s => s.id === l.id); if (s) Pannelli.scheda(s) }
Mappa.suRegione = r => { regione = regione === r ? '' : r; mostra() }

function piede(mondo) {
  const errore = d => el('p', { class: 'meta' }, d.errore ? `Non disponibili: ${d.errore}.` : S.in_corso ? 'In arrivo.' : 'Nessun dato.')
  const niente = t => el('p', { class: 'meta' }, t)
  const sez = (t, c, ...f) => el('section', { class: c }, el('h2', null, t), ...f)
  const lista = (d, vuoto, f) => !d.v ? [errore(d)] : d.v.length ? d.v.slice(0, 3).map(f) : [niente(vuoto)]
  const altre = S.storie.filter(s => mondo ? s.tema !== 'mondo' : s.tema === 'mondo')
  const prima = el('section', { class: 'esteri' }, mondo ? null : Mappa.piccola(altre.filter(s => s.luogo).slice(0, 12)),
    el('div', null, el('h2', null, mondo ? "Dall'Italia" : 'Dal mondo'), ...(altre.length ? altre.slice(0, 3).map(s => el('button', { class: 'titolo', title: s.titolo, onclick: () => Pannelli.scheda(s) }, s.titolo)) : [niente('In arrivo.')])))

  const terremoti = () => {
    // Uno sciame conta come un posto solo: si mostra la scossa più forte
    const p = new Map()
    for (const t of S.terremoti.v || []) { const x = p.get(t.luogo); if (!x) p.set(t.luogo, { ...t, n: 1 }); else { const n = x.n + 1; p.set(t.luogo, t.magnitudo > x.magnitudo ? { ...t, n } : { ...x, n }) } }
    const forti = [...p.values()].sort((a, b) => b.magnitudo - a.magnitudo)
    return sez('Terremoti', '', ...lista({ ...S.terremoti, v: S.terremoti.v && forti }, 'Nessuna scossa sopra 2 negli ultimi tre giorni.', t => el('button', { class: 'dato', title: `${t.luogo}, ${fa(t.data)}` + (t.n > 1 ? `, la più forte di ${t.n} scosse in tre giorni` : ''), onclick: () => ente(t.link) }, el('span', null, t.luogo), el('strong', { class: t.magnitudo >= 4 ? 'l3c' : '' }, num(t.magnitudo, 1)))))
  }
  const emergenze = () => sez('Emergenze in corso', '', ...lista(S.disastri, 'Nessuna di livello arancione o rosso.', d => el('button', { class: 'dato', title: d.titolo, onclick: () => ente(d.link) }, el('span', null, `${d.tipo}, ${d.paese || 'in mare'}`), el('strong', { class: d.livello === 'rosso' ? 'l3c' : 'l2c' }, d.livello === 'rosso' ? 'Rossa' : 'Arancione'))))
  const allerte = () => {
    const al = S.allerte.v, pr = new Map()
    for (const a of al?.oggi || []) { const x = pr.get(a.regione) || { l: 0, n: 0, r: new Set() }; x.l = Math.max(x.l, a.livello); x.n++; a.rischi.forEach(k => x.r.add(k)); pr.set(a.regione, x) }
    const rr = [...pr].sort((a, b) => b[1].l - a[1].l || b[1].n - a[1].n), vai = () => ente('https://mappe.protezionecivile.gov.it/')
    const righe = rr.slice(0, rr.length > 3 ? 2 : 3).map(([n, x]) => el('button', { class: 'dato', title: `${n}: ${[...x.r].join(', ')}`, onclick: vai }, el('span', null, n), el('strong', { class: `l${x.l}c` }, ['', 'Gialla', 'Arancione', 'Rossa'][x.l])))
    if (rr.length > 3) righe.push(el('button', { class: 'dato', title: rr.slice(2).map(x => x[0]).join(', '), onclick: vai }, el('span', null, `Altre ${rr.length - 2} regioni`)))
    return sez('Allerte di oggi', '', ...(!al ? [errore(S.allerte)] : rr.length ? righe : [niente('Nessuna allerta della Protezione Civile.')]))
  }
  const falle = () => sez('Falle sfruttate', '', ...lista(S.falle, 'Nessuna falla recente.', f => el('button', { class: 'dato', title: `${f.nome} (${f.cve})${f.ransomware ? ', usata nei ransomware' : ''}`, onclick: () => ente('https://nvd.nist.gov/vuln/detail/' + f.cve) }, el('span', null, f.prodotto), el('strong', { class: f.ransomware ? 'l3c' : '' }, f.data.slice(8, 10) + '/' + f.data.slice(5, 7)))))
  const cambi = () => sez('Un euro vale', '', ...lista(S.cambi, 'Nessun dato.', c => { const p = (c.valore / c.prima - 1) * 100; return el('div', { class: 'dato', title: 'Cambio di riferimento BCE del ' + c.data.split('-').reverse().join('/') }, el('span', null, { USD: 'Dollari', GBP: 'Sterline', CHF: 'Franchi', JPY: 'Yen' }[c.valuta]), el('strong', null, num(c.valore, c.valore > 20 ? 2 : 4), el('span', { class: 'meta' }, `  ${p > 0 ? '+' : ''}${num(p, 2)}%`))) }))
  // Falle e cambi compaiono con il loro argomento
  $('#piede').replaceChildren(prima, ...({ mondo: [emergenze, cambi], cyber: [falle, allerte], economia: [cambi, allerte] }[tema] || [terremoti, allerte]).map(f => f()))
}
const ente = url => chiama('apri_ente', { url }).catch(avviso)

function stato() {
  const q = $('#quando'), b = $('#aggiorna')
  b.classList.toggle('gira', S.in_corso); b.disabled = S.in_corso
  q.textContent = S.in_corso ? (avanz ? `${avanz.fatte} fonti di ${avanz.totale}` : 'Raccolgo') : S.aggiornato ? Date.now() / 1000 - S.aggiornato < 72000 ? ora(S.aggiornato) : fa(S.aggiornato) : ''
  // Il segno dell'IA c'è solo se è collegata, o se l'utente ha scelto un indirizzo che non risponde
  const ia = $('#ia'), v = Pannelli.statoIa()
  ia.hidden = !S.opzioni.ia || (!S.ia && !S.opzioni.ia_url); ia.className = v.tipo
  ia.title = v.titolo + '. ' + v.righe.filter(Boolean)[0]; ia.setAttribute('aria-label', 'IA locale: ' + ia.title)
  q.title = S.aggiornato ? 'Ultimo aggiornamento: ' + fa(S.aggiornato) : ''
  b.title = 'Cerca subito le ultime notizie' + (S.aggiornato ? '. Ultimo aggiornamento: ' + fa(S.aggiornato) : '')
}
let avanz = null, carico = false, ancora = false
async function carica() {
  if (carico) { ancora = true; return }
  carico = true
  try { S = await chiama('stato'); if (!S.in_corso) avanz = null; mostra(); Pannelli.passoSentinelle() } catch (e) { avviso(e) }
  carico = false
  if (ancora) { ancora = false; carica() }
}
function aggiorna() { if (!S) return; S.in_corso = true; avanz = null; stato(); chiama('aggiorna').catch(avviso) }

$('#temi').addEventListener('wheel', e => { if (e.deltaY) $('#temi').scrollLeft += e.deltaY }, { passive: true })
$('#aggiorna').onclick = aggiorna
$('#scelte').onclick = () => Pannelli.scelte()
$('#ia').onclick = () => Pannelli.scelte('ia')
$('#riepilogo').onclick = () => Pannelli.riepilogo()
$('#chiedi').onclick = () => chiediIa()
$('#cerca').onkeydown = e => { if (e.key === 'Enter' && S?.ia && !e.isComposing) { e.preventDefault(); chiediIa() } }
function chiediIa() { const t = $('#cerca').value.trim(); clearTimeout($('#cerca').t); $('#cerca').value = parola = ''; mostra(); Pannelli.domande(t.length >= 3 ? t : '') }
$('#cerca').oninput = e => { clearTimeout(e.target.t); e.target.t = setTimeout(() => { parola = e.target.value.trim(); mostra() }, 160) }
$$('[data-vista]').forEach(b => b.onclick = () => { viste[tema] = b.dataset.vista; mostra() })
$$('[data-strato]').forEach(b => b.onclick = () => { const k = b.dataset.strato; strati[k] = !strati[k]; try { localStorage.strati = JSON.stringify(strati) } catch { } mostra() })
$('[data-altre=elenco]').onclick = () => { viste[tema] = 'elenco'; mostra() }
$('[data-altre=ultime]').onclick = () => { tutteUltime = !tutteUltime; mostra() }
let tMisura
addEventListener('resize', () => { clearTimeout(tMisura); tMisura = setTimeout(mostra, 120) })
document.fonts.ready.then(() => mostra())
$('#velo').onclick = () => Pannelli.chiudi()
addEventListener('keydown', e => {
  if (e.key === 'Escape') { if (!Pannelli.chiudi() && parola) { $('#cerca').value = parola = ''; mostra() } }
  else if ((e.ctrlKey && e.key === 'f') || (e.key === '/' && !/INPUT|SELECT/.test(e.target.tagName))) { e.preventDefault(); $('#cerca').focus() }
  else if (e.key === 'F5') { e.preventDefault(); aggiorna() }
})
ascolta('stato', carica)
ascolta('avanzamento', v => { avanz = v; if (S) { S.in_corso = true; stato() } })
ascolta('agenti', a => Pannelli.passoAgenti(a))
ascolta('casi', () => Pannelli.passoCasi())
ascolta('angoli', t => Pannelli.passoAngoli(t))
ascolta('domanda', t => Pannelli.passoDomanda(t))
ascolta('sentinelle', v => { if (S) { S.sentinelle_lette = [v.fatte, v.totale]; Pannelli.passoSentinelle() } })
ascolta('riepilogo', t => { const p = $('#passo'); if (p) p.textContent = t + '.' })
ascolta('scaricamento', v => { const i = $('.barra i'); if (i) i.style.width = v.fatti / v.totale * 100 + '%'; const p = $('#passo-agg'); if (p) p.textContent = v.fatti >= v.totale ? 'Controllo il file.' : `Scaricati ${num(v.fatti / 1048576, 1)} MB su ${num(v.totale / 1048576, 1)}.` })
ascolta('riepilogo_pronto', () => avviso('Il riepilogo di oggi è pronto.'))
setInterval(() => { if (S && !S.in_corso && !document.hidden) mostra() }, 60000)
if (T) addEventListener('contextmenu', e => { if (!/INPUT/.test(e.target.tagName) && !getSelection().toString()) e.preventDefault() })
// ---- nuova versione del programma ----
let nuova = null
function mostraNuova() { const b = $('#nuova'); b.hidden = !nuova; document.body.classList.toggle('con-nuova', !!nuova); b.textContent = nuova ? 'Versione ' + nuova.versione : ''; b.title = 'È uscita una nuova versione di Flashpoint' }
async function cercaNuova(daSolo = true) {
  const n = await chiama('cerca_aggiornamento', { daSolo })
  if (n || !daSolo) nuova = n
  mostraNuova()
  return nuova
}
$('#nuova').onclick = () => Pannelli.scelte('programma')
setTimeout(() => cercaNuova().catch(() => { }), 4000)
setInterval(() => cercaNuova().catch(() => { }), 6 * 3600e3)
chiama('appena_aggiornato').then(si => { if (si) avviso('Flashpoint è stato aggiornato.') }).catch(() => { })
Mappa.apri().then(mostra).catch(avviso); carica()
