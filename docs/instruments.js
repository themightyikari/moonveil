// The desktop diagnostic capture and the synthetic split-screen replay are independent.
(()=>{
const points=recording.samples, end=points.length-1, slider=$('seekTrace'), chart=$('scopeChart');
const grid=chart.getContext('2d'), peak=points.reduce((i,v,k)=>v[3]>points[i][3]?k:i,0);
const fmt=x=>x?x.toFixed(2):'—';
const fields=['CPU · ms','GPU · ms','Base FPS','Output FPS','1% low','0.1% low'];
$('meters').innerHTML=fields.map(v=>'<div><small>'+v+'</small><strong></strong></div>').join('');
slider.max=end;
let cap=30, profile=1,timer;
function read(i){
 const row=points[i];
 slider.value=i;
 $('counter').textContent='+'+(row[0]-points[0][0]).toFixed(2)+' s';
 $('baseN').textContent=row[1];
 $('needle').style.left=(100*i/end)+'%';
 [...$('meters').querySelectorAll('strong')].forEach((s,j)=>s.textContent=fmt(row[j+2]));
}
function plotBudget(){
 const percent=+$('budget').value, ms=10*percent/cap;
 const hits=points.filter(row=>row[3]>ms).length;
 $('share').textContent=percent+'%';
 $('allow').textContent=ms.toFixed(2)+' ms target · '+hits+' of '+points.length+' GPU readings above it';
 selected('caps',[60,30,20].indexOf(cap));selected('power',profile);
 for(const b of $('caps').children)b.disabled=profile===2&&b.textContent!=='20';
 const W=chart.width,H=chart.height,max=Math.ceil(Math.max(ms,points[peak][3],...points.map(r=>r[2]))/5)*5+2;
 const y=v=>H-6-v*(H-14)/max;
 grid.clearRect(0,0,W,H);
 grid.font=(chart.clientWidth<600?'46':'24')+'px monospace';
 grid.fillStyle='#aabfd8';
 for(let v=0;v<max-1;v+=max>23?10:5){
   grid.fillStyle='#9edbf326';grid.fillRect(0,y(v),W,1);
   grid.fillStyle='#b7d1e6';if(v>0)grid.fillText(v+' ms',6,y(v)-7)
 }
 for(const [col,c] of [[3,'#ffc07c'],[2,'#70f7ef']]){
  grid.strokeStyle=c;grid.lineWidth=3;grid.beginPath();
  points.forEach((row,j)=>grid.lineTo(W*j/end,y(row[col])));
  grid.stroke();grid.lineTo(W,H);grid.lineTo(0,H);grid.closePath();
  const tint=grid.createLinearGradient(0,0,0,H);
  tint.addColorStop(0,c+'58');tint.addColorStop(1,c+'05');grid.fillStyle=tint;grid.fill()
 }
 grid.setLineDash([10,10]);grid.strokeStyle='#c5aaff';grid.beginPath();grid.moveTo(0,y(ms));grid.lineTo(W,y(ms));grid.stroke();grid.setLineDash([])
}
function stopTrace(){clearTimeout(timer);timer=null;$('runTrace').textContent='▶ Replay timings'}
slider.oninput=()=>{stopTrace();read(+slider.value)};
$('scopeField').onclick=e=>{
 const box=chart.getBoundingClientRect();stopTrace();
 read(Math.min(end,Math.max(0,Math.round((e.clientX-box.left)*end/box.width))))
};
$('peak').onclick=()=>{stopTrace();read(peak)};
$('runTrace').onclick=()=>{
 if(timer){stopTrace();return}
 $('runTrace').textContent='Ⅱ Hold';
 let i=+slider.value===end?0:+slider.value;
 function play(){
  read(i);
  if(i===end||document.hidden)return stopTrace();
  const delay=1000*(points[i+1][0]-points[i][0]);i++;timer=setTimeout(play,delay)
 }
 play()
};
$('motionControl').addEventListener('click',stopTrace);
tabs('power',['Full detail','Balanced','Eco'],i=>{
 profile=i;cap=i===2?20:30;$('budget').value=[100,70,45][i];plotBudget()
});
tabs('caps',['60','30','20'],i=>{cap=[60,30,20][i];plotBudget()});
$('budget').oninput=()=>{profile=-1;plotBudget()};
new ResizeObserver(plotBudget).observe(chart);
plotBudget();read(end);
const pages=[
 ['Tank','Read a busy desktop','CPU and Memory|These bars cover the machine. The orca row below shows Moonveil’s own MB and CPU share. Compare the process count with the number of fish. Moonveil groups copies of a program and lets smaller entries swim in a school.',
 'Flags and bubbles|A flag counts connections associated with a country. Hover one to pick out its fish. A new connection can put a flag inside a rising bubble.',
 'Controls and time|Click to feed, middle-click to startle. Time moves between presets and Auto. Open aquarium window brings the tank in front of your desktop.',
 'Take a break|Pause stops rendering, motion, sampling and sound. Resume from the dock or tray. The tray lists Ctrl+Alt+Shift+P when the global shortcut is available.'],
 ['Fish','Give the big ones room','Scale and density|Fish scale changes the whole cast together. Visible fish thins the crowd while the sampler keeps working. Swim speed also affects falling food.',
 'Jellies and flags|Jelly size adjusts all four moon jellies. Set Flag size to zero to hide the flags. Activity alerts limits program notices.',
 'Whale class|Auto can give one guest the megalodon while the resident orca tracks the tank. Choose a guest model or use regular humpbacks. Giant scale at zero restores ordinary guest whales.',
 'Try it|Start with Sparse, bring scale to 54% and raise density until the rock behind the school is just visible. Save the page before experimenting with Full.'],
 ['Light','Paint with living light','Exposure and bloom|Exposure changes the scene before tone mapping. Bloom softens bright edges. Start with the former and add the latter until the jelly bells just begin to glow.',
 'Sun shafts, sharpness and haze|Raise shafts for stronger columns of light. Sharpness defines scales. Water haze softens silhouettes in the distance.',
 'Coral controls|Enable Garden and Glow, then turn up Reef glow. Reef uses the habitat’s rhythm. Try Steady, Pulse or Wave at 25–200%. Click the percentage to reset speed.',
 'After dark|Choose Abyss and a late hour. Switch from Steady to Reef to see two pulses pass through the sea pens. Each habitat remembers rhythm and speed.'],
 ['Display','Spend pixels where they count','Render at|The scene starts here. Use the size buttons to pick a resolution or drag Render scale. Half the width and height means one quarter of the input pixels.',
 'Upscale to|Choose the output separately. Check the two dimensions in the status line to see what actually fit. Match window size follows the current surface.',
 'Try it|On a 1440p desktop try 1280 × 720 into 2560 × 1440. Compare coral edges and amber GPU time with native input.'],
 ['DLSS SR','Check the active path','Optional runtime|Quit the tank. Open Moonveil DLSS Setup from Start to review NVIDIA’s terms and download the optional runtime. Start Moonveil DX12 with a compatible GPU and driver.',
 'Read the status|With the provider loaded, enable DLSS Super Resolution. Active uses depth and motion vectors. Matching input and output can show DLAA. Inactive uses a raster fallback.',
 'What the photo shows|This capture deliberately uses the base installation without the runtime. The two-pass neural study elsewhere in the lab uses a separate experimental build.'],
 ['Pacing','Follow a frame to the glass','Base FPS cap|A fresh base frame includes the scene and simulation work. Compare its rolling 1% and 0.1% lows here with the output lows on Perf.',
 'Dynamic FG|On DX12 wallpaper, request a 60 FPS target and read the applied multiplier. At 30 base, 2× fills one intermediate image. At 20, 3× can fill two. The desktop path uses Moonveil’s own motion interpolation.',
 'Check the result|An estimate has a tilde. Give the output counter time to measure. Generated frames improve cadence but cannot redo a missed simulation update.'],
 ['Rays','Find the light under a fin','Ray tracing|DXR requires the DX12 route and compatible hardware. Check the status line for availability and ray time. Light and Ultra change several settings together.',
 'Shadows and occlusion|Soft shadows trace past swimming fish. Ambient occlusion darkens the seams where stones meet. Look just beneath a passing whale.',
 'Reflections and roughness|Reflections control how strongly the water mirrors the scene. More roughness spreads the reflected rays.',
 'Samples per effect|Compare one to four rays per effect. Watch the amber graph and keep the lowest count that gives stable detail.'],
 ['Perf','Protect the next frame','Full detail • Balanced • Eco|Full detail restores a 100% budget and disables the two adaptive switches. Balanced uses 70% and both switches. Eco uses 45% and limits wallpaper base cadence to 20.',
 'CPU and GPU|Read the newest values in ms at the top of each graph. The line below gives the scene dimensions, effective ray count and base cap.',
 'Adaptive controls|Set a soft budget from 40 to 100% in five-point steps. Allow ray samples, resolution or both to change. Enable Dynamic FG in DX12 wallpaper for automatic adjustments.',
 'Auto calibrate|Start a 60-sample pass in the reef you use most. Watch the effective settings settle. The bottom row follows output lows, including interpolated frames.'],
 ['Ocean +','Summon the night shift','Distant wreck|Follow the reef’s chosen side, move the wreck left or right, or turn it off. Haze can hide its silhouette.',
 'Wildlife visitors|Pick Roaming to rotate with the habitat. Try sea turtle, giant squid, octopus, hammerhead or whale shark for a closer look. Off stops these visits.',
 'Prehistoric encounters|Selecting the plesiosaur enables this switch. Turning it off sends that selection back to roaming. The megalodon follows memory rules independently.'],
 ['Creatures','Meet all 21 residents','Reef • Large • Visitors • Ambient|Choose a model, then open its information page or change its size and palette. Its size multiplies the global fish scale.',
 'Count and visibility|Auto follows global density. A requested count draws from eligible programs only. Hiding a species leaves its processes running. Look under Large if Captain Cache goes missing.',
 'Visitors|Visit weights change how often travelers arrive. Deep-sea life brings lanternfish and the cleaner wrasse.'],
 ['Camera','Keep the perfect passing shot','Normal • Dolly • Arc • Tripod|Frame with zoom, pan and tilt. Set travel speed for Dolly or Arc. Turn on thirds, then use Reset view to start over.',
 'Screen and Clean|Screen includes the live effects and overlays. Clean removes guides and labels and draws a native raster frame without temporal reconstruction or DXR.',
 'Clean 4K|Targets a 3840-pixel long edge within 8.3 megapixels. Save photo to Pictures or press F12 in a focused window. A large PNG can briefly interrupt presentation.'],
 ['Scenes','Remember a favorite dive','Seven live habitats|Select a preview to change reefs and keep your tuning. The miniatures share the fish and light, with a simpler rendering path.',
 'Three memories|Try a Moonveil night arc, a Pacific dawn dolly or a Ruins sunset tripod. Undo goes back. Save replaces the starter. A second click confirms an overwrite.',
 'What travels|Scene memories include time, lighting, camera, creatures, sound, labels and GPU tuning. Your programs and their positions remain live. Use Save / Load for individual tuning pages.',
 'Underwater sound|Turn sound on, adjust the level with minus and plus, then save the scene. Pausing the tank also quiets the water.']
];
let current=7;
function show(i){
 current=(i+pages.length)%pages.length;
 selected('stations',current);
 const [name,title,...text]=pages[current];
 $('panelPhoto').src=$('zoomDock').href='art/dock/'+String(current).padStart(2,'0')+'.webp';
 $('panelPhoto').alt='Moonveil 1.0.6 dock showing '+name+' in demo mode';
 $('routeDock').textContent='Full　/　'+(current>=3&&current<=6?'GPU　/　':'')+name+'　 ·　'+(current+1)+' of 12';
 $('titleDock').textContent=title;
 $('manualText').innerHTML=text.map(s=>s.split('|')).map(([a,b])=>'<p><b>'+a+'</b>'+b+'</p>').join('')
}
tabs('stations',pages.map(([name],i)=>i>=3&&i<=6?'GPU · '+name:name),show);
$('nextDock').onclick=()=>show(current+1);$('prevDock').onclick=()=>show(current-1);show(current);
})();
