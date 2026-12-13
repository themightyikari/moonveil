const reefs=[
  [
    "Moonveil",
    "21:30",
    "Opal Veil",
    "Torch polyps and folded rosettes",
    "Follow the cyan seams past the amphora. Opal light catches the lips of violet folds, then drifts across the silt. Two worn arches leave a dark lane for the passing giants.",
    "At night the coral edges separate from the blue floor. At noon watch the pale sand between the folds.",
    "#bbacff"
  ],
  [
    "Lagoon",
    "11:30",
    "Pearl Tide",
    "Antlers and rose cups",
    "A limestone arch catches the light above a field of little shell fragments. The sand is shallow enough to carry a long ripple, with warm highlights on its crest.",
    "Start at noon for moving caustics. At sunset, count the rose cups against the darker arch.",
    "#89f0df"
  ],
  [
    "Ember",
    "17:45",
    "Cinder Rise",
    "Lace fans and chimneys",
    "Look through the slit between the volcanic walls. Hot seams cut through a bed of cinders. The fans repeat the branching of the seams on a much larger scale.",
    "Sunset joins the amber water to the gravel. Night leaves bright points on the chimneys.",
    "#ffa67b"
  ],
  [
    "Abyss",
    "22:00",
    "Twin Pulse",
    "Vents and sea pens",
    "The channel drops between cobalt deposits. Light comes in pairs along the pens. Let your eyes settle on the darkest part of the shot and watch the small blue signals cross it.",
    "Try night with Life on. At noon look for the shoulders of the vents above the channel.",
    "#78afff"
  ],
  [
    "Pacific",
    "09:00",
    "Sun Lace",
    "Tiered tables and staghorns",
    "The tables form pink terraces above crushed coral. The opening below the shark gives a long view of the sand banks and made a ray-tracing defect easy to spot.",
    "Dawn gives the wreck a clean silhouette. Noon brings out the ivory table rims.",
    "#ffbcbd"
  ],
  [
    "Kelp",
    "14:00",
    "Fireflies",
    "Feather plumes and chalices",
    "Fronds divide the water into narrow windows. Look down for arcs of mossy shingle and flecks of ochre leaf litter. The smallest dots of light travel between the plants.",
    "Use afternoon light to see the green layers. At dusk follow the honey-colored tips.",
    "#c7ef85"
  ],
  [
    "Ruins",
    "16:00",
    "Gilded Echo",
    "Chalices, fans and low domes",
    "A broken line of paving leads past the jar toward submerged steps. Green patina interrupts the stone. Low domes leave the architecture readable from across the tank.",
    "A low sun picks out the missing slabs. At night look for gold at the edge of the turquoise glow.",
    "#ffdc8d"
  ]
];
const $=id=>document.getElementById(id);
const key=n=>n.toLowerCase();
const pad=n=>String(n).padStart(2,"0");
function tabs(host,values,action){
 values.forEach((label,i)=>{
  const b=document.createElement("button");b.type="button";b.innerHTML=label;
  b.addEventListener("click",()=>action(i));$(host).append(b)
 })
}
function selected(host,i){
 [...$(host).children].forEach((b,j)=>b.setAttribute("aria-pressed",j===i))
}
let habitat=0, hour=5;
tabs('habitats',reefs.map(([name])=>'<img src="art/'+key(name)+'-after.webp" alt="">'+name),i=>{history.replaceState(null,"","#reef-"+key(reefs[i][0]));showReef(i)});
const times=['Studio','07:00','12:00','18:00','22:00','✧ Glow'];
tabs('time',times,i=>{hour=i;showReef(habitat)});
function showReef(i){
 habitat=i;
 const [name,clock,glow,shape,story,tip,tone]=reefs[i];
 $('atlas').style.setProperty('--tone',tone);
 selected('habitats',i);selected('time',hour);
 const file=hour===5?"art/motion/glow-"+i+"-1.webp":"art/"+key(name)+"-"+["after","7","12","18","22"][hour]+".webp";
 const tide=$("tide");tide.hidden=hour!==5;
 if(hour!==5)tide.pause();
 if(tide.dataset.loop!==key(name)){
  tide.pause();tide.removeAttribute('src');tide.load();tide.dataset.loop=key(name);
 }
 if(window.watchLoops)watchLoops();
 $("portrait").src=$("large").href=file;
 $("portrait").alt=name+' reef at '+(hour?times[hour]:clock)+'. '+shape+'.';
 $('sceneCaption').textContent=hour===5?'22:00   /   '+glow:hour?times[hour]+'   /   Native study':clock+'   /   RTX study';
 $('number').textContent=pad(i+1)+'  /  07';
 $('place').textContent=name;$('glow').textContent=glow;$('shape').textContent=shape;
 $('story').textContent=story;$('tip').textContent=tip;
 $('reef-film').onclick=()=>screenFilm(1,6+[2,0,1,3,5,4,6][i]*3)
}
function reefLink(){
 const i=reefs.findIndex(([n])=>'#reef-'+key(n)===location.hash);
 if(i!==-1){showReef(i);$('atlas').scrollIntoView({behavior:'instant'})}
}
showReef(0);window.addEventListener("load",reefLink);window.addEventListener("hashchange",reefLink);
