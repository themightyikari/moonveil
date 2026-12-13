const films=[
 ["trailer","A living desktop",28,"An orca rises above violet coral. A blacktip passes through a shaft of light. A squid, whale shark and megalodon cross the frame before the title card.",[[0,"Orca"],[5,"Blacktip"],[9,"Squid"],[13,"Reefs"],[17,"Whale shark"],[21,"Megalodon"]]],
 ["tides","Seven lights",27,"A giant squid contracts its mantle. Seven short lighting studies follow, one per reef. Each shot holds for three seconds.",[[0,"Squid"],...[1,2,0,3,5,4,6].map((k,i)=>[6+3*i,reefs[k][0]])]],
 ["visitors","Passing through",30,"Six visitors cross the tank in turn. Watch the turtle steer with the rear flippers, the octopus shift color and the whale shark lower its jaw.",["Turtle","Squid","Octopus","Hammerhead","Whale shark","Plesiosaur"].map((n,i)=>[i*5,n])],
 ["giants","The heavyweights",16,"A white patch and vertical fluke stroke identify the orca. Halfway through, a giant shark takes its place with a lateral tail sweep.",[[0,"Orca"],[8,"Megalodon"]]],
 ["sharks","Under the snout",14,"A side view follows the blacktip and the heavier megalodon. Watch the different proportions of the muzzle and the narrow base of each tail.",[[0,"Blacktip"],[7,"Megalodon"]]],
 ["feeding","The last inch",30,"Stacked views compare earlier and revised animation. Bream, clownfish, tang and grouper give way to a wider view of the moving school.",[[0,"Bream"],[5,"Clownfish"],[10,"Tang"],[15,"Grouper"],[20,"School"]]],
 ["ambient","Night watch",60,"One continuous minute in Moonveil. Jellyfish drift above the garden and visitors move behind the school. This film repeats until you close it.",[[0,"Start"],[30,"Halfway"],[48,"Late visitors"]]]
];
const video=$('player'), theatre=$('theatre');
function play(){video.play().catch(()=>{if(theatre.open&&video.error)$('description').textContent='Playback unavailable. Save the MP4 to watch it locally.'})}
function screenFilm(i,start=0,speed=1){
 const [file,name,,desc,chapters]=films[i];
 $('title').textContent=name;$('description').textContent=desc;
 video.poster='art/'+(i?file+'.webp':'social.jpg');
 $('save').href=video.src='films/'+file+'.mp4';
 video.loop=file==='ambient';video.currentTime=start;
 video.defaultPlaybackRate=video.playbackRate=speed;$('rate').value=String(speed);
 $('chapters').replaceChildren();
 tabs('chapters',chapters.map(([sec,n])=>'0:'+pad(sec)+'　'+n),k=>{video.currentTime=chapters[k][0];play()});
 theatre.showModal();play()
}
$('trailer').onclick=()=>screenFilm(0);
$('rate').onchange=()=>video.playbackRate=Number($('rate').value);
$('exit').onclick=()=>theatre.close();
theatre.onclose=()=>{video.pause();video.removeAttribute('src');video.load()};
$('full').onclick=()=>{if(video.requestFullscreen)video.requestFullscreen().catch(()=>{});else video.webkitEnterFullscreen?.()};
films.forEach(([file,title,duration],i)=>{
 const card=document.createElement('button');card.type='button';card.dataset.screen=i;
 card.innerHTML='<img loading="lazy" alt="" src="art/'+(i?file+'.webp':'social.jpg')+'"><span>▶　'+title+'</span><small>'+Math.floor(duration/60)+':'+pad(duration%60)+'</small>';
 const poster=card.querySelector('img');
 const clip=document.createElement('video');
 clip.muted=true;clip.loop=true;clip.playsInline=true;clip.preload='none';
 clip.dataset.loop='clip-'+file;clip.poster=poster.src;clip.setAttribute('aria-hidden','true');poster.replaceWith(clip);
 $('films').append(card)
});
for(const btn of document.querySelectorAll('[data-screen]'))btn.onclick=()=>screenFilm(+btn.dataset.screen,+btn.dataset.start||0,+btn.dataset.speed||1);
