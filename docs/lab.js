let mode=0,zoom=false;
const focus=[[40,49],[65,54],[45,49],[50,64],[63,49],[63,49],[57,54]];
reefs.forEach(([name])=>$('location').add(new Option(name,name)));$('location').value='Pacific';
function updateLab(){
 const name=$('location').value,id=key(name);
 const config=[
 [id+'-before',id+'-after','Earlier floor','1.0.4','Both captures have DXR enabled. Change the reef to compare its silhouette, gravel, contact shadows and sediment.'],
 ['rays-off','rays-ultra','DXR off','DXR Ultra','Archival lighting test. Look around the stones and coral bases. These captures predate the new terrain.'],
 ['upscale','native','720p → 1440p','Native 1440p','Matched native-renderer demo, fixed at 11:00 in Pacific. The half-resolution image uses the native display scaler. This pair isolates raster resolution without the optional neural provider.']
 ][mode];
 $('location').parentElement.hidden=mode!==0;
 selected('modes',mode);
 const wipe=$('wipe').parentElement;
 const [x,y]=mode===0?focus[$('location').selectedIndex]:[48,65];
 for(const [i,el] of [$('left'),$('right')].entries()){
  el.src='art/'+config[i]+'.webp';el.alt=config[i+2];el.style.objectPosition=x+'% '+y+'%';
  el.style.objectFit=zoom?'none':'cover'
 }
 wipe.classList.toggle('zoom',zoom);
 $('zoom').textContent=zoom?'Return to full frame −':'Inspect detail ＋';
 $('a').textContent=config[2];$('b').textContent=config[3];$('context').textContent=config[4]
}
$('wipe').oninput=()=>$('wipe').parentElement.style.setProperty('--x',$('wipe').value+'%');
tabs('modes',['Reef floors','Ray tracing','Render scale'],i=>{mode=i;zoom=false;updateLab()});
$('location').onchange=updateLab;
$('zoom').onclick=()=>{zoom=!zoom;updateLab()};
updateLab();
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
