// Moon jellies. One parametric mesh per instance, transparent back to front.
// 24 trailing filaments, four pleated oral arms, four horseshoe gonads,
// and a scalloped bell with bifurcating radial canals.
struct JellyOut {
    @builtin(position) clip: vec4<f32>,
    @location(0) @interpolate(perspective, centroid) data: vec4<f32>,
    @location(1) tint: vec3<f32>,
    @location(2) wp: vec3<f32>,
};
@vertex
fn vs_jelly(@builtin(vertex_index) vi: u32, @builtin(instance_index) id: u32) -> JellyOut {
    return jelly_at(vi,id,G.cam_pos.w);
}

// The same deformation drives both the color pass and the previous pose.
struct JellyMotion {
    @builtin(position) clip: vec4<f32>,
    @location(0) old:vec4<f32>,
    @location(1) weight:f32,
};
@vertex
fn vs_jelly_motion(@builtin(vertex_index) vi:u32,@builtin(instance_index) id:u32)->JellyMotion {
    let now=jelly_at(vi,id,G.cam_pos.w);
    let then=jelly_at(vi,id,G.jitter.w);
    let w=select(0.62,0.28,now.data.x>2.5);
    return JellyMotion(now.clip,G.previous*vec4<f32>(then.wp,1.0),w);
}
@fragment
fn fs_jelly_motion(i:JellyMotion)->@location(0) vec4<f32>{
    let last=(i.old.xy/i.old.w*vec2<f32>(0.5,-0.5)+0.5)*G.screen.xy;
    return vec4<f32>(last-i.clip.xy+G.jitter.xy,0.0,i.weight);
}
fn jelly_at(vi:u32,id:u32,t:f32)->JellyOut {
    var info = array<vec4<f32>,4>(
        vec4<f32>(-4.3, 2.6,-6.4,0.56), vec4<f32>(6.6,1.0,-2.6,0.81),
        vec4<f32>(-6.25,0.0,0.6,0.46), vec4<f32>(-4.4,1.28,3.1,1.04));
    let k = f32(id);
    let h = info[id];
    let phase = t*(1.55+0.14*k)+2.5*k;
    let pulse = pow(0.5+0.5*cos(phase),2.0);
    let sway = sin(t*0.21+3.1*k);
    let centre = h.xyz + vec3<f32>(1.05*sin(t*0.12+k*2.7),0.66*sway+0.14*sin(phase-0.7),0.41*sin(t*0.15+k));
    var corners = array<vec2<f32>,6>(vec2<f32>(0,0),vec2<f32>(1,0),vec2<f32>(1,1),
        vec2<f32>(0,0),vec2<f32>(1,1),vec2<f32>(0,1));
    let corner = corners[vi%6u];
    let cell = vi/6u;
    var p = vec3<f32>(0.0);
    var data = vec4<f32>(0.0);
    let radius = 0.982*(1.0-0.21*pulse);
    let lift = 0.71+0.17*pulse;
    if (cell < 24u*40u+4u*48u*6u) {
        let arm = cell >= 24u*40u;
        let index = select(cell,cell-24u*40u,arm);
        let cols = select(1u,6u,arm);
        let rows = select(40u,48u,arm);
        let strand = f32(index/(rows*cols));
        let s = (f32(index/cols%rows)+corner.y)/f32(rows);
        let w = 2.0*(f32(index%cols)+corner.x)/f32(cols)-1.0;
        let seed = hash11(strand+7.0+k);
        let a = strand*TAU/select(24.0,4.0,arm)+0.38;
        let l = select(1.62+1.72*seed,1.25+seed*0.76,arm);
        let trail = s*l;
        let bend = a+trail*0.82-0.18*t;
        let root = select(radius*(1.0+0.025*cos(16.0*a)),0.21,arm);
        let r = root*(1.0-0.62*s)+s*0.17*sin(bend*1.7+seed*3.0);
        let wave = t*1.23-5.0*trail+strand;
        p = vec3<f32>(r*cos(a),select(-0.029*lift+0.044*sin(16.0*a),0.25,arm)-trail,r*sin(a));
        p.x += s*(0.30*sin(t*0.8-trail*1.6+k)+0.16*sin(wave)+0.61*sway);
        p.z += s*0.16*cos(wave*0.81);
        p.y += 0.08*s*sin(phase-trail*2.2);
        if (arm) {
            let curl = wave*1.45+1.8*w;
            let width = 0.16*(1.0-0.8*s)*(0.87+0.23*cos(wave*2.8));
            p += width*w*vec3<f32>(cos(curl)+0.56,0.56*sin(curl*2.2),sin(curl));
            data = vec4<f32>(1.0,w,s,seed);
        } else {
            p.x += w*(0.006+0.005*seed)*(1.0-0.64*s);
            data = vec4<f32>(0.0,w,s,seed);
        }
    } else if (cell < 24u*40u+4u*48u*6u+4u*44u) {
        let local = cell-(24u*40u+4u*48u*6u);
        let a = f32(local/44u)*PI*0.5+0.4+0.07*t;
        let b = ((f32(local%44u)+corner.y)/44.0-0.5)*5.2;
        let w = 2.0*corner.x-1.0;
        let r = 0.144+0.041*w;
        let d = 0.265+r*cos(b);
        p = vec3<f32>(d*cos(a)-r*sin(b)*sin(a),lift*0.67-0.35*d*d,d*sin(a)+r*sin(b)*cos(a));
        data = vec4<f32>(2.0,w,b,0.0);
    } else {
        let local = cell-(24u*40u+4u*48u*6u+4u*44u);
        let a = TAU*(f32(local%112u)+corner.x)/112.0;
        let s = (f32(local/112u)+corner.y)/22.0;
        let theta = s*1.76;
        let r = sin(theta)*(1.0-0.21*pulse*s*s+0.025*cos(16.0*a)*s*s*s);
        p = vec3<f32>(r*cos(a),lift*(cos(theta)+0.16)+0.044*sin(16.0*a)*pow(s,5.0),r*sin(a));
        data = vec4<f32>(3.0,a,s,cos(a-1.45));
    }
    let tilt = 0.20*cos(t*0.33+k)+0.09;
    let pitch = 0.20+0.16*sin(t*0.29+k);
    p = vec3<f32>(p.x*cos(tilt)-p.y*sin(tilt),p.x*sin(tilt)+p.y*cos(tilt),p.z);
    p = vec3<f32>(p.x,p.y*cos(pitch)-p.z*sin(pitch),p.y*sin(pitch)+p.z*cos(pitch));
    var o:JellyOut;
    o.wp = centre+p*h.w*G.deep.y;
    o.clip = G.view_proj*vec4<f32>(o.wp,1.0);
    o.tint = mix(vec3<f32>(0.14,0.75,1.0),vec3<f32>(0.88,0.24,0.76),select(0.09,0.82,id==1u||id==2u));
    o.data = data;
    return o;
}

@fragment
fn fs_jelly(in:JellyOut) -> @location(0) vec4<f32> {
    let kind=in.data.x;
    let a=select(clamp(in.data.y,-1.0,1.0),clamp(in.data.y,0.0,TAU),kind>2.5);
    let s=select(saturate(in.data.z),in.data.z,kind>1.5 && kind<2.5);
    let t=G.cam_pos.w;
    let light=G.absorb.w;
    let ivory=vec3<f32>(0.84,0.97,1.0);
    var col=in.tint;
    var opacity=0.0;
    var emission=0.0;
    if (kind<0.5) {
        opacity=(0.35+0.47*in.data.w)*(1.0-s*s)*(1.0-0.54*abs(a));
        emission=0.52+0.48*pow(0.5+0.5*cos(s*50.0-2.0*t+in.data.w*7.0),6.0);
    } else if (kind<1.5) {
        let fold=0.5+0.5*cos(s*49.0+3.7*a-t*1.42);
        col=mix(in.tint,ivory,0.55*fold);
        opacity=(0.11+0.19*fold+0.23*pow(abs(a),3.0))*(1.0-s*s);
        emission=0.64;
    } else if (kind<2.5) {
        col=mix(in.tint,vec3<f32>(1.0,0.48,0.99),0.54);
        opacity=0.74*(1.0-a*a);
        emission=1.5;
    } else {
        let front=abs(in.data.w);
        let rim=pow(1.0-saturate(sin(s*1.76)*front+0.18*cos(s*1.76)),3.1);
        let scallop=pow(s,10.0);
        let axis=a+0.026*sin(s*10.0+3.0*a);
        let branch=0.16*smoothstep(0.41,0.94,s);
        let canal=pow(max(0.0,cos(16.0*(axis+branch))),46.0)+pow(max(0.0,cos(16.0*(axis-branch))),36.0);
        let vein=canal*smoothstep(0.13,0.48,s)*(1.0-0.7*scallop);
        let lip=smoothstep(0.92,1.0,s);
        let beads=pow(0.5+0.5*cos(64.0*a),5.0)*lip;
        let crown=pow(1.0-s,3.0);
        col=mix(in.tint,ivory,0.22+0.41*rim+0.32*lip);
        opacity=0.105+0.44*rim+0.15*vein+0.31*lip+0.17*crown;
        emission=0.21+0.42*rim+0.36*vein+0.62*lip+1.9*beads;
    }
    let alpha=saturate(opacity)*saturate(fog_transmittance(in.wp));
    return vec4<f32>(col*alpha*(0.27+light*clamp(emission,0.0,3.0)),alpha);
}
