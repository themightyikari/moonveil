// Ortam: arka plan suyu, kum taban, kayalar, bitkiler, su yüzeyi, kar taneleri.

struct FullOut {
    @builtin(position) pos: vec4<f32>,
    @location(0) uv: vec2<f32>,
};

@vertex
fn vs_fullscreen(@builtin(vertex_index) i: u32) -> FullOut {
    var o: FullOut;
    let p = vec2<f32>(f32((i << 1u) & 2u), f32(i & 2u));
    o.pos = vec4<f32>(p * 2.0 - vec2<f32>(1.0, 1.0), 1.0, 1.0);
    o.uv = vec2<f32>(p.x, 1.0 - p.y);
    return o;
}

fn view_dir(uv: vec2<f32>) -> vec3<f32> {
    let ndc = vec4<f32>(uv.x * 2.0 - 1.0, 1.0 - uv.y * 2.0, 1.0, 1.0);
    let wp = G.inv_view_proj * ndc;
    return normalize(wp.xyz / wp.w - G.cam_pos.xyz);
}

@fragment
fn fs_background(in: FullOut) -> @location(0) vec4<f32> {
    let dir = view_dir(in.uv);
    var c = water_radiance(dir);
    // Uzaktaki bulanık su kütlesine hafif bir doku.
    let n = textureSampleLevel(noise_tex, samp_repeat, in.uv * vec2<f32>(1.6, 0.9) + vec2<f32>(G.cam_pos.w * 0.004, 0.0), 0.0).r;
    c = c * (0.93 + 0.14 * n);
    return vec4<f32>(c, 1.0);
}

// --- Sabit sahne öğeleri -----------------------------------------------------

struct SIn {
    @location(0) pos: vec3<f32>,
    @location(1) nrm: vec3<f32>,
    @location(2) col: vec4<f32>,    // rgb = renk, a = malzeme (0 kum, 1 kaya, 2 bitki, 3 mercan)
    @location(3) sway: vec4<f32>,   // x = salınım ağırlığı, y = faz, z = hız
};

struct SOut {
    @builtin(position) clip: vec4<f32>,
    @location(0) wpos: vec3<f32>,
    @location(1) nrm: vec3<f32>,
    @location(2) col: vec4<f32>,
    @location(3) local: vec3<f32>,
    @location(4) edge: f32,
};

// Locality is encoded by a negative fourth motion component. The shared
// geometry stays resident across theme changes. Clip the inactive sets in
// every pass, including shadow and motion.
fn active_scenery(i: SIn) -> bool {
    if (i.sway.w <= -10.0) { return G.cam_right.w == -10.0 - i.sway.w; }
    if (i.col.a == 8.0) { return G.ocean.x != 3.0; }
    if (i.col.a == 11.0) { return G.deep.x > 0.5; }
    return true;
}

fn scenery_position(i: SIn, t: f32) -> vec3<f32> {
    let p = i.pos;
    let reef = G.cam_right.w;
    let mat = i.col.a;
    if (mat == 0.0) {
        // Raster depth must agree with the static seabed in the ray structure.
        // Pressure waves disturb the water and loose silt in shading only.
        return p;
    }
    if (mat == 8.0) {
        // The same hull in three berths, preserving the tilt of the keel.
        let port = select(1.0, -1.0, G.ocean.x == 1.0);
        if (G.ocean.x > 0.0) { return p + vec3<f32>(1.25 + 7.5 * port, -1.62, 12.0); }
        if (reef == 6.0 || reef == 1.0) { return p + vec3<f32>(-6.5, -1.53, 10.0); }
        if (reef == 4.0 || reef == 3.0) { return p + vec3<f32>(8.9, -1.55, 10.2); }
        return p;
    }
    if (mat == 11.0) {
        // Coherent shoals cross the water beyond the reef. Their wrap
        // points lie beyond the panorama even on wide monitors.
        let seed = i.sway.x;
        let group = i.sway.y;
        let side = select(1.0, -1.0, group > 0.5);
        let path = (fract(t * (0.013 + 0.002 * group) + 0.394 + 0.304 * group) - 0.5) * 116.;
        let wave = sin(0.65 * t + p.x * 0.41 + seed * 0.4);
        let flick = sin(5.8 * t + 19. * seed) * i.sway.z;
        return vec3<f32>(side * (p.x + path), p.y + 0.51 * wave + 0.15 * flick,
            p.z + 1.9 * sin(t * 0.29 + group) + 0.11 * flick);
    }
    if (i.sway.x == 0.0) { return p; }
    let w = i.sway.x;
    let a = sin(t * i.sway.z + i.sway.y + p.x * 0.35 - p.y * 0.5)
          + 0.5 * sin(t * i.sway.z * 1.9 + i.sway.y * 2.3 + p.z * 0.6);
    let b = cos(t * i.sway.z * 0.8 + i.sway.y * 1.7 + p.z * 0.4 - p.y * 0.4);
    return p + vec3<f32>((a * 0.45 + G.misc.y * 1.4) * w, -abs(a) * 0.1 * w, b * 0.3 * w);
}

const CULLED = vec4<f32>(2., 2., 2., 1.);
@vertex
fn vs_scenery(in: SIn) -> SOut {
    var o: SOut;
    if (!active_scenery(in)) { o.clip = CULLED; return o; }
    let wp = scenery_position(in, G.cam_pos.w);
    o.clip = G.view_proj * vec4<f32>(wp, 1.0);
    o.wpos = wp;
    o.nrm = in.nrm;
    o.col = in.col;
    o.local = in.pos;
    o.edge = max(0., in.sway.w);
    return o;
}

@vertex
fn vs_scenery_shadow(in: SIn) -> @builtin(position) vec4<f32> {
    if (!active_scenery(in) || in.col.a == 11.0) { return CULLED; }
    return G.light_vp * vec4<f32>(scenery_position(in, G.cam_pos.w), 1.0);
}

struct SceneMotion {
    @builtin(position) clip: vec4<f32>,
    @location(0) prev: vec4<f32>,
};
@vertex
fn vs_motion(i: SIn) -> SceneMotion {
    var o: SceneMotion;
    if (!active_scenery(i)) { o.clip = CULLED; return o; }
    let wp = scenery_position(i, G.cam_pos.w);
    o.clip = G.view_proj * vec4<f32>(wp, 1.);
    o.prev = o.clip;
    if (G.jitter.z > 0.) {
        let old = scenery_position(i, G.ocean.w);
        o.prev = G.previous * vec4<f32>(old, 1.);
    }
    return o;
}
@fragment
fn fs_motion(i: SceneMotion) -> @location(0) vec2<f32> {
    let last = (i.prev.xy / max(0.00001, i.prev.w) * vec2<f32>(0.5, -0.5) + 0.5) * G.screen.xy;
    return last - i.clip.xy + G.jitter.xy;
}
@group(0) @binding(6) var sediment: texture_2d<f32>;

// Light emitted by living tissue, before underwater absorption. Keep
// fluorescence visible in the shallows, even with the sun overhead.
struct ReefLight {
    body: vec3<f32>,
    tip: vec3<f32>,
    daylight: f32,
};

fn reef_light(reef: f32) -> ReefLight {
    if (reef == 0.) { return ReefLight(vec3<f32>(0.04,0.94,0.69), vec3<f32>(1.42,1.02,0.53), 0.57); }
    if (reef == 1.) { return ReefLight(vec3<f32>(1.65,0.075,0.012), vec3<f32>(2.04,0.74,0.087), 0.55); }
    if (reef == 2.) { return ReefLight(vec3<f32>(0.61,0.105,1.13), vec3<f32>(0.065,1.05,1.29), 0.91); }
    if (reef == 3.) { return ReefLight(vec3<f32>(0.018,0.15,1.05), vec3<f32>(0.035,1.16,1.10), 0.93); }
    if (reef == 4.) { return ReefLight(vec3<f32>(1.61,0.16,0.33), vec3<f32>(1.64,1.02,0.69), 0.47); }
    if (reef == 5.) { return ReefLight(vec3<f32>(0.43,0.88,0.088), vec3<f32>(1.60,0.83,0.14), 0.63); }
    return ReefLight(vec3<f32>(0.025,0.76,0.56), vec3<f32>(1.71,0.82,0.17), 0.61);
}

fn glow_level(daylight: f32) -> f32 {
    return G.coral.x * mix(daylight, 1., G.misc.x);
}

// Use the rest pose so markings follow the exact same vertices as the
// animation and velocity passes. Only the wave mode travels across colonies.
fn glow_rhythm(p: vec3<f32>, t: f32, signature: f32) -> f32 {
    if (G.coral.y == 1.) { return 0.84; }
    if (G.coral.y == 2.) { return 0.73 + 0.43 * sin(t * 1.10); }
    if (G.coral.y == 3.) {
        let front = dot(p, vec3<f32>(1.18, -1.55, 0.54)) - t * 1.85;
        return 0.32 + 1.05 * smoothstep(-0.46, 0.94, cos(front));
    }
    return signature;
}

// Materials 4/5 = plates/branches, 12 = vent growths, 14/15/16 =
// tentacles, tube lips and ridged mounds. edge follows mesh growth,
// not the screen-space silhouette. The tissue texture is mip-filtered.
fn tissue_glow(p: vec3<f32>, edge: f32, mat: f32, dye: vec3<f32>, fine: vec3<f32>) -> vec3<f32> {
    if (G.coral.x <= 0.) { return vec3<f32>(0.); }
    let reef = G.cam_right.w;
    let light = reef_light(reef);
    let t = G.cam_pos.w * G.coral.z;
    let phase = p.x * 0.81 + p.z * 1.42;
    let crown = smoothstep(0.22, 0.93, edge);
    let rim = smoothstep(0.67, 0.99, edge);
    let dots = smoothstep(0.55, 0.76, fine.b);
    let grain = 0.62 + 0.69 * fine.r;
    var hot = light.tip;
    var root = 0.;
    var tip = 0.;
    var beat = 0.;

    if (reef == 0.) {
        // Pearl tide. Cream polyp clusters in the mint mantle of each plate.
        root = 0.055 + 0.27 * crown + 0.22 * dots;
        tip = (0.22 + 0.82 * dots) * rim + 0.14 * crown;
        beat = 0.78 + 0.29 * cos(phase + t * 0.9 + 0.84 * sin(p.y * 2.4 - t));
    } else if (reef == 1.) {
        // Cinder rise. A red current rises up the fans to the hot cup rims.
        let plume = sin(phase + p.y * 3.43 - t * 1.72 + fine.g * 1.7);
        root = 0.14 + 0.38 * crown + 0.11 * grain;
        tip = select(crown * 0.53, rim * 0.84, mat == 15.) + 0.33 * dots * crown;
        beat = 0.53 + 0.81 * smoothstep(-0.16, 1., plume);
    } else if (reef == 2.) {
        // Opal veil. Violet folds open to cyan, rose-pigmented flowers to blush.
        let rose = smoothstep(-0.02, 0.37, dye.r - dye.b * 0.68);
        hot = mix(hot, vec3<f32>(1.48,0.46,1.17), rose);
        root = 0.12 + 0.38 * crown + 0.12 * dots;
        tip = select(0.64 * rim + 0.23 * crown, 0.86 * crown, mat == 14.);
        let fold = 2.8 * edge + sin(phase - 0.42 * t) + 0.57 * p.y;
        beat = 0.83 + 0.27 * sin(t * 0.92 - fold);
    } else if (reef == 3.) {
        // Twin pulse. Paired flashes run up the luminous ends of sea pens.
        let wave = fract(0.155 * t - p.y * 0.24 + phase * 0.17);
        let pair = min(abs(wave - 0.32), abs(wave - 0.54));
        root = 0.058 + 0.34 * crown;
        tip = 0.77 * rim + 0.21 * crown * dots;
        beat = 0.44 + 0.94 * (1. - smoothstep(0., 0.11, pair));
    } else if (reef == 4.) {
        // Sun lace. Sheer pink tables with scalloped, ivory growing margins.
        let lace = 1. - smoothstep(0.018, 0.13, abs(fine.g - 0.52));
        root = 0.072 + 0.31 * crown + 0.21 * lace;
        tip = select(0.53 * crown, rim * (0.32 + 0.58 * lace), mat == 4.);
        let swell = cos(t * 1.19 + phase - p.y);
        beat = 0.60 + 0.59 * smoothstep(0.12, 0.94, swell * sin(t * 0.78 + p.z * 3.));
    } else if (reef == 5.) {
        // Fireflies. Dispersed points of honey gold among green feather tips.
        root = 0.043 + 0.26 * crown;
        tip = 0.22 * crown + (0.29 + 1.12 * rim) * dots;
        beat = 0.39 + 1.01 * smoothstep(0.42, 1., sin(phase + 7.1 * fine.g + 1.45 * t));
    } else {
        // Gilded echo. Broken gold seams in jade cups and filigree fans.
        let seam = smoothstep(0.41, 0.68, fine.g);
        root = 0.08 + 0.32 * crown + 0.12 * (1. - seam);
        tip = rim * (0.23 + 0.57 * seam) + 0.21 * dots;
        beat = 0.54 + 0.64 * smoothstep(-0.4, 0.96, cos(phase * 1.24 + edge * 3.8 - t * 0.72));
    }
    let tissue = light.body * root * grain + hot * tip;
    return tissue * (glow_level(light.daylight) * glow_rhythm(p, t, beat));
}

@fragment
fn fs_scenery(in: SOut) -> @location(0) vec4<f32> {
    let n1 = textureSample(noise_tex, samp_repeat, in.local.xz * 0.045);
    let n2 = textureSample(noise_tex, samp_repeat, in.local.xz * 0.37 + vec2<f32>(0.3, 0.7));
    var n = normalize(in.nrm);
    let mat = round(in.col.a);
    var albedo = in.col.rgb;
    let wp = in.wpos;
    let lp = in.local;
    // Yapraklar ince şeritlerdir: bakılan yüz aydınlanır.
    if (mat > 1.5 && mat < 2.5 && dot(n, G.cam_pos.xyz - wp) < 0.0) {
        n = -n;
    }
    if (mat > 3.5 && dot(n, G.cam_pos.xyz - wp) < 0.0) { n = -n; }
    var sparkle = 0.0;
    var trans = 0.0;
    let reef = G.cam_right.w;
    let moonlit = reef == 2.;
    let abyss = reef == 3.;
    let basalt = mat == 9.;
    let temple = mat == 10.;
    let shingle = mat == 17.;
    let rock = mat == 1. || basalt || temple || shingle;
    let frond = mat == 13.;
    let coral = mat == 4. || mat == 5. || mat == 12. || (mat >= 14. && mat <= 16.);
    let tissue_uv = lp.xy * 1.3 + lp.zx * 0.9;
    var tissue = vec3<f32>(0.);
    let st = (lp.xz + vec2<f32>(16.,24.)) / 32.;
    // All UV projections below are affine. Share their position derivatives
    // across materials to avoid additional derivative operations per pixel.
    let dx = dpdx(lp);
    let dy = dpdy(lp);
    let footprint = abs(dx) + abs(dy);
    let dg = dx.xz / 32.;
    let dh = dy.xz / 32.;
    if (mat == 11.) {
        // Depth-tested silhouettes beyond the active swim lanes.
        let direction = normalize(wp - G.cam_pos.xyz);
        let scatter = water_radiance(direction);
        let silver = G.sun_col.rgb * (0.07 + 0.48 * G.sun_dir.w);
        let flank = saturate(dot(albedo, vec3<f32>(0.59,0.38,0.24)));
        let distant = 0.46 * scatter + silver * flank * 0.68;
        return vec4<f32>(distant, 1.0);
    }
    var shade = 1.;
    var wash = vec3<f32>(0.);
    if (mat < 0.5) {
        // Contact shadow UVs stay registered to shared objects. Mineral veins
        // and currents use different, oblique projections in every habitat.
        let edge = min(st,vec2<f32>(1.)-st);
        let inside = smoothstep(0.008,0.10,min(edge.x,edge.y));
        let bed = textureSampleGrad(sediment,samp_repeat,st,dg,dh);
        let footprint_m = length(footprint.xz);
        let near = 1. - smoothstep(0.035,0.29,footprint_m);
        let grains = 1. - smoothstep(0.018,0.124,footprint_m);
        let clear = 1. - smoothstep(9.,37.,-lp.z);
        let tilt = 0.4+0.82*reef;
        let along = vec2<f32>(cos(tilt),sin(tilt));
        let across = vec2<f32>(-along.y,along.x);
        let uv = vec2<f32>(dot(along,lp.xz),dot(across,lp.xz));
        let broad = textureSampleLevel(noise_tex,samp_repeat,uv*0.054+n1.ba*0.079,clamp(log2(max(0.001,footprint_m)*12.),0.,6.));
        let pore = textureSampleLevel(noise_tex,samp_repeat,uv*vec2<f32>(0.65,1.18)+n2.ba*0.049,clamp(log2(max(0.001,footprint_m)*140.),0.,7.));
        let fleck = smoothstep(0.60,0.84,pore.b)*grains;
        let lane = broad.r*0.57+n1.a*0.43;
        let drift = smoothstep(0.29,0.68,lane+0.17*(n2.r-0.5)*near);
        let s = lp.x;
        let z = lp.z;
        let rill = z*7.6+1.38*s+2.9*sin(s*0.83+z*0.61)+7.2*broad.a;
        let ripple = sin(rill)+0.22*sin(2.*rill-0.6);
        let bank = cos(rill)+0.44*cos(2.*rill-0.6);
        let ripple_mask = near*(0.2+0.8*drift);
        let chips = (pore.r-0.5)*grains;
        let gravel = (n2.b-0.5)*near;
        let stirred = wake_strength(wp);
        let ca = (bed.b-0.48)*inside;
        var relief = (bed.rg-vec2<f32>(0.5))*inside;
        var diffuse = 1.;
        var bounce = vec3<f32>(0.);
        var mineral_glow = vec3<f32>(0.);
        var glint = 1.;
        if reef==0. {
            // Warm shell sand with feathered tidal ripples.
            diffuse = 1.05 + 0.25*ripple*ripple_mask + 0.24*chips + 0.16*fleck;
            relief = relief*1.26 + vec2<f32>(0.07,0.37)*bank*ripple_mask;
            albedo *= mix(vec3<f32>(0.41,0.77,0.78),vec3<f32>(1.28,1.05,0.76),drift);
            bounce=vec3<f32>(0.10,0.088,0.06);
        } else if reef==1. {
            // Iron-rich cinders with a few hairline, oxidized lava seams.
            let ridge = abs(broad.g-0.52+0.23*(n1.r-0.5)+0.09*gravel);
            let fissure = (1.-smoothstep(0.005,0.028+0.095*footprint_m,ridge))*near;
            let hot = fissure*smoothstep(0.43,0.68,lane+0.11*gravel);
            albedo *= mix(vec3<f32>(0.40,0.66,0.78),vec3<f32>(1.52,0.86,0.58),drift);
            diffuse = 0.92+0.78*gravel+0.67*chips+fleck*0.48-0.51*fissure;
            relief=relief*1.34+(pore.rb-0.5)*grains*0.62;
            bounce=vec3<f32>(0.56,0.16,0.074);
            mineral_glow=vec3<f32>(0.83,0.087,0.005)*hot*0.78;
            glint=0.24;
        } else if moonlit {
            // Fine opalescent silt swept into branching blue-violet streams.
            let stream=abs(broad.r+0.30*(n1.b-0.5)+0.055*gravel-0.53);
            let lip=(1.-smoothstep(0.008,0.048,stream))*near;
            let opal=lip*(0.25+0.75*drift)+0.24*fleck;
            albedo*=mix(vec3<f32>(0.82,0.46,1.0),vec3<f32>(0.38,1.14,1.34),drift);
            diffuse=0.83+0.38*chips+0.32*lip+0.14*ripple*near;
            relief=relief*0.91+across*(broad.g-0.5)*0.6;
            bounce=mix(vec3<f32>(0.23,0.063,0.28),vec3<f32>(0.032,0.21,0.38),drift);
            mineral_glow=vec3<f32>(0.035,0.107,0.26)*opal*(0.28+0.94*pore.r);
        } else if abyss {
            // Cobalt mineral crust on charcoal silt, interrupted by vent deposits.
            let sulphide=smoothstep(0.57,0.72,broad.b+0.11*gravel);
            let salt=smoothstep(0.63,0.81,pore.a+0.14*n2.b)*grains;
            albedo=mix(albedo,vec3<f32>(0.044,0.142,0.22),sulphide*0.63);
            relief=relief*0.76+(pore.gb-0.5)*0.65*grains;
            diffuse=0.79+0.53*gravel+0.43*chips;
            bounce=vec3<f32>(0.20,0.58,1.27);
            mineral_glow=vec3<f32>(0.002,0.143,0.43)*salt*(0.06+sulphide);
            glint=0.17;
        } else if reef==4. {
            // Wide, gently scalloped banks of crushed rose coral.
            let fan = sin(z*3.6-s*1.3+broad.g*6.+1.8*sin(0.7*s+0.4*z));
            let fragments = smoothstep(0.45,0.71,n2.r+0.45*chips)*near;
            albedo*=mix(vec3<f32>(1.23,0.49,0.47),vec3<f32>(1.03,0.97,0.91),drift);
            albedo=mix(albedo,vec3<f32>(0.91,0.30,0.21),fragments*(1.-drift)*0.81);
            diffuse=0.92+0.17*fan*near+0.31*chips+0.27*fleck;
            relief=relief*1.10+vec2<f32>(0.13,-0.19)*fan*near;
            bounce=vec3<f32>(0.11,0.09,0.075);
        } else if reef==5. {
            // Olive mats separated by channels of ochre and dark shingle.
            let matting=smoothstep(0.35,0.65,broad.a+0.32*gravel+chips*0.27);
            let detritus=smoothstep(0.54,0.74,pore.g+0.16*gravel)*grains;
            albedo=mix(albedo,vec3<f32>(0.056,0.131,0.037),matting);
            albedo=mix(albedo,vec3<f32>(0.49,0.31,0.067),detritus*0.59);
            diffuse=0.93+0.86*gravel+0.46*chips;
            relief=relief*1.27+(pore.rg-0.5)*grains*0.54;
            bounce=vec3<f32>(0.29,0.25,0.064);
            glint=0.22;
        } else {
            // Chalky stone dust collecting between worn, verdigris-stained slabs.
            let patina=smoothstep(0.41,0.67,broad.g+0.27*gravel);
            let split=(1.-smoothstep(0.012,0.057,abs(n1.g-0.48+0.13*gravel)))*near;
            albedo=mix(albedo,vec3<f32>(0.084,0.203,0.142),patina*0.84);
            diffuse=1.06+0.48*chips+0.33*gravel-0.35*split;
            relief=relief*0.86+(n2.rg-0.5)*0.21*near;
            bounce=vec3<f32>(0.23,0.20,0.12);
            glint=0.59;
        }
        let eddy = (n2.rg-0.5)*stirred*0.30;
        n=normalize(n+vec3<f32>(relief.x+eddy.x,0.,relief.y+eddy.y)*mix(0.16,1.,clear));
        let lee = dot(n,normalize(vec3<f32>(0.52,0.51,-0.74)));
        shade=(1.-0.86*bed.a*inside)*(1.-0.81*in.edge*G.cam_up.w);
        albedo*=clamp((0.75+0.51*lee+ca*0.99)*diffuse,0.12,1.73);
        wash=bounce*(0.40+0.60*clear);
        sparkle=glint*fleck*(1.6+0.9*stirred);
        wash+=mineral_glow*clear*min(G.coral.x,1.4)/max(albedo,vec3<f32>(0.056));
    } else if (shingle) {
        // Mineral speckling and polished upper faces, fading to silt at depth.
        let exposed = saturate(n.y);
        let fine = textureSampleGrad(noise_tex,samp_repeat,lp.xz*1.41,dx.xz*1.41,dy.xz*1.41);
        let pits = (fine.r - 0.5) * (1. - smoothstep(0.01,0.14,length(footprint)));
        albedo *= (0.61+0.56*n2.r+0.74*pits);
        n = normalize(n+(n2.rgb-0.5)*0.18);
        wash = select(vec3<f32>(0.08,0.059,0.036),vec3<f32>(0.032,0.098,0.16),moonlit || abyss)*(0.32+0.68*exposed);
        sparkle = smoothstep(0.64,0.87,fine.g)*exposed*0.28;
    } else if (rock) {
        // Strata and small mineral inclusions in object space. The texture
        // footprint grows with distance to keep the fine seams from crawling.
        let uv = lp.xy + lp.zz * vec2<f32>(0.57,-0.83);
        let lod = max(0.,log2(max(0.01,length(footprint))*36.));
        let stone = textureSampleLevel(noise_tex,samp_repeat,uv*0.14,lod);
        let chips = textureSampleLevel(noise_tex,samp_repeat,uv*0.68+lp.xz*0.22,lod+2.0);
        let pit = abs(stone.r - 0.5+0.25*(chips.g-0.5));
        let seam = 1.-smoothstep(0.004,0.075,pit);
        let plane = lp.y*8.3+lp.x*1.17+lp.z*0.47+stone.a*3.4+chips.r;
        let band = sin(plane)*0.5+0.5;
        let shelf = smoothstep(0.26,0.82,n.y + (stone.g-0.5)*1.75);
        let relief = vec3<f32>(chips.g-0.5,stone.b-0.5, chips.b-0.5);
        n = normalize(n + 1.33*relief+vec3<f32>(0.,0.17*cos(plane),0.));
        let quarry = textureSampleLevel(noise_tex,samp_repeat,uv*2.7 + lp.zx*1.17,lod+3.);
        let cut = (0.26+stone.b*0.57+chips.r*0.63+0.22*band+0.74*quarry.b)*(1.-seam*0.48);
        n = normalize(n + (quarry.rgb-vec3<f32>(0.5))*0.75);
        let lichen = smoothstep(0.33,0.70,stone.g*0.71+chips.b*0.29);
        albedo *= cut * mix(vec3<f32>(0.81,0.95,1.23),vec3<f32>(1.1,1.47,1.22),shelf);
        albedo = mix(albedo,albedo * vec3<f32>(0.68,1.36,1.02),lichen*shelf);
        let face = saturate(dot(n,normalize(vec3<f32>(0.6,0.73,0.32))));
        let blue = mix(vec3<f32>(0.19,0.15,0.35),vec3<f32>(0.24,0.32,0.52),shelf);
        wash = blue * (0.11+0.63*face) * (0.55+0.89*lichen) * select(0.27,1.,moonlit);
        if (temple) {
            // Calcareous incrustations, sand-worn edges and copper patina.
            let weather = smoothstep(0.30,0.72,stone.r * 0.71 + chips.g * 0.29 + 0.062 * n.y);
            albedo = in.col.rgb * (0.64 + 0.56*chips.b + 0.29*quarry.r) * (1.-0.23*seam);
            albedo *= mix(vec3<f32>(0.94,0.85,0.79), vec3<f32>(0.18,0.70,0.66), weather);
            wash = vec3<f32>(0.18,0.19,0.14) * (0.68 + 0.42*face);
        }
        if (reef == 1.) {
            albedo *= vec3<f32>(0.74,0.39,0.31);
            wash += vec3<f32>(0.78,0.099,0.018) * seam * smoothstep(0.43,0.7,stone.g);
        }
        if (abyss) {
            albedo *= vec3<f32>(0.25, 0.31, 0.45);
            wash = vec3<f32>(0.024,0.36,0.93) * (0.14+0.37*shelf)*lichen;
        }
    } else if (mat < 2.5 || frond) {
        trans = 0.7;
        albedo = albedo * (0.8 + 0.4 * n2.r);
    } else if (coral) {
        let du = dx.xy * 1.3 + dx.zx * 0.9;
        let dv = dy.xy * 1.3 + dy.zx * 0.9;
        tissue = textureSampleGrad(noise_tex, samp_repeat, tissue_uv, du, dv).rgb;
        trans = select(0.27, 0.46, mat == 5. || mat == 14.);
        albedo *= 0.73 + 0.42 * tissue.r + 0.12 * in.edge;
    } else {
        trans = 0.3;
        let fine = textureSampleLevel(noise_tex, samp_repeat, tissue_uv, 0.0);
        albedo = albedo * (0.75 + 0.5 * fine.r);
    }
    let sun = sun_light(wp);
    let amb = ambient_light(n, wp);
    let ndl = dot(n, -G.sun_dir.xyz);
    var col = albedo * (sun * saturate(ndl) + amb);
    col = col + albedo * sun * saturate(-ndl) * trans;
    col = col + sun * sparkle * saturate(ndl) * 0.12;
    if (mat < 0.5 || rock) {
        // Balance the mineral tones in diffuse shade as the sun drops.
        let lagoon = reef == 0. || reef == 4. || reef == 5.;
        let sandTint = select(vec3<f32>(1.19,0.91,0.74),vec3<f32>(0.88,1.07,1.06),lagoon);
        let stoneTint = select(vec3<f32>(1.48,0.91,0.81),vec3<f32>(0.76,1.15,1.08),lagoon);
        let mineral = select(sandTint,stoneTint,mat>0.5);
        col *= select(mineral,vec3<f32>(1.),moonlit || abyss || temple);
        wash += select(vec3<f32>(0.),mineral*0.039*G.misc.x,!moonlit);
        col = (col + albedo*wash) * shade;
        // The deep shelf vanishes into suspended silt, not a bright tiled horizon.
        let shelf = smoothstep(6.,29.,-wp.z);
        col *= 1.0 - select(0.51,0.24,basalt || temple)*shelf;
        if (basalt) {
            let high = smoothstep(-5.4,5.1,wp.y);
            col += (0.045 + high*0.12) * G.water_top.rgb * (0.4 + n.y * 0.29);
            if (abyss) {
                // Cold shaft light catches the vent shoulders below the tips.
                let shaft = (0.34 + 0.66 * high) * (0.24 + 0.58 * saturate(0.52 + n.y) + 0.34 * n2.g);
                col += vec3<f32>(0.004, 0.027, 0.073) * shaft;
            }
        }
        if (abyss) { col *= 0.57; }
        if (reef == 4. && !rock) {col += albedo * vec3<f32>(0.066,0.023,0.018);}
        if (moonlit) {
            col += vec3<f32>(0.003,0.009,0.037)*shelf;
        }
    } else if (coral) {
        // Vent tubes reserve sway.w for locality, but the mesh pigment
        // already encodes a quadratic growth gradient from root to tip.
        var edge = in.edge;
        if (mat == 12.) { edge = sqrt(saturate(max(in.col.r, in.col.g))); }
        if (mat == 16.) { edge *= 1.65; }
        // Preserve the underlying pigment, soft tissue and ridge relief
        // independently of light emission, including with Glow turned off.
        let fill = mix(0.154, 0.055, G.misc.x) * select(1., 0.62, abyss);
        col *= 0.77 + 0.19 * saturate(n.y);
        col += albedo * fill * (0.81 + 0.48 * edge);
        let falloff = select(1., 0.45, mat == 12. && abyss);
        col += tissue_glow(lp, edge, mat, in.col.rgb, tissue) * falloff;
    } else if (frond) {
        let blade = smoothstep(-5.,4.,wp.y);
        let wick = clamp(0.48+0.69*n2.g,0.23,1.39);
        let transmittance = abs(dot(n,normalize(wp-G.cam_pos.xyz)));
        let rim = pow(1.-saturate(transmittance),2.3);
        col = col * vec3<f32>(0.70,0.87,0.55) * wick + albedo*(0.11+0.22*blade+0.46*rim)*wick;
        col *= 0.54+0.46*blade;
    } else if (mat > 7.5) {
        // Kelp patina on upward facing wood and muted blue light in the hold.
        let verdigris = smoothstep(0.27,0.79,n2.b+0.25*n.y);
        let hull = mix(albedo,vec3<f32>(0.044,0.2,0.17),verdigris*0.78);
        col = 0.27*col + hull*(0.052 + 0.14*saturate(n.y)) + vec3<f32>(0.001,0.002,0.005);
    } else if (mat > 5.5) {
        let glaze = smoothstep(0.22,0.8,n2.b)*0.6+0.5;
        col += albedo * select(vec3<f32>(0.14,0.16,0.23),vec3<f32>(0.34,0.28,0.28),mat<6.5) * glaze * (0.68+0.32*n.y);
    } else if (mat == 3.) {
        // Anemone bases and starfish share this material with each other.
        col += albedo * mix(0.16, 0.035, G.misc.x);
    }
    col = apply_fog(col, wp);
    if (mat < 0.5 || rock) {
        let haze = smoothstep(29.,63.,-wp.z);
        col = mix(col, water_radiance(normalize(wp-G.cam_pos.xyz)),haze);
    }
    return vec4<f32>(col, 1.0);
}

// --- Su yüzeyi (alttan bakış) ---------------------------------------------------

struct WOut {
    @builtin(position) clip: vec4<f32>,
    @location(0) wpos: vec3<f32>,
};

@vertex
fn vs_surface(@location(0) pos: vec3<f32>) -> WOut {
    var o: WOut;
    o.clip = G.view_proj * vec4<f32>(pos, 1.0);
    o.wpos = pos;
    return o;
}

@fragment
fn fs_surface(in: WOut) -> @location(0) vec4<f32> {
    let wp = in.wpos;
    let t = G.cam_pos.w;
    let a = textureSampleLevel(noise_tex, samp_repeat, wp.xz * 0.031 + vec2<f32>(t * 0.012, t * 0.007), 0.0).rg;
    let b = textureSampleLevel(noise_tex, samp_repeat, wp.xz * 0.083 - vec2<f32>(t * 0.019, -t * 0.012), 0.0).gb;
    let chop = textureSampleLevel(noise_tex, samp_repeat, wp.xz * vec2<f32>(0.046,0.16)
                            + vec2<f32>(t * 0.013, -t * 0.024), 1.55).ba;
    let slope = (a - 0.5) * 1.27 + (b - 0.5) * 0.68 + (chop - 0.5) * vec2<f32>(0.19,0.56);
    let n = normalize(vec3<f32>(slope.x, -1.0, slope.y));
    let v = normalize(wp - G.cam_pos.xyz);
    let cosi = saturate(dot(-v, n));
    // Kritik açının ötesinde yüzey ayna gibidir (tam iç yansıma); içinde gökyüzü görünür.
    let refracted = refract(v, n, 1.333);
    let horizon = smoothstep(-0.4, 0.65, refracted.y);
    let tir = 1.0 - smoothstep(0.59, 0.73, cosi);
    let below = water_radiance(reflect(v, n)) * 1.15;
    let day = 1.0 - G.misc.x;
    let sun_up = pow(saturate(dot(refracted, -G.sun_dir.xyz)), 54.0);
    let sky = (mix(vec3<f32>(0.3, 0.6, 0.85), vec3<f32>(0.8, 0.93, 1.0), horizon) * (0.15 + 2.2 * day) + G.sun_col.rgb * sun_up * 6.0) * G.sun_dir.w * 0.5;
    let crest = smoothstep(0.36,0.83,cosi)*smoothstep(0.32,0.85,chop.x);
    var col = mix(sky, below, tir) + G.water_top.rgb * crest * 0.72;
    // Dalga tepelerinde ışık sızıntısı.
    col = col + G.sun_col.rgb * G.sun_dir.w * pow(saturate(1.0 - abs(cosi - 0.66) * 9.0), 3.0) * 0.2;
    col = apply_fog(col, wp);
    if (G.cam_right.w == 3.) { col = water_radiance(v) * (0.89 + 0.23*a.g); }
    return vec4<f32>(col, 1.0);
}

// --- Deniz karı: suda asılı ince parçacıklar ---------------------------------------

struct POut {
    @builtin(position) clip: vec4<f32>,
    @location(0) uv: vec2<f32>,
    @location(1) wpos: vec3<f32>,
    @location(2) bright: f32,
};

@vertex
fn vs_snow(@builtin(vertex_index) vi: u32, @location(0) seed: vec4<f32>) -> POut {
    let t = G.cam_pos.w;
    var corners = array<vec2<f32>, 6>(
        vec2<f32>(-1.0, -1.0), vec2<f32>(1.0, -1.0), vec2<f32>(1.0, 1.0),
        vec2<f32>(-1.0, -1.0), vec2<f32>(1.0, 1.0), vec2<f32>(-1.0, 1.0));
    let c = corners[vi];
    let box = vec3<f32>(52.0, G.amb_up.w - G.amb_dn.w + 1.0, 34.0);
    let origin = vec3<f32>(-26.0, G.amb_dn.w, -22.0);
    var p = seed.xyz;
    // Akıntıyla sürüklenme işlemci tarafında toplanır (water_deep.w): akıntı değişince
    // parçacıklar sıçramaz, yalnızca hızlanır ya da yavaşlar.
    p.x = fract(p.x + G.water_deep.w * (0.5 + seed.w));
    p.y = fract(p.y - t * 0.003 * (0.4 + seed.w));
    p.z = fract(p.z + 0.01 * sin(t * 0.2 + seed.y * 30.0));
    let wob = vec3<f32>(sin(t * 0.5 + seed.z * 50.0), cos(t * 0.4 + seed.x * 50.0), sin(t * 0.3 + seed.y * 50.0)) * 0.18;
    var wp = origin + p * box + wob;
    var strength = 0.;
    if (abs(G.wake.w) > 0.01 && seed.w < 0.16) {
        let age = fract(seed.x + t * 0.27);
        let trail = (age * 1.32 + 0.12) * G.wake.w;
        let sample = vec3<f32>(G.wake.x - trail,
                          G.amb_dn.w + 0.12 + 2.2 * seed.y * sin(age * PI),
                          G.wake.z + (seed.z - 0.5) * (0.37 + 0.28*age) * abs(G.wake.w));
        let lift = 1. - smoothstep(0.19, 1.13, (G.wake.y - G.amb_dn.w) / abs(G.wake.w));
        if (lift > 0.10) {
            wp = sample + 0.9*wob;
            strength = lift * sin(PI * age);
        }
    }
    let size = mix(0.012, 0.05 + 0.033 * glow_level(reef_light(G.cam_right.w).daylight), seed.w * seed.w);
    let pos = wp + (G.cam_right.xyz * c.x + G.cam_up.xyz * c.y) * size;
    var o: POut;
    o.clip = G.view_proj * vec4<f32>(pos, 1.0);
    o.uv = c;
    o.wpos = wp;
    o.bright = 0.35 + 0.65 * fract(seed.w * 7.31);
    if (strength > 0.) { o.bright = -strength; }
    return o;
}

@fragment
fn fs_snow(in: POut) -> @location(0) vec4<f32> {
    let r = length(in.uv);
    let a = 1.0 - smoothstep(0.0, 1.0, r);
    if (in.bright < 0.) {
        let dust = G.amb_up.rgb * 0.38 + vec3<f32>(0.17,0.12,0.095);
        return vec4<f32>(dust * a * -in.bright * fog_transmittance(in.wpos), 0.);
    }
    let lit = sun_light(in.wpos) * 0.6 + ambient_light(vec3<f32>(0.0, 1.0, 0.0), in.wpos) * 0.5;
    // Plankton share local pigments and lighting controls. A passing
    // giant's suspended sediment (above) never emits its own light.
    let reef = G.cam_right.w;
    let light = reef_light(reef);
    let t = G.cam_pos.w * G.coral.z;
    let blink = 0.46 + 0.42 * sin(t * (0.93 + reef * 0.074) + in.bright * 40.);
    let tint = mix(light.body, light.tip, smoothstep(0.41, 0.95, in.bright));
    let glow = tint * glow_level(light.daylight) * glow_rhythm(in.wpos, t, blink);
    let col = (lit * vec3<f32>(0.85, 0.95, 1.0) * 0.55 + glow) * a * a * in.bright * fog_transmittance(in.wpos);
    return vec4<f32>(col, 0.0);
}
