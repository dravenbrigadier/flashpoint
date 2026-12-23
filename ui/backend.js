'use strict'
// Nel programma parla con il motore in Rust; nell'anteprima di sviluppo con un piccolo server locale.
const T = window.__TAURI__
const chiama = T ? (c, a) => T.core.invoke(c, a) : async (c, a) => {
  const r = await fetch('/api/' + c, { method: 'POST', body: JSON.stringify(a || {}) })
  const v = await r.json()
  if (!r.ok) throw v
  return v
}
const ascolta = T ? (e, f) => T.event.listen(e, x => f(x.payload)) : (e, f) => { if (e === 'stato') setInterval(f, 4000) }
const $ = (s, d = document) => d.querySelector(s), $$ = (s, d = document) => [...d.querySelectorAll(s)]
// I testi arrivano da siti esterni: si inseriscono sempre come testo, mai come HTML.
function el(tag, attr, ...figli) {
  const e = document.createElement(tag)
  for (const [k, v] of Object.entries(attr || {})) {
    if (v == null || v === false) continue
    if (k.startsWith('on')) e.addEventListener(k.slice(2), v)
    else if (k in e && typeof v !== 'string') e[k] = v
    else e.setAttribute(k, v)
  }
  e.append(...figli.flat().filter(f => f != null && f !== false))
  return e
}
let tAvviso
function avviso(t) { const a = $('#avviso'); a.textContent = String(t?.message || t); a.hidden = false; clearTimeout(tAvviso); tAvviso = setTimeout(() => a.hidden = true, 6000) }
const due = n => String(n).padStart(2, '0')
const ora = t => { const d = new Date(t * 1000); return due(d.getHours()) + ':' + due(d.getMinutes()) }
function fa(t) {
  const m = Math.max(0, Math.round((Date.now() / 1000 - t) / 60))
  if (m < 2) return 'adesso'
  if (m < 60) return m + ' minuti fa'
  const h = Math.round(m / 60)
  if (h < 24) return h === 1 ? "un'ora fa" : h + ' ore fa'
  return h < 42 ? 'ieri' : Math.round(h / 24) + ' giorni fa'
}
const num = (n, d = 0) => n.toLocaleString('it-IT', { minimumFractionDigits: d, maximumFractionDigits: d })
const semplice = s => s.toLowerCase().normalize('NFD').replace(/[\u0300-\u036f]/g, '').replace(/[’‘]/g, "'")
const TEMI = { cronaca: 'Cronaca', politica: 'Politica', mondo: 'Mondo', cyber: 'Cyber', emergenze: 'Emergenze', economia: 'Economia', tecnologia: 'Tecnologia', sport: 'Sport', gossip: 'Gossip' }
