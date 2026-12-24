#!/usr/bin/env python3
"""Notizie INVENTATE per provare Flashpoint senza rete.
Uso: prova.py <cartella>  (scrive i feed)   |   prova.py --servi <cartella> <porta>"""
import json, os, random, sys, time, html
from email.utils import formatdate
QUI = os.path.dirname(os.path.abspath(__file__))
E = [
("cronaca","Emilia-Romagna",.6,8,["Neve sull'Appennino, chiusa l'A1 tra Barberino e Pian del Voglio","Bufera di neve sull'A1, tir bloccati in Appennino","Appennino, l'A1 chiusa per neve: code e mezzi pesanti fermi","Neve, autostrada A1 chiusa in Appennino","A1 chiusa per la neve in Appennino, riapertura in serata"],"Mezzi pesanti fermi in entrambe le direzioni tra Emilia e Toscana. La circolazione dovrebbe riprendere in serata, con obbligo di catene. A Bologna ritardi anche per i treni."),
("politica","",1.1,9,["Manovra, il voto finale del Senato slitta al 28 dicembre","Senato, slitta al 28 il voto finale sulla manovra","Manovra, voto finale rinviato a dopo Natale","Slitta il voto sulla manovra: Senato convocato il 28 dicembre"],"I capigruppo hanno fissato il nuovo calendario. La fiducia è attesa subito dopo le feste."),
("cyber","",1.6,5,["Falsi SMS dei corrieri, nuova ondata di phishing prima di Natale","Phishing natalizio: tornano i falsi SMS sui pacchi","Truffa dei pacchi, allarme per i falsi SMS dei corrieri"],"I messaggi portano a una pagina che copia quella del corriere e chiede i dati della carta."),
("emergenze","Campania",.9,6,["Campi Flegrei, scossa di magnitudo 2.4: controlli nelle scuole","Terremoto ai Campi Flegrei, magnitudo 2.4 a Pozzuoli","Scossa ai Campi Flegrei, scuole controllate in mattinata"],"Nessun danno segnalato finora. A Pozzuoli i controlli negli edifici finiscono entro mezzogiorno."),
("cronaca","Lombardia",1.3,4,["Incendio in un capannone a Monza, evacuate due palazzine","Monza, capannone in fiamme: evacuate due palazzine","Capannone a fuoco a Monza, residenti evacuati"],"Al lavoro sei squadre dei vigili del fuoco. L'aria è sotto controllo."),
("cronaca","Lazio",2.2,3,["Roma, sciopero dei mezzi: gli orari di metro e bus","Sciopero dei trasporti a Roma, le fasce garantite","Roma, metro e bus fermi per sciopero"],"Servizio garantito fino alle 8.30 e dalle 17 alle 20."),
("cronaca","Lombardia",3.4,3,["Milano, inaugurata la nuova biblioteca nell'ex scalo","Milano, apre la biblioteca nell'ex scalo ferroviario"],"Trecentomila volumi e una sala aperta anche di notte."),
("cronaca","Campania",4.1,3,["Napoli, ritrovato il quadro rubato nel 1998","Rubato nel 1998, ritrovato a Napoli un dipinto del Seicento"],"Era in un deposito alla periferia della città."),
("cronaca","Sicilia",2.9,3,["Catania, sbarco nella notte: soccorse 80 persone","Migranti, 80 persone soccorse al largo di Catania"],"Le operazioni si sono concluse all'alba."),
("cronaca","Sardegna",5.2,2,["Vento forte, traghetti fermi a Olbia","Olbia, traghetti bloccati dal maestrale"],"Le compagnie prevedono la ripresa delle corse in serata."),
("cronaca","Puglia",6.5,2,["Bari, il lungomare chiude al traffico per le feste","Bari pedonale: chiuso il lungomare fino all'Epifania"],"Navette gratuite dai parcheggi di scambio."),
("cronaca","Piemonte",3.8,3,["Torino, riapre il museo dopo due anni di lavori","Torino, il museo riapre con una nuova ala"],"Ingresso gratuito per i residenti fino al 6 gennaio."),
("cronaca","Veneto",7.1,2,["Venezia, acqua alta a 115 centimetri: Mose in funzione","Acqua alta a Venezia, si alza il Mose"],"Il picco è previsto nel primo pomeriggio."),
("cronaca","Liguria",8.3,2,["Genova, trovato il gatto della nave dopo tre settimane"],"Era in un magazzino del porto."),
("cronaca","Toscana",4.7,2,["Firenze, truffavano gli anziani: due fermati","Truffe agli anziani a Firenze, due arresti"],"Si fingevano tecnici del gas."),
("cronaca","Calabria",9.0,2,["Reggio Calabria, sequestrati beni per 4 milioni"],"Il provvedimento riguarda terreni e due società."),
("cronaca","Umbria",10.2,1,["Perugia, il centro storico si accende con mille lanterne"],"L'iniziativa dura fino al 6 gennaio."),
("cronaca","Marche",11.4,1,["Ancona, riparte il cantiere del nuovo porto"],"Fine dei lavori prevista per il 2028."),
("cronaca","Friuli-Venezia Giulia",12.6,1,["Trieste, la bora supera i 100 chilometri orari"],"Chiusi i moli e alcuni parchi."),
("cronaca","Abruzzo",6.9,2,["L'Aquila, consegnate le ultime case ricostruite in centro","L'Aquila, finita la ricostruzione di un altro isolato"],"Ventidue famiglie rientrano prima di Natale."),
("emergenze","Calabria",5.5,3,["Terremoto in Calabria, scossa di magnitudo 3.1 al largo di Tropea","Calabria, scossa di 3.1 davanti a Tropea"],"Avvertita sulla costa, nessun danno."),
("emergenze","Emilia-Romagna",13,2,["Maltempo, allerta gialla in Emilia-Romagna: fiumi sorvegliati"],"La Protezione civile invita a evitare i sottopassi."),
("politica","",2.4,5,["Decreto carceri, via libera del Consiglio dei ministri","Il governo approva il decreto carceri","Carceri, il Consiglio dei ministri approva il decreto"],"Previste assunzioni e nuovi posti entro due anni."),
("politica","",5.9,4,["Legge elettorale, riparte il confronto in commissione","Legge elettorale, le opposizioni chiedono tempi più lunghi"],"Le audizioni riprendono a gennaio."),
("politica","",8.8,3,["Regionali, trovato l'accordo sul candidato in Veneto"],"L'annuncio ufficiale dopo le feste."),
("mondo","",.8,11,["Kiev, colloqui sulla tregua: primo scambio di proposte","Ucraina, si tratta sulla tregua: scambio di proposte a Kiev","Tregua in Ucraina, le delegazioni si scambiano le proposte"],"I negoziatori parlano di passi avanti ma restano aperti i nodi sui territori."),
("mondo","",1.9,7,["Gaza, riapre un valico per gli aiuti umanitari","Aiuti a Gaza, riaperto uno dei valichi"],"Attesi cento camion al giorno."),
("mondo","",3.1,5,["Giappone, forte scossa al largo di Hokkaido: nessun allarme tsunami","Terremoto in Giappone, nessun allarme tsunami"],"I treni veloci sono stati fermati per controlli."),
("mondo","",4.4,4,["Bruxelles, intesa sui fondi per la difesa comune","Difesa, i Ventisette trovano l'intesa sui fondi"],"Il testo passa ora al Parlamento europeo."),
("mondo","",6.2,3,["Usa, la Fed lascia i tassi fermi","Stati Uniti, tassi invariati"],"La prossima riunione è a gennaio."),
("mondo","",7.7,3,["Brasile, piogge record nel Sud: migliaia di sfollati"],"Chiuse le scuole in trenta comuni."),
("mondo","",9.9,3,["Parigi, riaperta la linea ferroviaria con Londra","Francia, tornano i treni tra Parigi e Londra"],"Il guasto aveva fermato le partenze per dodici ore."),
("mondo","",12.1,2,["Sudan, le Nazioni Unite chiedono corridoi per gli aiuti a Khartoum"],"Servono fondi per i primi tre mesi del 2027."),
("mondo","",14.0,2,["Taiwan, esercitazioni nello Stretto: la protesta di Taipei"],"Pechino parla di manovre programmate."),
("mondo-en","",1.2,5,["Ceasefire talks resume in Kyiv as both sides trade proposals","Kyiv hosts new round of ceasefire talks"],"Negotiators describe progress but say territory remains unresolved."),
("mondo-en","",3.3,4,["Strong quake strikes off northern Japan, no tsunami warning","Japan earthquake: no tsunami warning issued"],"Bullet trains were halted for inspection."),
("mondo-en","",5.0,3,["Record rainfall displaces thousands in southern Brazil"],"Schools were closed in dozens of towns."),
("mondo-en","",8.1,2,["Nairobi summit agrees on regional climate fund"],"The fund will start operating next year in Kenya."),
("economia","",2.0,5,["Piazza Affari chiude in rialzo, bene le banche","Borsa, Milano in rialzo con le banche"],"Lo spread resta stabile."),
("economia","",4.9,4,["Bollette, il prezzo dell'energia scende del 4 per cento a gennaio","Energia, bollette in calo a gennaio"],"Il calo riguarda le famiglie nel mercato tutelato."),
("economia","",7.4,3,["Pensioni, il calendario dei pagamenti di gennaio"],"Accrediti dal 3 gennaio per tutti."),
("economia","",10.8,2,["Istat, cresce l'occupazione tra i giovani"],"Il dato è il migliore degli ultimi cinque anni."),
("cyber","",3.7,4,["Falla critica in un router molto diffuso, aggiornamento urgente","Router vulnerabili: pubblicata la correzione"],"Il difetto permette di entrare senza password."),
("cyber","",7.9,2,["Ransomware contro un'azienda di logistica, servizi rallentati"],"L'azienda ha avviato le verifiche."),
("cyber-en","",2.6,4,["Browser maker ships emergency fix for actively exploited bug","Emergency browser update fixes exploited vulnerability"],"Users should restart to apply the patch."),
("cyber","",5.1,4,["Attacco hacker all'Ospedale San Galdino, prenotazioni ferme","Ospedale San Galdino bloccato dagli hacker, chiesto un riscatto"],"Il gruppo NeroLupo rivendica l'attacco e chiede un riscatto. Visite rinviate a Cremona."),
("cyber","",52,3,["Ospedale San Galdino, attacco informatico: computer fuori uso","Blackout informatico all'Ospedale San Galdino"],"I tecnici parlano di un attacco informatico. Pronto soccorso regolare."),
("cyber","",76,2,["Falla CVE-2024-3400 nei firewall, tornano gli attacchi"],"Chi non ha aggiornato rischia accessi abusivi."),
("cyber","",98,2,["Arrestati a Bari due uomini per truffe online agli anziani"],"L'indagine della polizia postale è durata sei mesi."),
("cyber","",30,1,["Cybersicurezza, al via il corso gratuito per le imprese"],"Iscrizioni aperte fino a gennaio."),
("cyber-en","",20,3,["Harbor Freight Lines hit by ransomware, deliveries delayed","Ransomware gang claims attack on Harbor Freight Lines"],"The Graypine group says it stole company data."),
("politica","",55,6,["Manovra, il Senato avvia l'esame: voto finale previsto prima di Natale","Senato, manovra in Aula: il voto finale atteso il 23"],"I capigruppo avevano fissato il voto prima delle feste."),
("politica","",101,4,["Manovra, via libera della commissione al Senato","Senato, la commissione approva la manovra"],"Il testo passa in Aula con centoventi modifiche."),
("politica","",80,3,["Senato, polemica sul nuovo regolamento delle visite"],"Le scolaresche potranno entrare solo due giorni."),
("mondo","",9.2,4,["Lisbona, inaugurato il nuovo ponte ferroviario sul Tago","Portogallo, apre il ponte ferroviario di Lisbona"],"I primi treni passano da oggi."),
("mondo-en","",6.4,4,["Ferry strike strands thousands on Tasmania's coast","Thousands stranded as Tasmania ferry strike continues"],"Talks between unions and the operator resume on Monday."),
("tecnologia","",2.8,4,["Spazio, partito il satellite italiano che misura i ghiacci","In orbita il satellite italiano per i ghiacci"],"La missione durerà cinque anni."),
("tecnologia","",6.0,3,["Batterie, una nuova cella si ricarica in nove minuti"],"I test sono stati condotti in laboratorio."),
("tecnologia","",9.4,2,["Intelligenza artificiale, le regole europee dal 2027"],"Le aziende hanno un anno per adeguarsi."),
("sport","",1.4,6,["Serie A, rinviata per neve la gara delle 18","Neve, rinviata la partita delle 18 di Serie A"],"La nuova data sarà fissata dopo le feste."),
("sport","",3.0,4,["Sci, doppietta azzurra nel gigante","Gigante, due azzurre sul podio"],"È la prima doppietta della stagione."),
("sport","",5.7,3,["Tennis, il calendario della nuova stagione"],"Si parte dall'Australia."),
("gossip","",4.0,3,["Sanremo, svelati i nomi dei co-conduttori","Sanremo, ecco chi salirà sul palco"],"L'annuncio durante il telegiornale."),
("gossip","",8.0,2,["Nozze a sorpresa per l'attrice della fiction dell'anno"],"Cerimonia con pochi invitati."),
]
LUOGHI = ["Novara","Vercelli","Cuneo","Como","Bergamo","Brescia","Cremona","Pavia","Trento","Bolzano","Verona","Padova","Vicenza","Treviso","Udine","Savona","Parma","Modena","Ferrara","Ravenna","Rimini","Pisa","Livorno","Arezzo","Grosseto","Terni","Pesaro","Macerata","Viterbo","Latina","Frosinone","Pescara","Teramo","Campobasso","Salerno","Caserta","Benevento","Foggia","Lecce","Taranto","Potenza","Cosenza","Catanzaro","Palermo","Messina","Siracusa","Trapani","Ragusa","Cagliari","Sassari","Nuoro","Aosta"]
FATTI = ["riapre il teatro comunale dopo il restauro","nuovi autobus elettrici da gennaio","il mercatino resta aperto fino all'Epifania","due feriti in un tamponamento sulla statale","volontari raccolgono mille giocattoli","il Comune pianta duecento alberi","guasto all'acquedotto, disagi in due quartieri","ritrovato l'escursionista disperso"]

def scrivi(d):
    os.makedirs(d, exist_ok=True)
    R = random.Random(4); ora = time.time()
    fonti = json.load(open(os.path.join(QUI, "..", "assets", "fonti.json"), encoding="utf-8"))
    per = {f["id"]: [] for f in fonti}; n = 0
    com = {r.split("\t")[0]: int(r.split("\t")[1]) for r in open(os.path.join(QUI,"..","assets","comuni.tsv"), encoding="utf-8").read().split("\n") if r.endswith("\t1")}
    reg = open(os.path.join(QUI,"..","assets","regioni.txt"), encoding="utf-8").read().split("\n")
    eventi = list(E)
    for i,l in enumerate(LUOGHI): eventi.append(("cronaca", reg[com[l]], 1.5+i*.55, 1, [f"{l}, {FATTI[i%len(FATTI)]}"], ""))
    for tema, regione, ore, quante, titoli, testo in eventi:
        lingua = "en" if tema.endswith("-en") else "it"; tema = tema.replace("-en", "")
        ok = [f for f in fonti if f["lingua"]==lingua and ((f["tema"]==tema and not f["regione"]) or (f["regione"] and f["regione"]==regione) or (f["tema"]=="auto" and not f["regione"]))]
        if not ok: continue
        R.shuffle(ok); ok.sort(key=lambda f: f["regione"]!=regione or not regione)
        viste = set()
        for f in ok:
            if len(viste) >= quante: break
            if f["testata"] in viste: continue
            viste.add(f["testata"]); n += 1
            per[f["id"]].append((titoli[len(viste)-1] if len(viste) <= len(titoli) else R.choice(titoli), testo if R.random()<.8 else "", tema, ora - ore*3600 - R.random()*2400 + (R.random()*3000 if quante>4 else 0), n))
    G=["lun","mar","mer","gio","ven","sab","dom"]; M=["gen","feb","mar","apr","mag","giu","lug","ago","set","ott","nov","dic"]
    for f in fonti:
        v = sorted(per[f["id"]], key=lambda x: -x[3]); p = os.path.join(d, f["id"]+".xml")
        def data(t):
            if f["testata"] != "Sky TG24": return formatdate(t)
            g = time.gmtime(t); return f"{G[g.tm_wday]}, {g.tm_mday:02d} {M[g.tm_mon-1]} {g.tm_year} {time.strftime('%H:%M:%S', g)} GMT"
        if f["id"] == "wired":
            open(p,"w").write('<feed xmlns="http://www.w3.org/2005/Atom"><title>x</title>'+"".join(f'<entry><title>{html.escape(t)}</title><link href="https://esempio.invalid/{k}"/><updated>{time.strftime("%Y-%m-%dT%H:%M:%SZ",time.gmtime(q))}</updated><summary>{html.escape(s)}</summary></entry>' for t,s,_,q,k in v)+"</feed>"); continue
        open(p,"w",encoding="utf-8").write('<?xml version="1.0" encoding="UTF-8"?><rss version="2.0"><channel><title>x</title>'+"".join(f'<item><title><![CDATA[{t}]]></title><link>https://esempio.invalid/{te}/{k}?utm_source=rss</link><description>&lt;p&gt;{html.escape(html.escape(s))}&lt;/p&gt;</description><pubDate>{data(min(q,ora-60))}</pubDate></item>' for t,s,te,q,k in v)+"</channel></rss>")
    # Fonti guaste
    open(os.path.join(d,"dday.xml"),"w").write("<html><body>Pagina non trovata</body></html>"); os.remove(os.path.join(d,"biccy.xml"))
    iso = lambda h: time.strftime("%Y-%m-%dT%H:%M:%S.120000", time.gmtime(ora-h*3600))
    open(os.path.join(d,"ingv.txt"),"w").write("#EventID|Time|Latitude|Longitude|Depth/Km|Author|Catalog|Contributor|ContributorID|MagType|Magnitude|MagAuthor|EventLocationName|EventType\n"+"\n".join(f"{i}|{iso(h)}|{a}|{b}|{p}|SURVEY-INGV||||ML|{m}|--|{l}|earthquake" for i,(h,a,b,p,m,l) in enumerate([(1,40.83,14.14,2.1,2.4,"Campi Flegrei (Napoli)"),(5.6,38.75,15.75,12,3.1,"Costa calabra occidentale (Vibo Valentia)"),(9,42.4,13.3,11,2.0,"5 km NW L'Aquila (AQ)"),(20,43.0,13.1,9,2.6,"3 km E Norcia (PG)"),(40,37.7,15.0,3,2.2,"4 km S Milo (CT)")])))
    open(os.path.join(d,"cambi.xml"),"w").write("<x><Cube><Cube time='2026-12-22'><Cube currency='USD' rate='1.1812'/><Cube currency='JPY' rate='183.42'/><Cube currency='GBP' rate='0.8731'/><Cube currency='CHF' rate='0.9312'/></Cube><Cube time='2026-12-21'><Cube currency='USD' rate='1.1780'/><Cube currency='JPY' rate='184.10'/><Cube currency='GBP' rate='0.8740'/><Cube currency='CHF' rate='0.9305'/></Cube></Cube></x>")
    it = lambda t,l,p,a,b,ti: f'<item><title>{ti}</title><link>https://www.gdacs.org/report.aspx</link><pubDate>{formatdate(ora-9000)}</pubDate><gdacs:iscurrent>true</gdacs:iscurrent><gdacs:eventtype>{t}</gdacs:eventtype><gdacs:alertlevel>{l}</gdacs:alertlevel><gdacs:country>{p}</gdacs:country><geo:Point><geo:lat>{a}</geo:lat><geo:long>{b}</geo:long></geo:Point></item>'
    open(os.path.join(d,"gdacs.xml"),"w").write('<rss><channel>'+it("FL","Orange","Brazil",-30,-51,"Orange flood alert in Brazil")+it("EQ","Green","Chile",-30,-71,"Green earthquake")+it("TC","Red","Philippines",13,124,"Red alert for tropical cyclone")+"</channel></rss>")
    json.dump([{"sha":"5580ecc45af33ab7792a99ac447c4d475e91a49b"}], open(os.path.join(d,"dpc-commits.json"),"w"))
    json.dump({"files":[{"filename":"files/topojson/20261222_1422_tomorrow.json"}]}, open(os.path.join(d,"dpc-commit.json"),"w"))
    print(n, "articoli di prova")

def servi(d, porta):
    from http.server import SimpleHTTPRequestHandler, ThreadingHTTPServer
    class H(SimpleHTTPRequestHandler):
        def __init__(s,*a): super().__init__(*a, directory=d)
        def log_message(s,*a): pass
        def ok(s,v):
            b=json.dumps(v).encode(); s.send_response(200); s.send_header("Content-Type","application/json"); s.send_header("Content-Length",str(len(b))); s.end_headers(); s.wfile.write(b)
        def do_GET(s):
            if s.path=="/v1/models": return s.ok({"data":[{"id":"nomic-embed-text"},{"id":"qwen-di-prova"}]})
            if s.path=="/health": return s.ok({"service":"strata"})
            if s.path=="/hdblog.xml": return s.send_error(403)
            super().do_GET()
        def do_POST(s):
            q=json.loads(s.rfile.read(int(s.headers["Content-Length"]))); t=q["messages"][-1]["content"]
            if "chat_template_kwargs" in q: return s.send_error(400)   # servizio che non conosce l'opzione
            sis=q["messages"][0]["content"]
            if "Prepari la ricerca" in sis:
                d=t.split("Domanda:")[-1].strip(); w=[x.strip("?.,:") for x in d.split() if len(x)>4 and x.lower() not in ("quali","questa","settimana","successo","notizie","giorni","italia","oggi?","sappiamo")]
                r="Ecco il piano:\n```json\n"+json.dumps({"domanda":d,"concetti":[] if "oggi" in d else [w or ["x"]],"dal":None,"al":None},ensure_ascii=False)+"\n```"
            elif "notizie numerate" in sis and "Compili" not in sis:
                import re
                v=re.findall(r"^\[(\d+)\] ([^,]+), [^:]*:\d\d: ([^\n.]+)",t,re.M)
                r="NON TROVATO" if "marziani" in t else " ".join(f"{x[2]} [{x[0]}]." for x in v[:3])+"\n"+(f"Secondo il commissario Zanardelli i danni superano i 987 milioni [{v[0][0]}]. " if v else "")+"La situazione resta incerta."
            elif "Riconosci le notizie" in sis:
                r="\n".join(l.split(".")[0]+" A" for l in t.split("Notizie:")[1].strip().split("\n") if any(k in l.lower() for k in ("ransomware","router","phishing"))) or "NESSUNA"
            elif "Decidi se una notizia" in sis: r="NO: riguarda i browser" if "browser" in t.lower() else "SI: parla di un attacco o di una falla che riguarda chi vive in Italia"
            elif "Confronti come testate" in sis:
                r=json.dumps({"comune":[{"testo":"La scossa è di magnitudo 2.4","fonti":[1,2,3]}],"solo":[{"testo":"L'epicentro è a Pozzuoli","fonti":[2]},{"testo":"I morti sono 12","fonti":[1]}],"contrasti":[{"su":"Dove","versioni":[{"dice":"ai Campi Flegrei","fonti":[1]},{"dice":"a Pozzuoli","fonti":[2,3]}]}]},ensure_ascii=False)
            elif "Compili un registro" in sis:
                v=[]
                for l in t.strip().split("\n"):
                    n,x=l.split(". ",1); b=x.lower(); o={"n":int(n),"tipo":"altro","colpito":"","settore":"","attore":"","metodo":""}
                    if "san galdino" in b: o.update(tipo="attacco",colpito="Ospedale San Galdino",settore="sanità",attore="NeroLupo" if "nerolupo" in b else "LockBit",metodo="ransomware")
                    elif "harbor" in b: o.update(tipo="attacco",colpito="Harbor Freight Lines",settore="trasporti",attore="Graypine",metodo="ransomware")
                    elif "logistica" in b: o.update(tipo="attacco",colpito="un'azienda di logistica",settore="trasporti",metodo="ransomware")
                    elif "router" in b or "cve-" in b or "browser" in b: o.update(tipo="falla",settore="tecnologia",metodo="sfruttamento di una falla")
                    elif "arrestati" in b: o.update(tipo="indagine",settore="cittadini",metodo="phishing")
                    elif "sms" in b: o.update(tipo="truffa",settore="cittadini",metodo="phishing")
                    v.append(o)
                r="Ecco:\n"+json.dumps(v,ensure_ascii=False)
            elif "Ricostruisci come si sviluppa" in sis:
                p=t.split("Altre notizie:")[0].lower(); k=next((k for k in ("manovra","san galdino","tregua","neve") if k in p),"zzz")
                r="\n".join(l.split(".")[0] for l in t.split("Altre notizie:")[1].strip().split("\n") if k in l.lower()) or "NESSUNA"
            elif "a chi si era fermato" in sis:
                import re
                n=re.findall(r"^\[(\d+)\]",t.split("Notizie nuove:")[1],re.M); r=f"Il voto finale slitta al 28 dicembre [{n[0]}]. Il ministro Zanardelli si dimette [{n[0]}]."
            elif "racconta lo stesso fatto" in sis:
                import re
                r="\n".join(f"{n} {'NO' if any(k in x.lower() for k in ('tasmania','nairobi','lisbona')) else 'SI'}" for n,x in re.findall(r"^(\d+)\. (.+)$",t,re.M))
            elif "parole chiave in inglese" in sis:
                r="\n".join(l.split(".")[0]+". "+("Lisbon, railway, bridge, Tagus" if "Lisbona" in l else "talks, summit, Brussels, funds") for l in t.strip().split("\n"))
            elif t.startswith("1."): r="\n".join(f"{l.split('.')[0]}. [tradotto] {l.split('. ',1)[1]}" for l in t.strip().split("\n"))
            else: r="<think>ragiono</think>Testo di prova scritto dal finto servizio di IA: riprende la notizia in poche frasi, senza aggiungere nulla che non sia nelle fonti. Serve solo a controllare come si legge nella pagina."
            s.ok({"choices":[{"message":{"content":r}}]})
    ThreadingHTTPServer(("127.0.0.1", porta), H).serve_forever()

if sys.argv[1] == "--servi": servi(sys.argv[2], int(sys.argv[3]))
else: scrivi(sys.argv[1])
