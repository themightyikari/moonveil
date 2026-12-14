// The order in each log is the number row in Cove's Places menu.
const reefs = [
 ['moonveil','Moonveil','Drowned Crescent','0:16',[
  ['Pearl Court','Lyra, the lavender squat lobster, keeps an eye on a pearl held in brass rings. She takes her job very seriously for someone paid in leftovers.'],
  ['Violet Garden','Look along the branches. The tips of the fans pick up the light before the deeper plates do.'],
  ['Moon Arch','Hold W under the stone bridge. Watch the violet floor change to pale limestone on the way to Ruins.'],
  ['The Wreck','Look through the broken side of the Drowned Crescent. Follow the gaps in the planks around to the torn sail.'],
  ['Far Side','From behind the arch, line up the damaged ship with the opening. The two shores share the same water.'],
  ['Nacre Garden','Behind the opening view, a striped shell rests between violet colonies. Look for a pearly rim on the lip.']]],
 ['ruins','Ruins','A turn around David','0:18',[
  ['Threshold','A bronze sun marks the entrance to the court. Its rays point through a bed of broken paving stones.'],
  ['Marble Court','David’s face began with a scan of an 1890 plaster cast in Denmark. Swim past his ear to see how deeply the curls are carved.'],
  ['Regent’s Step','Regent owns the last decent patch of shade under the cornice. His blue antennae often give him away.'],
  ['The Oar Bed','The galley has lost most of its sides. Count the ribs, then look for the oar sockets and the foot of the mast.'],
  ['Jade Passage','Swim through the small arch past the fan. The water picks up a green cast as the kelp closes overhead.'],
  ['High Steps','Look across the court from the broken steps. The carvings, mosaic and sunken galley line up below.']]],
 ['kelp','Kelp','Lantern forest','0:24',[
  ['Lantern Run','Golden blades frame the way back to Ruins. Follow the open lane past the stone shoulders.'],
  ['Diving Bell','The brass diving bell has settled at an angle. Circle the port to find its mooring and thick amber glass.'],
  ['Moss’s Pool','Moss is a decorator crab. Wait for the little clump of seaweed on the shelf to start walking.'],
  ['Steam Tug','Circle the boiler, then rise to the rusted wheelhouse. Traces of the trawl gear survive on the deck.'],
  ['Needle Arch','Thread the narrow arch. The wheelhouse and funnel slide into view just past the stone.'],
  ['Sun Canopy','Look up into the crowns. The blades turn edge-on to the sun, and the whole forest briefly turns gold.']]],
 ['pacific','Mid-Pacific','Bluewater shelf','0:24',[
  ['Kelp Channel','At the edge of the shelf the last of the green water mixes with the blue. Face back toward Kelp for the return trip.'],
  ['Weather Buoy','Look under the instrument cage for the anchor chain. It disappears into the white sand.'],
  ['Skipper’s Shelf','Skipper, a spiny lobster, takes the long way across the terrace. The stripes on his feelers are easier to spot than his feet.'],
  ['Flying Boat','The yellow wingtip rests apart from the wreck. Follow the damaged edge back to the engine and look through the cabin.'],
  ['Clam Garden','A row of folded blue mantles catches the light under the red fans. Come back after dark with Glow switched on.'],
  ['Blue Drop','Look over the crater rim. Corals cling to the shallows above a blue trench between the cliffs.']]],
 ['lagoon','Tropical Lagoon','Sunburst Lagoon','0:24',[
  ['Pacific Pass','Look between the rock towers for the narrow path back to the caldera. The water changes from turquoise to blue.'],
  ['Beach Chair','Somebody left a straw hat, sunglasses and a coconut on the beach. The tide appears to have exceeded the forecast.'],
  ['Poppy’s Pool','Poppy patrols the sand beside the chair. None of the other residents have managed to book it.'],
  ['Outrigger','A torn sun covers the sail. Pass to the right of the hull and turn left behind the stern to find the passage to Ember.'],
  ['Sunburst Garden','The anemone tips glow among the mangrove roots. The beach chair is just across the sand.'],
  ['Tide Arch','Swim beneath the limestone bridge toward the gold fans. The white sand darkens over the next thirty metres.']]],
 ['ember','Ember','Firelace garden','0:24',[
  ['Lagoon Pass','Look back toward the white beach through the last of the bright fans. This is the return route to Lagoon.'],
  ['Stone Lantern','Inspect the little bells under the eaves and the knots in the rope. Light falls through the perforated stone.'],
  ['Cinder’s Shelf','Cinder spends the day sifting volcanic ash. From a distance the copper shell looks like one more stone.'],
  ['Research Sub','Look through the bow to the empty pilot’s seat. The western passage starts beyond the research sub.'],
  ['Firelace Garden','Follow a strand of light along the branches after dark. The lantern sits just beyond these copper fans.'],
  ['Black Smokers','Look up from the copper chimneys and follow the plumes toward the surface.']]],
 ['abyss','Abyss','Whale fall','0:24',[
  ['Ember Gate','A pointed stone arch separates the canyon from Ember. The red light fades into indigo across the thirty-four metre passage.'],
  ['Tide Clock','Three hands cross the brass dial. The clock keeps aquarium time, so pausing the water stops the hands too.'],
  ['Tuft’s Bank','Tuft, the yeti crab, works the dark sediment beside the clock. Look for the fine pale fringe on the claws.'],
  ['Whale Fall','Start at the jaw and follow the spine. Brittle stars, mussels and bone worms have moved into the shelter of the ribs.'],
  ['Midnight Choir','Watch points of light pass down the bell chains above the glass sponges. Compare noon and night below.'],
  ['Crystal Spires','Swim around the open geode. Different facets catch the light as you move across the bank.']]]
];
const byId=id=>document.getElementById(id);
const pad=n=>String(n).padStart(2,'0');
const time=t=>Math.floor(t/60)+':'+pad(Math.floor(t%60));
const groups=(id,labels,callback)=>labels.map((label,i)=>{
 const b=document.createElement('button');
 b.type='button'; b.textContent=label; b.onclick=()=>callback(i);
 byId(id).append(b); return b;
});
function select(buttons,i) {
 buttons.forEach((b,j)=>b.setAttribute('aria-pressed',String(j===i)));
}
const reel=byId('cover'), tour=byId('route'), box=byId('lightbox'), movie=byId('clip');
const reduce=matchMedia('(prefers-reduced-motion: reduce)');
let rolling=!reduce.matches&&!navigator.connection?.saveData;
let visible=true;
const locations=reefs.map(x=>x[1]);
const short=['Moonveil','Ruins','Kelp','Pacific','Lagoon','Ember','Abyss'];
let reelIndex=-1;
function updateStrip(index){
 if(index!==reelIndex){
  reelIndex=index;
  select(strip,index);
  byId('now').textContent=pad(index+1)+'  /  '+locations[index];
 }
 strip.forEach((b,j)=>b.style.setProperty('--progress',(j===index ? (reel.paused ? 100 : (reel.currentTime%4)*25):0)+'%'));
}
const strip=groups('strip',short,i=>{
 if(!reel.src)reel.poster=reefs[i][0]+'.webp';
 else reel.currentTime=i*4+.02;
 updateStrip(i);
});
strip.forEach((b,i)=>{
 b.setAttribute('aria-label','Show '+locations[i]);
 b.innerHTML='<img alt="" src="'+reefs[i][0]+'.webp"><span>'+short[i]+'</span>';
});
reel.ontimeupdate=()=>updateStrip(Math.min(6,Math.floor(reel.currentTime/4)));
function motion(){
 const play=rolling&&visible&&!box.open&&!document.hidden;
 byId('still').textContent=rolling?'Ⅱ   Pause reel':'▶   Play reel';
 if(!play){reel.pause();return}
 if(!reel.src){
  reel.src='current.mp4';
  if(reelIndex>0)reel.currentTime=4*reelIndex+.02;
 }
 reel.play().catch(e=>{if(e.name!=='AbortError'){rolling=false;motion()}});
}
byId('still').onclick=()=>{rolling=!rolling; motion()};
reduce.onchange=e=>{if(e.matches){rolling=false;motion()}};
new IntersectionObserver(([e])=>{visible=e.isIntersecting;motion()}).observe(byId('top'));
document.addEventListener('visibilitychange',motion);
updateStrip(0);

// 13 equal segments in the uncut film. Selected views use a separate player.
const legs=['Moonveil','Moon Arch','Ruins','Jade Passage','Kelp','Blue Channel','Pacific','Blue Drop','Lagoon','Tide Arch','Ember','Ember Gate','Abyss'];
const chapters=groups('chapters',legs,i=>jump(i*12));
chapters.forEach((b,i)=>{
 const t=document.createElement('small'); t.textContent=time(i*12); b.prepend(t);
 b.setAttribute('aria-label','Play '+legs[i]+' from '+time(i*12));
});
function refreshTour(){
 const t=tour.currentTime;
 const index=Math.min(12,Math.floor(t/12));
 chapters.forEach((b,i)=>b.setAttribute('aria-current',String(i===index)));
 byId('place').textContent=legs[index];
 byId('elapsed').textContent=time(t)+' / 2:36';
}
function jump(t){
 if(!Number.isFinite(t))return;
 tour.currentTime=Math.min(155.96,Math.max(0,t));
 tour.play().catch(()=>{byId('tourPlay').hidden=false});
 tour.scrollIntoView({block:'center'});
}
tour.onplay=()=>{byId('tourPlay').hidden=true};
tour.onended=()=>{byId('tourPlay').hidden=false};
tour.ontimeupdate=refreshTour;
byId('start').onclick=e=>{e.preventDefault();history.replaceState(null,'','#tour');jump(0)};
byId('tourPlay').onclick=()=>jump(0);
byId('gate').onclick=()=>jump(132);
document.addEventListener('cove:seek',e=>jump(e.detail.seconds));
refreshTour();

let reef=0,stop=0;
const ports=groups('ports',short,i=>show(i,0,true));
const stops=groups('stops',Array(6).fill(''),i=>show(reef,i,true));
function show(r,s,link=false){
 reef=r;stop=s;
 const [id,name,film,duration,places]=reefs[reef];
 const [label,body]=places[stop];
 const src=id+'-'+(s+1)+'.webp';
 byId('shot').src=src; byId('shot').alt=name+' · '+label+'. '+body;
 byId('region').textContent=name;
 byId('reefNo').textContent='Reef '+pad(r+1)+' / 07';
 byId('counter').textContent='Place '+pad(r*6+s+1)+' / 42';
 byId('label').textContent=label;
 byId('story').textContent=body;
 byId('filmLabel').textContent=film+' · '+duration;
 byId('permalink').href='#reef/'+id+'/'+(s+1);
 stops.forEach((b,i)=>{b.innerHTML='<kbd>'+(i+1)+'</kbd>'+places[i][0]});
 select(ports,r);select(stops,s);
 if(link)history.replaceState(null,'',byId('permalink').hash);
 if(box.open)enlarge();
}
function hashView(){
 const match=location.hash.match(/^#reef\/([a-z]+)\/([1-6])$/);
 if(!match)return false;
 const r=reefs.findIndex(item=>item[0]===match[1]);
 if(r<0)return false;
 show(r,Number(match[2])-1);
 byId('atlas').scrollIntoView();return true;
}
if(!hashView())show(6,3);
window.addEventListener('hashchange',hashView);
window.addEventListener('load',hashView,{once:true});
function step(d){
 const k=(reef*6+stop+d+42)%42;
 show(Math.floor(k/6),k%6,true);
}
for(const b of document.querySelectorAll('[data-dir]'))b.onclick=()=>step(+b.dataset.dir);
function display(video){
 tour.pause();reel.pause();
 byId('large').hidden=video;
 byId('browse').hidden=video;
 movie.hidden=!video;
 if(!box.open)box.showModal();
}
function enlarge(){
 byId('title').textContent=locations[reef]+' / '+byId('label').textContent;
 byId('large').src=byId('shot').src; byId('large').alt=byId('shot').alt;
 byId('detail').textContent=byId('story').textContent;
 display(false);
}
function screen(i){
 byId('title').textContent=locations[i]+' / '+reefs[i][2];
 movie.poster=reefs[i][0]+'.webp';movie.src=reefs[i][0]+'.mp4';
 display(true);
 movie.play().catch(()=>{});
}
box.addEventListener('keydown',e=>{
 if(movie.hidden&&['ArrowLeft','ArrowRight'].includes(e.key)){
  e.preventDefault();step(e.key==='ArrowRight'?1:-1);
 }
});
byId('plate').onclick=enlarge;
byId('watch').onclick=()=>screen(reef);
const lightPairs=[
 ['native','enhanced','Native','Enhanced','The same frozen school at Pearl Court. The enhanced capture combines one Vivid Pre pass, ray tracing and 720p to 1440p Super Resolution.'],
 ['marble','sunset','Midday','Sunset','Watch the shadows under David’s brow and the light along the broken columns as the sun sinks.'],
 ['kelp','kglow','Day','Night','At night, the edges of the kelp pick up pinpoints of gold. Use the diving bell as a reference for how the green water changes.'],
 ['bank','pglow','Day','Night','Watch the light below the weather buoy. After dark, the folded clam mantles cast a band of blue across the shelf.'],
 ['lagoon-5','laglow','Day','Night','Follow the tips of the anemones under the mangrove roots. By night, a blue fringe separates each crown from its neighbours.'],
 ['ember-5','embers','Day','Night','Start at the stone lantern and follow the firelace toward the left edge. The thinnest branches shine after dark.'],
 ['day','night','Noon','11 pm',byId('pairNote').textContent]
];
const lightButtons=groups('times',short,i=>{
 select(lightButtons,i);
 const [a,b,l,r,note]=lightPairs[i];
 byId('lit').src=a+'.webp'; byId('shade').src=b+'.webp';
 byId('lit').alt=locations[i]+' · '+l;
 byId('shade').alt=locations[i]+' · '+r;
 byId('pairNote').textContent=note;
 byId('leftTime').textContent=l; byId('rightTime').textContent=r;
 byId('deep').textContent='Play '+locations[i]+' · '+reefs[i][3]+' ↗';
 byId('deep').onclick=()=>screen(i);
});
select(lightButtons,6);
byId('deep').onclick=()=>screen(6);
byId('dismiss').onclick=()=>box.close();
box.onclose=()=>{movie.pause();movie.removeAttribute('src');movie.load();motion()};
box.addEventListener('click',e=>{if(e.target===box)box.close()});

const feed=[...byId('meal').children];
feed.forEach((b,i)=>b.onclick=()=>{
 select(feed,i);
 byId('food').src=['flakes','gather','scatter'][i]+'.webp';
 byId('food').alt=['A feeding ripple in open water','Process fish gathering close to the camera','Fish swimming apart after the meal'][i];
});
byId('wipe').oninput=e=>e.target.parentElement.style.setProperty('--split',e.target.value+'%');

function cue(){
 const match=location.hash.match(/^#film\/(\d{1,3})$/);
 if(!match||Number(match[1])>=156)return;
 const t=Number(match[1]);
 tour.currentTime=t; tour.preload='auto';
 byId('tourPlay').onclick=()=>jump(t);
 tour.scrollIntoView({block:'center'});
}
window.addEventListener('load',cue);
window.addEventListener('hashchange',cue);
