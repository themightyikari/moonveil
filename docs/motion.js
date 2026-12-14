// Load only visible clips. Keep the poster when the visitor prefers stillness.
const calm=matchMedia('(prefers-reduced-motion: reduce)');
let moving=!calm.matches&&!navigator.connection?.saveData;
const live=new Set();
const sight=new IntersectionObserver(entries=>{
 for(const {target,isIntersecting} of entries){
  if(isIntersecting&&target.isConnected) live.add(target);
  else {live.delete(target);target.pause()}
 }
 syncMotion()
},{threshold:0.02});
function syncMotion(){
 document.documentElement.classList.toggle('still',!moving);
 $('motionControl').textContent=moving?'Ⅱ　Pause motion':'▶　Play motion';
 $('motionControl').setAttribute('aria-pressed',String(moving));
 for(const v of live){
  if(!v.isConnected){v.pause();sight.unobserve(v);live.delete(v);continue}
  if(!moving||document.hidden||theatre.open||v.hidden||v.dataset.paused){v.pause();continue}
  if(!v.getAttribute('src'))v.src=v.dataset.preview || 'art/motion/'+v.dataset.loop+'.mp4';
  v.muted=true;v.play().catch(()=>{})
 }
}
function watchLoops(){
 document.querySelectorAll('video[data-loop]:not([data-watched])').forEach(v=>{
  v.dataset.watched='1';
  if(v.dataset.loop.startsWith('cast-'))v.poster='art/motion/'+v.dataset.loop+'.jpg';
  v.addEventListener('loadeddata',()=>{v.dataset.ready='1'});v.addEventListener('emptied',()=>{delete v.dataset.ready});sight.observe(v)
 });
 syncMotion();
}
$('motionControl').onclick=()=>{moving=!moving;syncMotion()};
calm.onchange=e=>{moving=!e.matches;syncMotion()};
document.addEventListener('visibilitychange',syncMotion);
new MutationObserver(syncMotion).observe(theatre,{attributes:true,attributeFilter:['open']});
watchLoops();
