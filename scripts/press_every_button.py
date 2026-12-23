#!/usr/bin/env python3
"""Press every button by touch in the real page, in three different games.
Needs Google Chrome. Reads index.html from disk, so no server is touched."""
import pathlib, shutil, sys, tempfile

ROOT = pathlib.Path(__file__).resolve().parent.parent
sys.path.insert(0, str(ROOT))
from render_video import SEED_JS, Chrome  # noqa: E402

CODE=r"""
(()=>{const out=[],ok=(n,v)=>{out.push((v?'ok   ':'FAIL ')+n)};
let clk=100; const go=(s)=>{for(let i=0;i<s*20;i++){clk+=.05;GAME.frame(.05,clk)}}; const S=()=>GAME.state, G=GAME;
const at=(e)=>{G.updateMetrics();const o=e.kind==='mach'?G.getMachine(e.id):e.kind==='crew'?S().crew.find(c=>c.id===e.id):e.kind==='pad'?G.slotOf(e.id):e.kind==='land'?G.regionOf(e.id):e.kind==='ship'?G.SHIP_POS:S().drops.find(d=>d.id===e.id);return G.P(o.x,e.kind==='ship'?1.1:e.kind==='pad'||e.kind==='land'?0:.6,o.z)};
const show=(e)=>{const o=e.kind==='mach'?G.getMachine(e.id):e.kind==='pad'?G.slotOf(e.id):e.kind==='land'?G.regionOf(e.id):null;if(o){G.lookAt(o.x,o.z,1.5);go(3)}};
const tap=(e)=>{const p=at(e);const h=G.hitTest(p[0],p[1]);G.handleTap(p[0],p[1],clk*1000);return h&&h.kind===e.kind&&h.id===e.id};
const twice=(e)=>{show(e);const p=at(e);clk+=1;G.handleTap(p[0],p[1],clk*1000);G.handleTap(p[0],p[1],clk*1000+200);G.updateHUD();return G.sheet&&G.sheet.kind===e.kind&&G.sheet.id===e.id};
const btn=(w)=>{const b=[...document.querySelectorAll('#sheet .btn')].find(b=>b.textContent.startsWith(w));if(!b||b.disabled)return false;b.click();return true};
const card=(w)=>{const b=[...document.querySelectorAll('#sheet .card')].find(b=>b.textContent.includes(w));if(!b||b.disabled)return false;b.click();return true};
const by=(t)=>S().machines.find(m=>m.type===t);
const fed=()=>G.stage('set pwr 90','set h2o 90','set o2 90','set bio 90');
const spot=(e)=>{show(e);clk+=1;const p=at(e);G.handleTap(p[0],p[1],clk*1000);G.updateHUD();return !!G.sheet&&G.sheet.kind==='pad'&&G.sheet.id===e.id};
go(30); ok('time waits for the habitat',S().time===0&&G.landing()&&S().crew.length===3&&!document.getElementById('toast').textContent.includes('undefined'));
const plot=()=>G.plots().find(p=>!G.getMachine(p.id)), seat=G.plots()[3];
ok('one tap offers the habitat',spot({kind:'pad',id:seat.id})&&card('Put it here')&&G.habitat().id===seat.id); go(6);
ok('the crew helped to build it',S().crew.every(c=>Math.hypot(c.x-seat.x,c.z-seat.z)<5));
spot({kind:'pad',id:plot().id});card('Power');ok('a second battery would cost the basics',card('Reactor')&&!card('Build it')&&G.missing().length===4);G.closeSheet();
for(const [need,name] of [['Power','Solar panels'],['Water','Filter'],['Air','Air maker'],['Food','Planter']]){spot({kind:'pad',id:plot().id});ok('build '+name,card(need)&&card(name)&&card(name));if(need!=='Food')go(5);}
ok('still landing while the last one is built',G.landing()); go(8); ok('the lander leaves',!G.landing()&&S().time>0);
G.stage('set parts 400','set ore 60','calm');
const solar=by('solar'); show({kind:'mach',id:solar.id});
ok('one tap names a machine',tap({kind:'mach',id:solar.id})&&!G.sheet&&G.labels!==0); go(.6);
const c=S().crew[0]; tap({kind:'crew',id:c.id}); ok('tap picks a crew member',G.selected===c.id); clk+=1;
tap({kind:'mach',id:solar.id}); ok('then a machine sends them',S().crew[0].targetId===solar.id); clk+=1;
ok('double tap opens a machine',twice({kind:'mach',id:by('filter').id}));
ok('swap',btn('Swap')&&G.workLeft(by('filter'))>0);G.closeSheet();
const pad=G.plots().find(p=>!G.getMachine(p.id));
ok('double tap opens a plot',twice({kind:'pad',id:pad.id}));
const p0=S().parts; ok('pick a need',card('Power')); ok('first tap sketches, free',card('Battery')&&S().parts===p0&&!G.getMachine(pad.id)&&G.sheet.pick==='battery');
ok('second tap builds',card('Battery')&&S().parts<p0&&G.getMachine(pad.id).type==='battery'&&!G.sheet);
const pad2=G.plots().find(p=>!G.getMachine(p.id));twice({kind:'pad',id:pad2.id});card('Water');ok('back',btn('Back')&&!G.sheet.need);G.closeSheet();
const near=G.REGIONS.find(G.canLook), far=G.REGIONS.find(r=>r.n&&!G.canLook(r));
ok('new ground opens a sheet',twice({kind:'land',id:near.id})); ok('send a scout',btn('Send')&&!!G.scoutOf(near));
if(far) ok('far ground stays shut',!twice({kind:'land',id:far.id}));
for(let i=0;i<40&&!G.seen(near);i++){fed();go(1)} ok('the scout tells',G.seen(near));
const other=G.REGIONS.find(G.canLook); if(other){show({kind:'land',id:other.id});const w=S().crew.find(c=>c.alive&&c.state!=='service');G.tapEntity({kind:'crew',id:w.id});clk+=1;tap({kind:'land',id:other.id});ok('crew, then ground, sends that one',S().crew.find(c=>c.id===w.id).look===other.id);}
G.stage('set parts 400');
ok('seen ground opens',twice({kind:'land',id:near.id})); ok('open it up',card('Open it up')&&!!G.ownLand(near.id));
for(let i=0;i<200&&!G.regionOpen(near);i++){fed();G.stage('home');go(1)} ok('the builder grids it',G.regionOpen(near));
G.stage('seen hill','land hill','machine hill1 beacon','step hill1 4','calm'); const b=by('beacon');
ok('the beacon opens',twice({kind:'mach',id:b.id})); ok('light it',btn('Light it')&&G.lighting()); 
G.stage('set pwr 0'); const l0=S().light; for(let i=0;i<4;i++){G.stage('set pwr 0');G.stepSim(.05)} ok('dark: the light waits',S().light-l0<.06);
const save=wasmSim.exportSaveB64(), was=JSON.stringify([S().light,S().seen,G.REGIONS.map(r=>r.land)]); G.resetGame(); ok('a new game has other land',JSON.stringify(G.REGIONS.map(r=>[r.land,r.x]))!==was);
ok('a saved game comes back with its land',!!G.loadGame(JSON.stringify({v:6,wasm:save}))&&JSON.stringify([S().light,S().seen,G.REGIONS.map(r=>r.land)])===was);
G.stage('light '+(G.LIGHT_SEC-1),'set pwr 90');for(let i=0;i<60&&!S().won;i++){fed();G.stepSim(.05)} 
const pic=document.getElementById('over-pic'); ok('a full day of light wins',S().won>0&&!document.getElementById('over').classList.contains('hidden')); ok('with a picture and a story',pic.src.length>20000&&/Lit the beacon/.test(pic.alt));
document.getElementById('btn-retry').click(); ok('keep going',!S().hold&&document.getElementById('over').classList.contains('hidden'));
document.getElementById('hud').click(); ok('the top shows the stocks',G.sheet.kind==='station'); G.closeSheet(); document.getElementById('btn-menu').click(); ok('menu',G.sheet.kind==='menu'); ok('see it all',btn('See it all')); go(3);
document.getElementById('btn-menu').click(); btn('Start over'); ok('start over asks twice',G.sheet&&btn('Really')&&S().time<1);
return out.join('\n')})()
"""


def play(seed):
    profile = tempfile.mkdtemp()
    chrome = Chrome(profile)
    try:
        chrome.call("Emulation.setDeviceMetricsOverride", width=390, height=844, deviceScaleFactor=1, mobile=True)
        chrome.call("Page.enable")
        chrome.call("Page.addScriptToEvaluateOnNewDocument", source=SEED_JS % seed)
        chrome.call("Page.navigate", url=(ROOT / "index.html").as_uri() + "#film")
        while not chrome.js("document.readyState === 'complete' && !!window.GAME"):
            pass
        return chrome.js(CODE)
    finally:
        chrome.close()
        shutil.rmtree(profile, ignore_errors=True)


if __name__ == "__main__":
    lines = [f"game {seed}: {line}" for seed in (5, 9, 31) for line in play(seed).splitlines()]
    bad = [line for line in lines if "FAIL" in line]
    print("\n".join(bad) or f"All {len(lines)} checks pass.")
    sys.exit(bool(bad))
