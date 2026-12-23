#!/usr/bin/env python3
"""Genera assets/fonti.json. Colonne: id | testata | nome | indirizzo | tema | regione | lingua | peso.
Tema "auto": decide il programma, dalle etichette dell'articolo e dalle parole del titolo."""
import json, os
R = {"abruzzo":"Abruzzo","basilicata":"Basilicata","calabria":"Calabria","campania":"Campania","emiliaromagna":"Emilia-Romagna","friuliveneziagiulia":"Friuli-Venezia Giulia","lazio":"Lazio","liguria":"Liguria","lombardia":"Lombardia","marche":"Marche","molise":"Molise","piemonte":"Piemonte","puglia":"Puglia","sardegna":"Sardegna","sicilia":"Sicilia","toscana":"Toscana","trentino":"Trentino-Alto Adige","umbria":"Umbria","valledaosta":"Valle d'Aosta","veneto":"Veneto"}
F = []
def f(id, testata, nome, url, tema, regione="", lingua="it", peso=2): F.append(dict(id=id, testata=testata, nome=nome, url=url, tema=tema, regione=regione, lingua=lingua, peso=peso))
A = "https://www.ansa.it/"
f("ansa-ultime","ANSA","Ultima ora",A+"sito/notizie/topnews/topnews_rss.xml","auto",peso=3)
for i,n,t in [("cronaca","Cronaca","cronaca"),("politica","Politica","politica"),("mondo","Mondo","mondo"),("economia","Economia","economia"),("sport","Sport","sport")]:
    f("ansa-"+i,"ANSA",n,f"{A}sito/notizie/{i}/{i}_rss.xml",t,peso=3)
f("ansa-tecnologia","ANSA","Tecnologia",A+"canale_tecnologia/notizie/tecnologia_rss.xml","tecnologia",peso=3)
f("ansa-scienza","ANSA","Scienza",A+"canale_scienza_tecnica/notizie/scienzaetecnica_rss.xml","tecnologia",peso=3)
f("ansa-europa","ANSA","Europa",A+"europa/notizie/rss.xml","mondo",peso=2)
for k,v in R.items(): f("ansa-"+k,"ANSA",v,f"{A}{k}/notizie/{k}_rss.xml","auto",v,peso=2)
for s,n,t in [("cronaca","Cronaca","cronaca"),("politica","Politica","politica"),("estero","Estero","mondo"),("economia","Economia","economia")]:
    f("agi-"+s,"AGI",n,f"https://www.agi.it/{s}/rss",t,peso=3)
f("adnkronos","Adnkronos","Prima pagina","https://www.adnkronos.com/RSS_PrimaPagina.xml","auto",peso=3)
f("adnkronos-ultimora","Adnkronos","Ultim'ora","https://www.adnkronos.com/RSS_Ultimora.xml","auto",peso=3)
f("rainews","Rai News","Tutte","https://www.rainews.it/rss/tutti","auto",peso=3)
for s,n,t in [("cronaca","Cronaca","cronaca"),("politica","Politica","politica"),("mondo","Mondo","mondo"),("economia","Economia","economia"),("spettacolo","Spettacolo","gossip")]:
    f("sky-"+s,"Sky TG24",n,f"https://tg24.sky.it/rss/tg24_flipboard.{s}.xml",t)
for s,n,t in [("cronaca","Cronaca","cronaca"),("politica","Politica","politica"),("esteri","Esteri","mondo"),("economia","Economia","economia")]:
    f("rep-"+s,"la Repubblica",n,f"https://www.repubblica.it/rss/{s}/rss2.0.xml",t)
for s,n,t in [("cronache","Cronache","cronaca"),("politica","Politica","politica"),("esteri","Esteri","mondo"),("economia","Economia","economia")]:
    f("cor-"+s,"Corriere della Sera",n,f"https://www.corriere.it/dynamic-feed/rss/section/{s}.xml",t)
for s,n,t in [("italia","Italia","auto"),("mondo","Mondo","mondo"),("economia","Economia","economia"),("finanza","Finanza","economia"),("tecnologia","Tecnologia","tecnologia")]:
    f("sole-"+s,"Il Sole 24 Ore",n,f"https://www.ilsole24ore.com/rss/{s}.xml",t)
for i,t,u in [("stampa","La Stampa","https://www.lastampa.it/rss/copertina.xml"),("post","Il Post","https://www.ilpost.it/feed/"),("messaggero","Il Messaggero","https://www.ilmessaggero.it/rss/home.xml"),("fatto","Il Fatto Quotidiano","https://www.ilfattoquotidiano.it/feed/"),("giornale","il Giornale","https://www.ilgiornale.it/feed.xml"),("libero","Libero","https://www.liberoquotidiano.it/rss.xml"),("tempo","Il Tempo","https://www.iltempo.it/rss.xml"),("manifesto","il manifesto","https://ilmanifesto.it/feed"),("fanpage","Fanpage","https://www.fanpage.it/feed/"),("open","Open","https://www.open.online/feed/"),("tgcom","TGcom24","https://www.tgcom24.mediaset.it/rss/homepage.xml")]:
    f(i,t,"Prima pagina",u,"auto")
for c,r,u in [("Roma","Lazio","www.romatoday.it"),("Milano","Lombardia","www.milanotoday.it"),("Napoli","Campania","www.napolitoday.it"),("Torino","Piemonte","www.torinotoday.it"),("Palermo","Sicilia","www.palermotoday.it"),("Catania","Sicilia","www.cataniatoday.it"),("Bologna","Emilia-Romagna","www.bolognatoday.it"),("Firenze","Toscana","www.firenzetoday.it"),("Genova","Liguria","www.genovatoday.it"),("Bari","Puglia","www.baritoday.it"),("Venezia","Veneto","www.veneziatoday.it"),("Ancona","Marche","www.anconatoday.it"),("Perugia","Umbria","www.perugiatoday.it"),("Trieste","Friuli-Venezia Giulia","www.triesteprima.it")]:
    f("today-"+c.lower(),"TriestePrima" if c=="Trieste" else c+"Today",r,f"https://{u}/rss","auto",r,peso=1)
f("euronews","Euronews","Italiano","https://it.euronews.com/rss","mondo")
for i,t,u in [("bbc","BBC","https://feeds.bbci.co.uk/news/world/rss.xml"),("guardian","The Guardian","https://www.theguardian.com/world/rss"),("aljazeera","Al Jazeera","https://www.aljazeera.com/xml/rss/all.xml"),("dw","Deutsche Welle","https://rss.dw.com/rdf/rss-en-world"),("france24","France 24","https://www.france24.com/en/rss"),("npr","NPR","https://feeds.npr.org/1004/rss.xml"),("nyt","The New York Times","https://rss.nytimes.com/services/xml/rss/nyt/World.xml"),("onu","Nazioni Unite","https://news.un.org/feed/subscribe/en/news/all/rss.xml"),("politico","Politico Europe","https://www.politico.eu/feed/")]:
    f(i,t,"World",u,"mondo","","en")
f("csirt","CSIRT Italia","Avvisi","https://www.acn.gov.it/portale/feedrss/-/journal/rss/20119/723192","cyber",peso=3)
f("certagid","CERT-AGID","Avvisi","https://cert-agid.gov.it/feed/","cyber",peso=3)
f("redhot","Red Hot Cyber","Notizie","https://www.redhotcyber.com/feed/","cyber")
f("cyber360","Cybersecurity360","Notizie","https://www.cybersecurity360.it/feed/","cyber")
for i,t,u in [("bleeping","BleepingComputer","https://www.bleepingcomputer.com/feed/"),("thn","The Hacker News","https://feeds.feedburner.com/TheHackersNews"),("krebs","Krebs on Security","https://krebsonsecurity.com/feed/"),("secaffairs","Security Affairs","https://securityaffairs.com/feed"),("record","The Record","https://therecord.media/feed")]:
    f(i,t,"Security",u,"cyber","","en")
f("ingvblog","INGV","INGVterremoti","https://ingvterremoti.com/feed/","emergenze",peso=3)
f("meteoweb","MeteoWeb","Notizie","https://www.meteoweb.eu/feed/","auto",peso=1)
f("bce","BCE","Comunicati","https://www.ecb.europa.eu/rss/press.html","economia","","en",1)
f("qualenergia","QualEnergia","Energia","https://www.qualenergia.it/feed/","economia",peso=1)
for i,t,u in [("hdblog","HDblog","https://www.hdblog.it/feed/"),("hwupgrade","Hardware Upgrade","https://feeds.hwupgrade.it/rss_news.xml"),("puntoinf","Punto Informatico","https://www.punto-informatico.it/feed/"),("wired","Wired Italia","https://www.wired.it/feed/rss"),("dday","DDay","https://www.dday.it/rss")]:
    f(i,t,"Tecnologia",u,"tecnologia")
f("ars","Ars Technica","Tecnologia","https://feeds.arstechnica.com/arstechnica/index","tecnologia","","en",1)
for i,t,u in [("gazzetta","La Gazzetta dello Sport","https://www.gazzetta.it/dynamic-feed/rss/section/last.xml"),("corsport","Corriere dello Sport","https://www.corrieredellosport.it/rss"),("tuttosport","Tuttosport","https://www.tuttosport.com/rss"),("oasport","OA Sport","https://www.oasport.it/feed/")]:
    f(i,t,"Sport",u,"sport")
for i,t,u in [("novella","Novella 2000","https://www.novella2000.it/feed/"),("biccy","Biccy","https://www.biccy.it/feed/"),("isaechia","Isa e Chia","https://www.isaechia.it/feed/"),("bitchyf","BitchyF","https://www.bitchyf.it/feed/")]:
    f(i,t,"Gossip",u,"gossip")
assert len({x["id"] for x in F}) == len(F) == len({x["url"] for x in F})
p = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "assets", "fonti.json")
open(p, "w", encoding="utf-8").write("[\n" + ",\n".join(json.dumps(x, ensure_ascii=False) for x in F) + "\n]\n")
print(len(F), "fonti,", len({x["testata"] for x in F}), "testate")
