const modes=['Original → Moonveil','Bioluminescence','DLSS 5 · Two passes','Vivid pre','Reef floors','Ray tracing','Render scale'];
const routes=['original','glow','two-pass','vivid','floors','rays','scale'];
let mode=0,zoom=false,scan=0,onePass=false;
const focus=[[40,49],[65,54],[45,49],[50,64],[63,49],[63,49],[57,54]];
reefs.forEach(([name])=>$('location').add(new Option(name,name)));
let frameCallback;
const frame=$('wipe').parentElement, twin=$('twins'), canvas=$('glowCanvas'), brush=canvas.getContext('2d');
const reels=['Moonveil','Ember','Pacific','Abyss'];
let subject=-1;
const reelId=()=>mode===0?'replay':key($('location').value);
function updateTape(t){
 const idx=Math.max(0,Math.min(959,Math.floor(t*24+0.0001)));
 const n=Math.floor(idx/24),data=recording.tape[n];
 $('seekFilm').value=t;
 $('clockFilm').textContent='0:'+String(n).padStart(2,'0')+' / 0:40';
 $('b').textContent=reels[Math.floor(n/10)];
 $('systemFilm').textContent=data[0].toFixed(1)+'% CPU · '+data[1]+' connections';
 for(let i=0;i<3;i++){
  const [mb,species]=data[i+2];
  $('track'+i).querySelector('span').textContent=mb.toLocaleString('en-US')+' MB · '+(species==='Clown'?'Clownfish':species);
 }
 for(const [i,b] of [...$('chapters').children].entries()) b.setAttribute('aria-pressed',String(Math.floor(n/10)===i));
 $('finder').hidden=true;
 if(subject<0)return;
 let [x,y]=recording.positions[idx*3+subject];
 if(zoom){
  x=x*2-parseFloat(frame.style.getPropertyValue('--fx'))*9.6;
  y=y*2-parseFloat(frame.style.getPropertyValue('--fy'))*5.4;
 }
 if(x<=+$('wipe').value*9.6||x>960||y<0||y>540)return;
 const marker=$('finder');
 marker.hidden=false;marker.style.left=x/9.6+'%';marker.style.top=y/5.4+'%';
 marker.textContent=['Orca','Editor','Discord'][subject];
}
function seekFilm(t){
 if(!twin.getAttribute('src')){twin.preload='auto';twin.src='art/motion/replay.mp4';twin.load()}
 twin.currentTime=Number(t);updateTape(Number(t))
}
$('seekFilm').oninput=e=>seekFilm(e.target.value);
for(const [i,b] of [...$('chapters').children].entries()) b.onclick=()=>seekFilm(i*10);
for(let i=0;i<3;i++) $('track'+i).onclick=()=>{
 subject=i===subject?-1:i;
 for(let j=0;j<3;j++) $('track'+j).setAttribute('aria-pressed',String(j===subject));
 stopSweep();split(subject===-1?50:0);
};
twin.onseeked=()=>drawTwins();
function drawTwins(t=twin.currentTime){
 if(mode>1||twin.dataset.loop!==reelId())return;
 if(mode===0)updateTape(t);
 if(twin.readyState<2||!twin.videoWidth)return;
 const w=canvas.width,h=canvas.height;
 const scale=zoom?2:1;
 const dx=zoom?parseFloat(frame.style.getPropertyValue('--fx'))/200*w:0;
 const dy=zoom?parseFloat(frame.style.getPropertyValue('--fy'))/200*h:0;
 brush.drawImage(twin,dx,dy,w/scale,h/scale,0,0,w,h);
 const x=Math.round(w*Number($('wipe').value)/100);
 if(x)brush.drawImage(twin,dx,dy+h,x/scale,h/scale,0,0,x,h);
 canvas.hidden=false;
}
function drawVideo(now,metadata){
 drawTwins(metadata?.mediaTime);
 if(!twin.paused&&mode<2){
  if(twin.requestVideoFrameCallback)frameCallback=twin.requestVideoFrameCallback(drawVideo);
  else frameCallback=requestAnimationFrame(drawVideo);
 }
}
twin.onplaying=()=>{
 if(twin.cancelVideoFrameCallback)twin.cancelVideoFrameCallback(frameCallback||0);
 else cancelAnimationFrame(frameCallback);
 $('freeze').textContent='Ⅱ Freeze';drawVideo()
};
twin.onpause=()=>{$('freeze').textContent='▶ Play'};
twin.onloadeddata=()=>drawTwins();
function split(v){
 $('wipe').value=v;
 frame.style.setProperty('--x',$('wipe').value+'%');
 $('a').hidden=+$('wipe').value<15;$('b').hidden=+$('wipe').value>85;
 $('toggleGlow').textContent=+$('wipe').value>=50?'✧ Glow on':'Glow off';
 $('wipe').setAttribute('aria-valuetext',$('wipe').value+'% '+$('a').textContent);
 $('readout').textContent=$('wipe').value+' / '+(100-$('wipe').value);
 drawTwins()
}
function stopSweep(){
 cancelAnimationFrame(scan);scan=0;$('sweep').textContent='Sweep ↔'
}
function updateLab(){
 stopSweep();
 const name=$('location').value,id=key(name),ix=$('location').selectedIndex;
 const config=[
 ['motion/upstream','motion/studio','PC Aquarium','Moonveil','One fictional desktop, 24 programs. Ahmet Sahin’s original follows the same 40 updates on the left. On the right, Moonveil changes reefs every ten seconds. Pick a swimmer to follow it through the whole tank. Drag the divider back for a comparison.','21:30　/　24 fps · Native raster · Glow 175% · Bloom 145%'],
 ['motion/glow-'+ix+'-0','motion/glow-'+ix+'-1','Glow off',reefs[ix][2],'Press B here or in the aquarium to light the reef. In '+name+', '+['violet lips shine along the rosettes like little moons.','pearl-white rims trace the cups around the arch.','orange fans light up like embers caught in a current.','the pens answer one another with paired blue pulses.','light draws a lace fringe along each coral terrace.','small sparks slip between the fronds.','turquoise seams follow the submerged steps.'][ix]+' Watch the same swimming fish cross the divider.','22:00   /   Matched native renders · Glow off vs 180%'],
 [onePass?'motion/single':'motion/baseline','motion/double',onePass?'One pass':'Neural off','Two passes','A frozen frame from our experimental “DLSS 5” setup. Inspect the fine branches and the glassy edges of the jellies. Both sides use DLSS SR and DXR. The public installer omits this separate neural provider.','720p → 1080p   /   Two post-upscale passes · RTX 3080'],
 ['motion/baseline','motion/vivid','Neural off','Vivid pre','One experimental pass on the 720p scene before Super Resolution. Compare the suspended particles and the texture of the sand. The same camera, DXR and glow settings stay in place. This provider is separate from the public download.','720p → 1080p   /   One pre-upscale pass · RTX 3080'],
 [id+'-before',id+'-after','Earlier floor','Rebuilt floor','Both captures use DXR. Look under the distant fish and along the bank where light used to break into little rows. Switch reefs to see how the materials change.','Seven habitats   /   720p → 1440p · DXR'],
 ['rays-off','rays-ultra','DXR off','DXR Ultra','Look around the stones and coral bases for the way shadows gather inside crevices. These archival captures predate the rebuilt terrain.','Lighting study   /   Shadows · occlusion · reflections'],
 ['upscale','native','720p → 1440p','Native 1440p','A matched demo at 11:00 in Pacific. The half-resolution image uses the native display scaler. This pair isolates raster resolution without the neural provider.','Pacific   /   One quarter of the input pixels']
 ][mode];
 $('location').parentElement.hidden=![1,4].includes(mode);
 $('neuralFrom').hidden=mode!==2;
 $('toggleGlow').hidden=mode!==1;
 $('freeze').hidden=mode>1;
 $('filmPanel').hidden=mode!==0;
 $('finder').hidden=true;
 subject=-1;
 for(let j=0;j<3;j++) $('track'+j).setAttribute('aria-pressed','false');
 $('freeze').textContent=twin.paused?'▶ Play':'Ⅱ Freeze';
 selected('modes',mode);
 const [x,y]=mode===4?focus[ix]:mode===1?[33,68]:[48,60];
 frame.style.setProperty('--fx',x+'%');frame.style.setProperty('--fy',y+'%');
 for(const [i,el] of [$('left'),$('right')].entries()){
  el.src='art/'+config[i]+'.webp';el.alt=config[i+2];
 }
 frame.classList.toggle('zoom',zoom);
 $('zoom').textContent=zoom?'Full frame −':'Inspect 2× ＋';
 $('zoom').setAttribute('aria-pressed',String(zoom));
 $('a').textContent=config[2];$('b').textContent=config[3];$('context').textContent=config[4];$('recipe').textContent=config[5];
 $('lab').style.setProperty('--tone',mode===1?reefs[ix][6]:'#79fbe1');
 canvas.hidden=true;twin.hidden=mode>1;
 if(mode>1){twin.pause()}
 else if(twin.dataset.loop!==reelId()){
  twin.pause();twin.preload='none';twin.removeAttribute('src');twin.load();twin.dataset.loop=reelId();
  delete twin.dataset.paused;$('freeze').textContent='▶ Play';
 }
 if(window.watchLoops)watchLoops();
 split(50)
}
function routeLab(){
 const slug=location.hash.slice(1).split('/');
 if(slug[0]!=='lab')return;
 const reply=slug[1]==='reply';
 mode=reply?1:Math.max(0,routes.indexOf(slug[1]));
 const i=reefs.findIndex(r=>key(r[0])===slug[2]);
 $('location').selectedIndex=i>=0?i:mode===4?4:0;
 zoom=false;updateLab();
 if(reply){
  split(0);
  $('context').textContent='Lux blinks twice. For the first time in three hundred years, the little red dot goes out. Somewhere in the dark, Dot is typing…';
 }
 if(slug[1])$('lab').scrollIntoView({behavior:'instant'});
}
function bookmark(){
 history.replaceState(null,'','#lab/'+routes[mode]+([1,4].includes(mode)?'/'+key($('location').value):''))
}
$('wipe').oninput=e=>{stopSweep();split(e.target.value)};
$('wipe').onpointerdown=stopSweep;
tabs('modes',modes,i=>{
 mode=i;zoom=false;
 if(mode===4)$('location').value='Pacific';
 if(mode===1)$('location').selectedIndex=habitat;
 bookmark();updateLab()
});
$('location').onchange=()=>{bookmark();updateLab()};
$('neuralFrom').onchange=e=>{onePass=e.target.value==='single';updateLab()};
$('zoom').onclick=()=>{
 zoom=!zoom;frame.classList.toggle('zoom',zoom);
 $('zoom').textContent=zoom?'Full frame −':'Inspect 2× ＋';
 $('zoom').setAttribute('aria-pressed',String(zoom));drawTwins()
};
frame.onpointermove=e=>{
 if(!zoom||e.buttons||e.pointerType==='touch')return;
 const r=frame.getBoundingClientRect();
 frame.style.setProperty('--fx',100*(e.clientX-r.left)/r.width+'%');
 frame.style.setProperty('--fy',100*(e.clientY-r.top)/r.height+'%');drawTwins();
};
$('freeze').onclick=()=>{
 if(twin.paused){delete twin.dataset.paused;moving=true;syncMotion();$('freeze').textContent='Ⅱ Freeze'}
 else {twin.dataset.paused='1';twin.pause();$('freeze').textContent='▶ Play'}
};
$('toggleGlow').onclick=()=>{stopSweep();split(+$('wipe').value>=50?0:100)};
$('resetWipe').onclick=()=>{stopSweep();split(50)};
$('sweep').onclick=()=>{
 if(scan){stopSweep();return}
 const start=performance.now(),initial=+$('wipe').value;
 $('sweep').textContent='Ⅱ Stop sweep';
 function sweep(now){
  const t=(now-start)/5600;
  if(t>=1||document.hidden){split(initial);stopSweep();return}
  split(50+50*Math.sin(2*Math.PI*t+Math.asin((initial-50)/50)));
  scan=requestAnimationFrame(sweep)
 }
 scan=requestAnimationFrame(sweep)
};
$('labWide').onclick=()=>{
 if(document.fullscreenElement)document.exitFullscreen();
 else if($('viewer').requestFullscreen)$('viewer').requestFullscreen().catch(()=>{});
};
if(!document.fullscreenEnabled)$('labWide').hidden=true;
document.addEventListener('fullscreenchange',()=>{$('labWide').textContent=document.fullscreenElement?'Exit view ×':'Expand ⛶'});
window.addEventListener('hashchange',routeLab);
document.addEventListener('keydown',e=>{
 if(e.key.toLowerCase()!=='b'||e.repeat||e.altKey||e.ctrlKey||e.metaKey||e.target.matches('input:not([type=range]),textarea,select,[contenteditable]')||document.querySelector('dialog[open]'))return;
 const box=frame.getBoundingClientRect();
 if(mode===1&&box.bottom>0&&box.top<innerHeight)$('toggleGlow').click()
});
updateLab();routeLab();

const study=[["Moonveil","2560x1440",60,60,58.39,58.34,56.91,57.57,17.63,17.51,10.42,12.91],["Lagoon","2560x1440",60,60,58.45,58.45,57.83,57.85,17.39,17.43,10.41,13.23],["Ember","1920x1080",60,60,58.43,58.49,57.71,57.78,17.56,17.42,10.44,13.2],["Abyss","1920x1080",60,60,58.53,58.67,57.97,57.83,17.31,17.41,10.42,13.23],["Pacific","2560x1440",60,60,58.43,58.45,57.67,57.68,17.49,17.41,10.44,13.48],["Kelp","1920x1080",60,60,58.65,58.45,58.17,56.83,17.24,18.72,10.41,13.18],["Ruins","1920x1080",60,60,58.43,58.48,56.75,57.38,18.75,17.59,10.4,13.25]];
const bench=[["Output FPS",3,65],["1% low · FPS",5,65],["0.1% low · FPS",7,65],["Longest · ms",9,21],["Median GPU · ms",11,15]];
function plot(i){
 selected("metrics",i);
 $('chart').replaceChildren();
 const [title,idx,max]=bench[i];
 for(const row of study){
  const r=document.createElement('div');r.className='chartrow';
  r.innerHTML='<div>'+row[0]+'<small>'+row[1].replace('x','×')+'</small></div>'+[0,1].map(j=>'<div class="bar"><i style="width:'+100*row[idx-1+j]/max+'%"></i><b><span class="sr">'+(j?'720p':'540p')+' '+title+' </span>'+row[idx-1+j].toFixed(2)+'</b></div>').join('');
  $('chart').append(r)
 }
 $('interpret').textContent=title+' • '+(i<3?'Higher is better.':'Lower is better.')+' Bars start at zero. Each reef label includes the 720p test’s Windows surface dimensions.'
}
tabs('metrics',bench.map(b=>b[0]),plot);plot(2);
