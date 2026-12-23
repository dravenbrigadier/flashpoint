'use strict'
// Italia di notte: si accende dove ci sono notizie. Per gli esteri, la carta del mondo.
const Mappa = (() => {
  const tela = $('#mappa'), etichetta = $('#etichetta'), box = $('#riquadro')
  const RAD = Math.PI / 180, fermo = matchMedia('(prefers-reduced-motion: reduce)')
  let M, reg, base, W = 0, H = 0, dpr = 1, vista = { s: 1, x: 0, y: 0 }
  let dati = { mondo: false, luoghi: [], regioni: {}, terremoti: [], allerte: [], scelta: '' }, sopra = null, anima = 0, sposta = { x: 0, y: 0, z: 1 }
  const it = (lat, lon) => [M.k * lon * RAD + M.t[0], M.t[1] - M.k * Math.log(Math.tan(Math.PI / 4 + lat * RAD / 2))]
  const mo = (lat, lon) => {
    const l = lon * RAD, p = lat * RAD, a = p * p, b = a * a
    return [M.mondo.k * l * (0.8707 - 0.131979 * a + b * (-0.013791 + b * (0.003971 * a - 0.001529 * b))) + M.mondo.t[0],
      M.mondo.t[1] - M.mondo.k * p * (1.007226 + a * (0.015085 + b * (-0.044475 + 0.028874 * a - 0.005916 * b)))]
  }
  const pos = l => dati.mondo ? mo(l.lat, l.lon) : it(l.lat, l.lon)
  const caso = seme => () => (seme = (seme * 16807) % 2147483647) / 2147483647

  async function apri() {
    M = await (await fetch('mappa.json')).json()
    reg = M.regioni.map(r => ({ ...r, p: new Path2D(r.d) }))
    for (const k of ['vicini', 'interni', 'costa']) M[k] = new Path2D(M[k])
    M.terra = new Path2D(M.mondo.d)
    new ResizeObserver(misura).observe(box)
    tela.addEventListener('pointermove', muovi)
    tela.addEventListener('pointerleave', () => { sopra = null; etichetta.hidden = true; disegna() })
    tela.addEventListener('click', () => {
      if (sopra?.luogo) Mappa.suLuogo(sopra.luogo)
      else if (sopra?.regione) Mappa.suRegione(sopra.regione)
    })
    fermo.addEventListener('change', disegna)
    await document.fonts.load('600 14px Testo').catch(() => {})
    misura()
  }
  function misura() {
    const r = box.getBoundingClientRect()
    if (!r.width || !r.height || !M) return
    dpr = Math.min(2, devicePixelRatio || 1); W = r.width; H = r.height
    tela.width = Math.round(W * dpr); tela.height = Math.round(H * dpr)
    base = null; disegna()
  }
  function inquadra() {
    const [w, h] = dati.mondo ? [1000, 460] : [1000, 1000]
    const s = Math.min(W / (dati.mondo ? w : 860), H / h)
    vista = { s, x: (W - w * s) / 2, y: (H - h * s) / 2 }
  }
  const metti = c => c.setTransform(dpr * vista.s, 0, 0, dpr * vista.s, dpr * vista.x, dpr * vista.y)

  // Lo sfondo e le luci cambiano solo con le notizie: si disegnano una volta
  function sfondo() {
    inquadra()
    base = document.createElement('canvas'); base.width = tela.width; base.height = tela.height
    const c = base.getContext('2d'); metti(c)
    if (dati.mondo) {
      c.fillStyle = '#2b201b'; c.fill(M.terra); c.strokeStyle = '#14100f'; c.lineWidth = .8; c.stroke(M.terra)
    } else {
      c.fillStyle = '#1a1614'; c.fill(M.vicini); c.strokeStyle = '#2f2622'; c.lineWidth = 1; c.stroke(M.vicini)
      sfuma(c)
      c.lineJoin = 'round'
      for (const [w, a] of [[24, .05], [10, .08]]) { c.strokeStyle = `rgba(240,162,74,${a})`; c.lineWidth = w; c.stroke(M.costa) }
      const max = Math.max(1, ...Object.values(dati.regioni))
      for (const r of reg) {
        const k = Math.sqrt((dati.regioni[r.nome] || 0) / max), sc = dati.scelta === r.nome
        c.fillStyle = sc ? '#6b431f' : `rgb(${38 + 26 * k | 0},${28 + 11 * k | 0},${24 + 3 * k | 0})`
        c.globalAlpha = dati.scelta && !sc ? .55 : 1; c.fill(r.p)
      }
      c.globalAlpha = 1
      c.strokeStyle = '#6b4c34'; c.lineWidth = .9; c.stroke(M.interni); c.strokeStyle = '#b07b45'; c.lineWidth = 1.2; c.stroke(M.costa)
      // Le città, appena visibili: la forma del Paese di notte
      for (const [, x, y] of M.luci) alone(c, x, y, 16, .2)
    }
    c.globalCompositeOperation = 'lighter'
    const max = Math.max(1, ...dati.luoghi.map(l => l.peso))
    for (const l of dati.luoghi) {
      const [x, y] = pos(l), k = Math.sqrt(l.peso / max), r = (dati.mondo ? 14 : 18) + (dati.mondo ? 26 : 44) * k
      alone(c, x, y, r, .26 + .34 * k)
      const n = Math.min(34, 5 + l.peso), g = caso(1 + Math.round(Math.abs(l.lat * 1000 + l.lon * 77)))
      c.fillStyle = '#ffe2b0'
      for (let i = 0; i < n; i++) {
        const d = r * .55 * Math.sqrt(-2 * Math.log(g() + 1e-6)) * .55, a = g() * 6.283
        c.globalAlpha = .35 + g() * .6; c.beginPath(); c.arc(x + d * Math.cos(a), y + d * Math.sin(a), .5 + g() * .9, 0, 7); c.fill()
      }
      c.globalAlpha = 1; c.beginPath(); c.arc(x, y, 1.6 + 1.8 * k, 0, 7); c.fill()
    }
    c.globalCompositeOperation = 'source-over'
  }
  // I Paesi vicini svaniscono verso i bordi, invece di finire con una riga netta
  function sfuma(c) {
    if (dati.mondo) return
    c.save(); c.setTransform(dpr, 0, 0, dpr, 0, 0); c.globalCompositeOperation = 'destination-out'
    const s = vista.y - 16 * vista.s, g = vista.y + 1016 * vista.s
    for (const [a, b] of [[Math.max(0, s), 1], [Math.min(H, g), -1]]) {
      const f = c.createLinearGradient(0, a, 0, a + b * 46); f.addColorStop(0, '#000'); f.addColorStop(1, 'rgba(0,0,0,0)')
      c.fillStyle = f; c.fillRect(0, b > 0 ? 0 : a - 46, W, b > 0 ? a + 46 : H - a + 46)
    }
    c.restore()
  }
  function alone(c, x, y, r, a) {
    const g = c.createRadialGradient(x, y, 0, x, y, r)
    g.addColorStop(0, `rgba(255,200,120,${a})`); g.addColorStop(.35, `rgba(240,154,62,${a * .36})`); g.addColorStop(1, 'rgba(224,122,32,0)')
    c.fillStyle = g; c.beginPath(); c.arc(x, y, r, 0, 7); c.fill()
  }
  function disegna(t = 0) {
    cancelAnimationFrame(anima)
    if (!M || !W) return
    if (!base) sfondo()
    const c = tela.getContext('2d')
    c.setTransform(1, 0, 0, 1, 0, 0); c.clearRect(0, 0, tela.width, tela.height); c.drawImage(base, 0, 0); metti(c)
    if (sopra?.regione && !dati.mondo) { const r = reg.find(r => r.nome === sopra.regione); c.strokeStyle = '#ffc977'; c.lineWidth = 1.8; c.stroke(r.p) }
    // Allerte: un rombo per zona, colore della Protezione Civile
    for (const a of dati.allerte) {
      const [x, y] = it(a.lat, a.lon), l = 5.5
      c.save(); c.translate(x, y); c.rotate(Math.PI / 4); c.fillStyle = ['', '#ffd866', '#ff9d47', '#ff5b45'][a.livello]; c.strokeStyle = '#14100f'; c.lineWidth = 1.6; c.fillRect(-l, -l, 2 * l, 2 * l); c.strokeRect(-l, -l, 2 * l, 2 * l); c.restore()
    }
    const adesso = Date.now() / 1000
    for (const q of dati.terremoti) {
      const [x, y] = pos(q), r = 3 + Math.max(0, q.magnitudo - 1.5) * 4.5
      c.strokeStyle = '#8fc4d8'; c.globalAlpha = adesso - q.data < 86400 ? 1 : .5; c.lineWidth = 1.8; c.beginPath(); c.arc(x, y, r, 0, 7); c.stroke()
    }
    c.globalAlpha = 1
    const calde = dati.luoghi.filter(l => l.calda), f = fermo.matches ? .4 : (t / 1800) % 1
    for (const l of calde) {
      const [x, y] = pos(l)
      c.strokeStyle = `rgba(255,91,69,${.75 * (1 - f)})`; c.lineWidth = 2; c.beginPath(); c.arc(x, y, 7 + 24 * f, 0, 7); c.stroke()
      c.fillStyle = '#ff5b45'; c.beginPath(); c.arc(x, y, 6, 0, 7); c.fill()
    }
    scritte(c)
    if (calde.length && !fermo.matches && !document.hidden) anima = requestAnimationFrame(disegna)
  }
  // Nomi dei luoghi con più notizie, senza sovrapporli
  function scritte(c) {
    c.setTransform(dpr, 0, 0, dpr, 0, 0); c.textBaseline = 'middle'; c.lineJoin = 'round'
    const presi = dati.allerte.map(a => { const [x, y] = it(a.lat, a.lon); return [x * vista.s + vista.x - 8, y * vista.s + vista.y - 8, 16, 16] }), P = l => { const [x, y] = pos(l); return [x * vista.s + vista.x, y * vista.s + vista.y] }
    let n = 0
    for (const l of [...dati.luoghi].sort((a, b) => (b.calda - a.calda) || b.peso - a.peso)) {
      if (n >= (dati.mondo ? 6 : 5)) break
      const [x, y] = P(l), sotto = l.storie === 1 ? '1 notizia' : l.storie + ' notizie'
      c.font = '600 16px Testo'; const w1 = c.measureText(l.nome).width; c.font = '400 14px Testo'; const w = Math.max(w1, c.measureText(sotto).width)
      const via = [[14, -8, 'left'], [-14, -8, 'right'], [14, 14, 'left'], [-14, 14, 'right'], [14, -30, 'left'], [-14, -30, 'right']].map(([dx, dy, al]) => ({ al, x: x + dx, y: y + dy, r: [al === 'left' ? x + dx : x + dx - w, y + dy - 9, w, 38] }))
        .find(o => o.r[0] > W * .05 && o.r[0] + w < W * .95 && o.r[1] > 0 && o.r[1] + 38 < H && !presi.some(p => p[0] < o.r[0] + w + 6 && o.r[0] < p[0] + p[2] + 6 && p[1] < o.r[1] + 38 && o.r[1] < p[1] + p[3]))
      if (!via) continue
      presi.push(via.r, [x - 7, y - 7, 14, 14]); n++
      c.textAlign = via.al; c.strokeStyle = 'rgba(20,16,15,.82)'; c.lineWidth = 4
      c.font = '600 16px Testo'; c.strokeText(l.nome, via.x, via.y); c.fillStyle = '#f5ead9'; c.fillText(l.nome, via.x, via.y)
      c.font = '400 14px Testo'; c.strokeText(sotto, via.x, via.y + 19); c.fillStyle = l.calda ? '#ff927d' : '#dcc3a1'; c.fillText(sotto, via.x, via.y + 19)
    }
  }
  function muovi(e) {
    const r = tela.getBoundingClientRect(), mx = e.clientX - r.left, my = e.clientY - r.top, x = (mx - vista.x) / vista.s, y = (my - vista.y) / vista.s
    const vicino = (v, d) => v.map(l => { const p = pos(l); return [Math.hypot(p[0] - x, p[1] - y) * vista.s, l] }).filter(k => k[0] < d).sort((a, b) => a[0] - b[0])[0]?.[1]
    const luogo = vicino(dati.luoghi, 13), q = !luogo && vicino(dati.terremoti, 11), a = !luogo && !q && !dati.mondo && vicino(dati.allerte, 10)
    let regione = null
    if (!dati.mondo && !luogo) { const c = tela.getContext('2d'); c.setTransform(1, 0, 0, 1, 0, 0); regione = reg.find(k => c.isPointInPath(k.p, x, y))?.nome || null }
    const chiave = JSON.stringify([luogo?.nome, regione, q?.data, a?.zona])
    tela.style.cursor = luogo || regione ? 'pointer' : 'default'
    if (chiave !== sopra?.chiave) {
      sopra = { luogo, regione, chiave }
      let v = null
      if (luogo) v = [luogo.nome, luogo.titolo]
      else if (q) v = ['Terremoto, magnitudo ' + num(q.magnitudo, 1), `${q.luogo}, ${fa(q.data)}, a ${num(q.profondita)} km di profondità`]
      else if (a) v = ['Allerta ' + ['', 'gialla', 'arancione', 'rossa'][a.livello], `${a.zona} (${a.regione}): ${a.rischi.join(', ')}`]
      else if (regione) { const n = dati.regioni[regione] || 0; v = [regione, n ? `${n} ${n === 1 ? 'notizia' : 'notizie'}, clicca per vedere solo queste` : 'Nessuna notizia al momento'] }
      etichetta.hidden = !v
      if (v) etichetta.replaceChildren(el('strong', null, v[0]), v[1])
      disegna()
    }
    if (!etichetta.hidden) { etichetta.style.left = Math.min(mx + 16, W - etichetta.offsetWidth - 20) + 'px'; etichetta.style.top = (my + 20 + etichetta.offsetHeight > H ? my - etichetta.offsetHeight - 12 : my + 18) + 'px' }
  }
  // La carta del mondo in basso: un punto per notizia
  function piccola(v) {
    const NS = 'http://www.w3.org/2000/svg', s = document.createElementNS(NS, 'svg')
    s.setAttribute('viewBox', '0 0 1000 460'); s.setAttribute('class', 'carta'); s.setAttribute('aria-hidden', 'true')
    if (!M) return s
    const p = document.createElementNS(NS, 'path'); p.setAttribute('d', M.mondo.d); s.append(p)
    for (const l of v) for (const [r, k] of [[30, 'luce'], [10, 'punto']]) {
      const c = document.createElementNS(NS, 'circle'), [x, y] = mo(l.lat, l.lon)
      c.setAttribute('cx', x); c.setAttribute('cy', y); c.setAttribute('r', r); c.setAttribute('class', k + (l.calda ? ' calda-m' : '')); s.append(c)
    }
    return s
  }
  document.addEventListener('visibilitychange', () => disegna())
  return { apri, piccola, metti(d) { dati = d; base = null; sopra = null; etichetta.hidden = true; if (M) misura() }, suLuogo() {}, suRegione() {} }
})()
