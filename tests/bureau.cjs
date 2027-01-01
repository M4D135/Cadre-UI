// Exécuter avec playwright-core, CHROME et le dossier des trois démonstrations.
const assert = require("node:assert/strict");
const { chromium } = require("playwright-core");
const { pathToFileURL } = require("node:url");
const { resolve } = require("node:path");
const fichiers = process.argv[2] || ".";
const produits = [
  ["GLPI-Pilot", "glpi-pilot", ["tickets", "fiche", "suivi"]],
  ["Bibliotheque", "bibliotheque", ["catalogue", "ouvrage", "prets"]],
  ["WAPTEXT", "trio", ["Postes", "Accueil", "Depot"]],
];
const erreurs = [];
const cle = n => "cadre-ui." + n + ".v1";
const memoire = n => n==="trio" ? "cadre-ui.fenetres.v1" : cle(n)+".fenetres";
const detaches = p => p.locator("#deskTabs [data-tab-id][data-detache]").evaluateAll(ns => ns.map(n => n.dataset.tabId));
const plan = p => p.locator(".dk-cell").evaluateAll(ns => ns.map(n => n.dataset.pane));
const actif = p => p.locator(".dk-current").getAttribute("data-pane");
const ordre = p => p.locator("#deskTabs [data-tab-id]:visible").evaluateAll(ns => ns.map(n => n.dataset.tabId));
const commande = (p, op) => p.locator('#deskPopup [data-op="' + op + '"]').click();
const onglet = (p,id) => p.locator('#deskTabs [data-tab-key="' + id + '"]');
async function ouvrir(browser, nom) {
  const ctx = await browser.newContext({offline:true,viewport:{width:1366,height:768}});
  ctx.on("page", p => p.on("pageerror", e => erreurs.push(e.message)));
  ctx.on("request", r => {if (/^https?:/.test(r.url())) erreurs.push("requête réseau")});
  ctx.setDefaultTimeout(3500);
  const p = await ctx.newPage();
  await p.goto(pathToFileURL(resolve(fichiers,nom+".html")).href);
  return p;
}
async function sortir(p, id) {
  await onglet(p,id).click({button:"right"});
  const [f] = await Promise.all([p.waitForEvent("popup"),commande(p,"detacher")]);
  await f.locator("section").first().waitFor();
  assert.ok((await ordre(p)).includes(id));
  assert.ok((await detaches(p)).includes(id));
  assert.ok(!(await plan(p)).includes(id));
  return f;
}
async function commun(browser, nom, produit, vues) {
  const p = await ouvrir(browser,nom);
  assert.deepEqual(await plan(p),vues);
  for(const [width,height] of [[780,510],[900,615],[1280,1024],[1920,1080],[1366,768]]){
    await p.setViewportSize({width,height});
    await p.evaluate(()=>new Promise(r=>requestAnimationFrame(()=>requestAnimationFrame(r))));
    const valide = await p.evaluate(()=>{
      const pages = [...document.querySelectorAll("main .page.dk-pane:not([hidden])")];
      return pages.length === document.querySelectorAll(".dk-cell").length && pages.length>0 && pages.every(e=>{
        const r=e.getBoundingClientRect();
        return r.left>=0 && r.right<=innerWidth+1 && r.top>=0 && r.bottom<=innerHeight+1 && r.height>0;
      });
    });
    assert.ok(valide, nom+" "+width);
  }
  assert.deepEqual(await plan(p),vues);
  await p.locator('[data-activer="'+vues[1]+'"]').click();
  assert.equal(await actif(p),vues[1]);
  assert.deepEqual(await plan(p),vues);
  await onglet(p,vues[0]).click();
  await p.keyboard.press("Alt+m");
  assert.equal(await p.locator('#deskPopup [data-op^="plan-"]').count(),8);
  await p.keyboard.press("Escape");
  for(let i=0;i<30;i++){
    await p.keyboard.press("Alt+r");
    assert.deepEqual(await plan(p),[vues[0]]);
    await p.keyboard.press("Alt+z");
    assert.deepEqual(await plan(p),vues);
  }
  const depart=await ordre(p);
  assert.equal(depart.length,nom==="WAPTEXT"?9:3);
  const mobile=depart[2];
  await onglet(p,mobile).focus();
  await p.keyboard.press("Alt+Home");
  assert.deepEqual((await ordre(p)).slice(0,2),[depart[0],mobile]);
  assert.ok(!await p.locator('[data-tab-id="'+mobile+'"]').evaluate(n=>n.hasAttribute("data-epingle")));
  await p.keyboard.press("Alt+z");
  assert.deepEqual(await ordre(p),depart);
  const f=await sortir(p,vues[1]);
  const g=await sortir(p,vues[2]);
  await p.keyboard.press("Alt+r");
  await Promise.all([f,g].map(w=>w.isClosed()?null:w.waitForEvent("close")));
  assert.deepEqual(await ordre(p),depart);
  assert.deepEqual(await plan(p),[vues[0]]);
  assert.deepEqual(await detaches(p),[]);
  assert.deepEqual(await p.evaluate(()=>Object.keys(localStorage).sort()),[cle(produit),memoire(produit)].sort());
  assert.deepEqual(await p.evaluate(k=>JSON.parse(localStorage[k]).onglets,memoire(produit)),{});
  await p.reload();
  assert.deepEqual(await plan(p),[vues[0]]);
  await p.keyboard.press("Alt+m");await commande(p,"plan-6");
  assert.deepEqual(await plan(p),vues);
  // Même événement que l'hôte Win32 sur WM_CLOSE.
  const native=await sortir(p,vues[1]);
  await native.evaluate(()=>window.dispatchEvent(new Event("cadre-rattacher"))).catch(e=>{if(!native.isClosed())throw e;});
  if(!native.isClosed())await native.waitForEvent("close");
  assert.deepEqual(await ordre(p),depart);
  await p.context().close();
  console.log(nom,"— retour demandé par l’hôte, dimensions, activation, 30 cycles, ordre, 2 fenêtres, rechargement");
}
async function collection(browser,nom,produit,vues){
  const p=await ouvrir(browser,nom);
  const champ=p.locator("[data-filtre]");
  const filtre=nom==="GLPI-Pilot"?"Lille":"Architecture";
  await champ.fill(filtre);
  assert.match(await p.locator("#contexte").innerText(),/hors filtre/);
  await p.locator('[data-ligne="1"]').click();
  assert.equal(await p.locator('article[data-fiche="1"]:visible').count(),2);
  assert.doesNotMatch(await p.locator("#contexte").innerText(),/hors filtre/);
  const f=await sortir(p,vues[1]);
  assert.ok(await f.locator('[data-fiche="1"]').isVisible());
  await champ.fill("");
  await p.locator('[data-ligne="2"]').click();
  assert.ok(await f.locator('[data-fiche="2"]').isVisible());
  await f.keyboard.press("Alt+r").catch(e=>{if(!f.isClosed())throw e;});
  if(!f.isClosed())await f.waitForEvent("close");
  assert.deepEqual(await plan(p),[vues[0]]);
  await p.keyboard.press("Alt+m");await commande(p,"plan-6");
  assert.deepEqual(await plan(p),vues);
  assert.equal(await p.locator('article[data-fiche="2"]:visible').count(),2);
  await p.setViewportSize({width:720,height:510});
  await p.locator("#toggleNav").click();
  assert.ok(await p.locator("aside").isVisible());
  await p.keyboard.press("Escape");
  assert.ok(!await p.locator("aside").isVisible());
  await p.locator("[data-activer]").first().waitFor({state:"detached"});
  await champ.fill(filtre);
  await p.locator('[data-ligne="1"]').click();
  assert.deepEqual(await plan(p),[vues[1]]);
  await p.locator(".retour:visible").click();
  assert.equal(await champ.inputValue(),filtre);
  await p.setViewportSize({width:1366,height:768});
  await p.locator("[data-activer]").first().waitFor();
  assert.deepEqual(await plan(p),vues);
  await p.locator("#wxTheme").click();
  await p.keyboard.press("Alt+p");await commande(p,"sauver-1");
  const profil=await p.evaluate(()=>Object.entries(localStorage));
  assert.deepEqual(profil.map(([k])=>k).sort(),[cle(produit),cle(produit)+".1",memoire(produit)].sort());
  assert.ok(!JSON.stringify(profil).includes(filtre));
  assert.doesNotMatch(JSON.stringify(profil),/2840|L-023|comptabilité|maisons du fleuve/i);
  const fenetre=await sortir(p,vues[0]);
  const recherche=fenetre.locator("[data-filtre]");
  assert.equal(await recherche.inputValue(),filtre);
  await recherche.fill("aucun résultat 43472");
  assert.ok(await fenetre.locator("[data-vide]").isVisible());
  await recherche.fill("");
  await fenetre.locator('[data-ligne="0"]').click();
  await fenetre.close();
  await p.locator("#deskTabs [data-detache]").waitFor({state:"detached"});
  await p.keyboard.press("Control+k");
  assert.ok(await champ.evaluate(n=>document.activeElement===n));
  assert.equal(await champ.inputValue(),"");
  await p.reload();
  assert.equal(await p.locator("html").getAttribute("data-theme"),"dark");
  await p.context().close();
  console.log(nom,"— filtre, fiche détachée, rappel depuis la fille, retour étroit, liste détachée, profil");
}
async function attendreMemoire(p,produit,nombre) {
  // La géométrie d’une nouvelle fenêtre peut manquer jusqu’au relevé suivant.
  await p.waitForFunction(([cle,n])=>{
    const valeur=localStorage.getItem(cle);
    return valeur && Object.keys(JSON.parse(valeur).onglets).length===n;
  },[memoire(produit),nombre],{polling:100,timeout:6500});
}
async function toutesDetachees(browser,nom,produit){
  const p=await ouvrir(browser,nom);
  const titres=await ordre(p);
  const fenetres=[];
  for(const id of titres) fenetres.push(await sortir(p,id));
  assert.deepEqual(await ordre(p),titres);
  assert.deepEqual(await detaches(p),titres);
  assert.deepEqual(await plan(p),[]);
  assert.equal(await p.locator(".cadre-libre").count(),titres.length);
  await attendreMemoire(p,produit,titres.length);
  const capture=await p.evaluate(k=>JSON.parse(localStorage[k]),memoire(produit));
  assert.deepEqual(Object.keys(capture.onglets).sort(),[...titres].sort());
  const fille=fenetres[1];
  await fille.keyboard.press("Alt+r").catch(e=>{if(!fille.isClosed())throw e;});
  if(!fille.isClosed())await fille.waitForEvent("close");
  assert.deepEqual(await detaches(p),titres.filter(id=>id!==titres[1]));
  assert.deepEqual(await plan(p),[titres[1]]);
  assert.ok(fenetres.every(f=>f===fille||!f.isClosed()));
  await p.keyboard.press("Alt+r");
  await Promise.all(fenetres.map(f=>f.isClosed()?null:f.waitForEvent("close")));
  assert.deepEqual(await ordre(p),titres);
  assert.deepEqual(await detaches(p),[]);
  assert.equal(await p.locator(".cadre-rappel").count(),0);
  assert.deepEqual(await p.evaluate(k=>JSON.parse(localStorage[k]).onglets,memoire(produit)),{});
  await p.context().close();
  console.log(nom,"—",titres.length,"fenêtres, barre complète, rappel individuel puis général");
}
async function reprise(browser){
  const p=await ouvrir(browser,"GLPI-Pilot");
  const champ=p.locator("[data-filtre]");
  await champ.fill("Lille");
  const f=await sortir(p,"fiche");
  await champ.focus();
  await f.evaluate(()=>window.dispatchEvent(new Event("cadre-rattacher"))).catch(e=>{if(!f.isClosed())throw e;});
  if(!f.isClosed())await f.waitForEvent("close");
  assert.equal(await champ.inputValue(),"Lille");
  assert.ok(await champ.evaluate(e=>document.activeElement===e));
  await sortir(p,"suivi");
  await attendreMemoire(p,"glpi-pilot",1);
  const suite=p.waitForEvent("popup");
  await p.reload();
  const g=await suite;
  await g.locator("section").first().waitFor();
  assert.deepEqual(await detaches(p),["suivi"]);
  assert.equal(await champ.inputValue(),"");
  await p.keyboard.press("Alt+r");
  if(!g.isClosed())await g.waitForEvent("close");
  assert.deepEqual(await detaches(p),[]);
  await p.context().close();
  console.log("GLPI Pilot — focus conservé au rattachement et reprise après rechargement");
}
async function degrades(browser){
  const p = await ouvrir(browser,"GLPI-Pilot");
  await p.addInitScript(()=>{
    window.open=()=>null;
    Object.defineProperty(window,"localStorage",{get(){throw new Error("indisponible")}});
  });
  await p.reload();
  await p.locator("[data-detacher]").click();
  assert.match(await p.locator("#status").innerText(),/bloquée/);
  assert.deepEqual(await plan(p),["tickets","fiche","suivi"]);
  await p.locator("#wxTheme").click();
  assert.match(await p.locator("#status").innerText(),/Stockage indisponible/);
  await p.locator('[data-ligne="3"]').click();
  assert.equal(await p.locator('[data-fiche="3"]:visible').count(),2);
  await p.context().close();
  console.log("GLPI-Pilot — fenêtres et stockage indisponibles");
}
(async()=>{
  const browser=await chromium.launch({executablePath:process.env.CHROME,headless:true,args:["--disable-background-networking"]});
  try {
    console.log("Chromium",browser.version());
    for(const args of produits){
      await commun(browser,...args);
      await toutesDetachees(browser,...args);
      if(args[0]!=="WAPTEXT")await collection(browser,...args);
    }
    await reprise(browser);
    await degrades(browser);
    assert.deepEqual(erreurs,[]);
  } finally {await browser.close();}
})().catch(e=>{console.error(erreurs,e);process.exitCode=1;});
