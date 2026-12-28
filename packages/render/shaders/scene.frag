in vec3 world, faceNormal, albedo;
flat in float kind;
uniform mat4 lightVP, midVP, farVP;
uniform highp sampler2DShadow midMap, farMap;
uniform highp samplerCube environment;
uniform vec3 focus;
uniform float time;
uniform highp sampler2DShadow shadowMap;

float shadow(highp sampler2DShadow mapDepth, mat4 vp, float cosine, float scale) {
    vec3 p = (vp * vec4(world,1.0)).xyz * .5 + .5;
    if (any(lessThan(p,vec3(0))) || any(greaterThanEqual(p,vec3(1)))) return 1.0;
    vec2 texel = 1.0 / vec2(textureSize(mapDepth,0));
    float slope = sqrt(max(0.0,1.0-cosine*cosine)) / max(.15,cosine);
    float bias = scale*(.000012 + .000083*slope);
    float lit = 0.0;
    // Each tap interpolates four comparisons, not four unrelated depths.
    for (int i=-1; i<=1; ++i) {
        for (int j=-1; j<=1; ++j) {
            vec2 uv = p.xy + vec2(i,j)*texel*1.25;
            lit += textureLod(mapDepth,vec3(uv,p.z-bias),0.0);
        }
    }
    return lit/9.0;
}

float visibility(float cosine) {
    if (cosine <= 0.0) return 0.0;
    float d = distance(world,focus);
    if (d >= 300.0) return 1.0;
    float a = 1.0, b = 1.0, c = 1.0;
    if (d < 11.9) a = shadow(shadowMap,lightVP,cosine,.30);
    if (d > 9.5 && d < 59.5) b = shadow(midMap,midVP,cosine,1.5);
    if (d > 49.0) c = shadow(farMap,farVP,cosine,7.5);
    float nearLit = mix(a,b,smoothstep(9.5,11.9,d));
    float sunLit = mix(nearLit,c,smoothstep(49.0,59.5,d));
    return mix(sunLit,1.0,smoothstep(270.0,300.0,d));
}

vec3 probe(vec3 r, float rough) {
    float maxLod = log2(float(textureSize(environment,0).x));
    vec4 captured = textureLod(environment,r,rough*maxLod);
    // Filtering across a face still waiting for capture premultiplies by coverage.
    vec3 c = captured.rgb/max(captured.a,.0001);
    if (encodedProbe) c = (exp2(9.0*c)-1.0)/8.0;
    return captured.a >= 1.0 ? c : mix(sky(r),c,captured.a);
}

in vec3 localPos;
uniform int carCount;
uniform vec3 centers[8];
uniform vec2 axes[8];

// What a building window mirrors. The live reflection map is drawn from the
// car, so on walls it swims and breaks into blocks as you drive. Windows mirror
// the sky and a soft row of buildings instead, which stay put.
vec3 skyline(vec3 r) {
    vec2 heading = r.xz/max(length(r.xz),.001);
    float roofline = .12+.34*valueNoise(heading*5.0);
    vec3 across = mix(vec3(.10,.11,.13),vec3(.34,.33,.34),smoothstep(-.1,roofline,r.y));
    return mix(across,sky(r),smoothstep(roofline-.05,roofline+.09,r.y));
}

bool onVehicle() {
    for (int i=0; i<carCount; ++i)
        if (distance(world.xz,centers[i].xz)<2.6 && world.y<centers[i].y+1.8) return true;
    return false;
}

// Ray from the pane to the first side, ceiling, floor or back of a virtual room.
vec3 interior(vec2 p, vec2 halfSize, vec3 view, float seed, bool shop) {
    vec2 travel = (halfSize-sign(view.xy)*p)/max(abs(view.xy),vec2(.0001));
    float back = (2.4+seed*2.0)/max(.001,view.z);
    float t = min(back,min(travel.x,travel.y));
    vec2 hit = p+view.xy*t;
    float depth = t*view.z;
    bool side = travel.x < min(back,travel.y);
    bool horizontal = travel.y < min(back,travel.x);
    float u = side ? depth : hit.x;
    float light = shop ? .22+.55*seed : (seed>.84 ? 1.5 : .026+.055*seed);
    vec3 tint = shop || seed>.84 ? vec3(1.0,.53,.21) : vec3(.42,.62,.86);
    float shade = side ? .42 : .75;
    if (horizontal) {
        shade = hit.y>0.0 ? .45 : .19;
        if (hit.y>0.0 && abs(hit.x)<.58 && abs(depth-1.35)<.16) shade = 4.0;
    } else {
        // Bays, recessed skirting and rows of display shelves.
        shade *= .52+.48*smoothstep(.02,.13,abs(fract(u*.85+seed)-.5));
        shade *= .28+.72*smoothstep(-.86,-.74,hit.y);
        if (shop && hit.y<.48) {
            // Shelves with stock that changes softly along them. Hard random
            // squares here looked like broken pixels when driving past.
            float shelf = hit.y*2.6;
            shade *= .55+.45*smoothstep(.02,.22,fract(shelf));
            shade *= .7+.6*valueNoise(vec2(u*1.3+seed*9.0,floor(shelf)*3.1));
        }
    }
    return tint*light*shade;
}

vec3 facade(vec3 wall, vec3 n, vec3 ray, vec3 reflected, float aa, bool shop) {
    vec2 tangent = normalize(vec2(n.z,-n.x));
    vec2 uv = vec2(dot(world.xz,tangent),world.y);
    vec2 grid = shop ? vec2(uv.x/3.6,.5) : uv/vec2(2.2,3.2);
    vec2 p = shop ? vec2((fract(grid.x)-.5)*3.6,uv.y-1.5) : (fract(grid)-.5)*vec2(2.2,3.2);
    vec2 size = shop ? vec2(1.79,1.26) : vec2(.7,.98);
    vec2 d = abs(p)-size;
    float edge = max(d.x,d.y);
    float frame = 1.0-smoothstep(.065-aa,.065+aa,edge);
    float bar = shop ? abs(p.y-.78) : abs(p.x);
    float pane = 1.0-smoothstep(-aa,aa,max(edge,.027-bar));
    float seed = hash(floor(grid)+floor(dot(world.xz,n.xz)));
    vec3 view = vec3(dot(ray.xz,tangent),ray.y,max(.001,-dot(ray,n)));
    vec3 room = interior(p,size,view,seed,shop);
    float reveal = smoothstep(-.025,.13,-edge);
    float sheen = .075+.09*seed+.48*pow(1.0-clamp(view.z,0.0,1.0),4.0);
    vec3 glass = mix(room*(.28+.72*reveal),skyline(reflected),sheen);
    vec3 trim = wall*(p.y<0.0 && d.y>d.x ? .58 : .12);
    return mix(mix(wall,trim,frame),glass,pane);
}

float groundAO() {
    vec2 street = abs(world.xz);
    float across = min(street.x,street.y);
    float along = max(street.x,street.y);
    float curb = length(vec2(across-8.0,max(8.0-along,0.0)));
    float ao = .38+.62*smoothstep(0.0,.43,curb);
    ao *= 1.0-.34*smoothstep(10.8,13.4,across);
    for (int i=0; i<carCount; ++i) {
        vec2 delta = world.xz-centers[i].xz;
        if (dot(delta,delta)>16.0 || world.y>centers[i].y+.25) continue;
        vec2 carRight = axes[i];
        float axisLength = length(carRight);
        if (axisLength<.1) continue;
        vec2 q = abs(vec2(dot(delta,carRight),dot(delta,vec2(-carRight.y,carRight.x))))/axisLength;
        float lift = max(0.0,centers[i].y-world.y-.12);
        float dist = length(max(q-vec2(.56,1.65),vec2(0.0)));
        float body = 1.0-smoothstep(.0,.83+lift,dist);
        vec2 contact = (q-vec2(.83,1.32))/vec2(.28,.39);
        float tire = (1.0-smoothstep(.32,1.0,length(contact)))*(1.0-smoothstep(.0,.28,lift));
        ao *= (1.0-.73*body/(1.0+lift*3.0))*(1.0-.77*tire);
    }
    return max(.085,ao);
}

// GGX distribution, correlated Smith visibility and Schlick Fresnel.
vec3 brdf(vec3 base, vec3 n, vec3 v, float rough, float metal) {
    float nl = max(dot(n,sun),0.0);
    if (nl <= 0.0) return vec3(0);
    vec3 h = normalize(v+sun);
    float nv = max(dot(n,v),.001);
    float nh = clamp(dot(n,h),0.0,1.0);
    float a2 = rough*rough*rough*rough;
    float denom = nh*nh*(a2-1.0)+1.0;
    float distribution = a2/(denom*denom);
    float smith = .5/(nl*sqrt(nv*nv*(1.0-a2)+a2)+nv*sqrt(nl*nl*(1.0-a2)+a2));
    vec3 f0 = mix(vec3(.04),base,metal);
    vec3 f = f0+(1.0-f0)*pow(1.0-clamp(dot(v,h),0.0,1.0),5.0);
    // Incident sunlight is supplied in units of irradiance / pi.
    return nl*((1.0-f)*(1.0-metal)*base+distribution*smith*f);
}

// Fade subpixel noise to its mean before applying material thresholds.
float grain(vec2 p, float frequency, float aa) {
    return (valueNoise(p*frequency)-.5)*(1.0-smoothstep(.14,.52,aa*frequency));
}

float joint(vec2 p, float width, float aa) {
    vec2 d = abs(fract(p+.5)-.5);
    return (1.0-smoothstep(width-aa,width+aa,min(d.x,d.y)))
        * min(1.0,width/aa)*(1.0-smoothstep(.12,.5,aa));
}

void main() {
    vec3 n = normalize(faceNormal);
    vec3 ray = normalize(world-eye);
    float aa = max(.002,length(fwidth(world))*.45);
    float detail = 1.0-smoothstep(.08,.5,aa);
    vec3 base = albedo;
    int id = int(kind+.5);
    float wet = 0.0;
    if (id == 1) {
        vec2 uv = world.xz;
        float patches = .5+grain(uv,.34,aa)+.31*grain(uv,1.95,aa);
        vec2 stone = mat2(.8,.6,-.6,.8)*uv;
        float grit = grain(stone,25.0,aa);
        float aggregate = grain(uv,7.5,aa);
        float lane = min(abs(uv.x),abs(uv.y));
        float track = abs(abs(mod(lane,3.7)-1.85)-.83);
        float wear = (1.0-smoothstep(.07,.39+aa,track))*detail;
        float moisture = patches+.12*aggregate-.09*wear;
        // Puddles are an accent, not the whole street.
        float damp = smoothstep(.78,1.0,moisture);
        wet = smoothstep(.96,1.065,moisture)*detail;

        vec2 cell = uv/4.0;
        vec2 box = abs(fract(cell)-.5)-vec2(.27,.15);
        float repair = step(.76,hash(floor(cell)))*detail*
            (1.0-smoothstep(-aa,aa,max(box.x,box.y)*4.0+.065*aggregate));
        float seam = abs(grain(uv,.87,aa)+.14*grain(uv,5.0,aa));
        float crack = (1.0-smoothstep(.004,.012+aa,seam))*min(1.0,.012/aa)
            *smoothstep(.4,.65,patches)*(1.0-repair)*detail;
        base = mix(base,vec3(dot(base,vec3(.2126,.7152,.0722))),.52);
        base *= .69*(.92+.16*patches+.88*grit+.43*aggregate-.11*wear)
            *(1.0-.23*repair-.49*crack)*(1.0-.24*damp-.31*wet);
        vec2 slope = vec2(grit+.35*aggregate,grain(stone+13.7,23.0,aa));
        n = normalize(n+vec3(slope.x,0.0,slope.y)*mix(.22,.016,wet));
    } else if (id == 2 || id == 3) {
        vec2 uv = abs(n.y)>.7 ? world.xz : vec2(dot(world.xz,vec2(n.z,-n.x)),world.y);
        float scale = id == 2 ? .72 : 3.2;
        float stain = smoothstep(.08,.35,grain(uv*vec2(1.3,.38),1.0,aa)+.2*grain(uv,5.0,aa));
        base *= (.91+.19*grain(uv,3.0,aa)+.12*grain(uv,16.0,aa))
            *(1.0-.25*stain-.46*joint(uv/scale,.012/scale,aa/scale));
    } else if (id == 10) {
        vec2 uv = world.xz;
        vec2 drift = vec2(.22,-.13)*time;
        vec2 wave = vec2(grain(uv+drift,1.5,aa),grain(uv-drift.yx,2.1,aa));
        wave += .35*vec2(grain(uv-drift,6.0,aa),grain(uv+drift.yx,8.0,aa));
        n = normalize(n+.21*vec3(wave.x,0.0,wave.y));
        base = vec3(.006,.054,.082)+.08*albedo;
    }
    vec3 r = reflect(ray,n);
    float nv = clamp(dot(-ray,n),0.0,1.0);
    float fresnel = pow(1.0-nv,5.0);
    float nl = dot(n,sun);
    float lit = visibility(nl);
    // A warm sun, but not so orange that sunlit asphalt reads as sand, and
    // shade that takes only part of its colour from the blue sky.
    vec3 direct = vec3(3.05,2.76,2.45)*lit;
    vec3 overhead = atmosphere(vec3(0,1,0))*1.35;
    overhead = mix(overhead,vec3(dot(overhead,vec3(.2126,.7152,.0722))),.68);
    vec3 ambient = mix(vec3(.17,.15,.14),max(overhead,vec3(.32,.35,.39)),.5+.5*n.y);
    float rough = .78;
    if (id == 1) rough = mix(.86,.21,wet);
    if (id == 4 || id == 10) rough = .18;
    if (id == 5) rough = .34;
    if (id == 7) rough = .32;
    float metal = id == 7 ? .94 : 0.0;
    vec3 color = base*ambient*(1.0-metal)+direct*brdf(base,n,-ray,rough,metal);
    if (id == 1) {
        if (wet>.005) {
            vec3 reflected = probe(r,rough);
            float y = dot(reflected,vec3(.2126,.7152,.0722));
            reflected = mix(vec3(y),reflected,.45)/(1.0+1.6*y);
            color = mix(color,reflected,wet*(.025+.29*fresnel));
        }
    } else if (id == 3 && abs(n.y)<.15) {
        color = mix(color,facade(color,n,ray,r,aa,false),1.0-smoothstep(.45,1.5,aa));
    } else if (id == 4) {
        if (albedo.g>.13 && abs(n.y)<.15) {
            color = facade(color,n,ray,r,aa,true);
        } else if (onVehicle()) {
            // Darker than a wall of glass, so the cabin reads as a cabin.
            color = mix(color*.35,probe(r,.075),.12+.68*fresnel);
        } else {
            color = mix(color*.35,skyline(r),.24+.68*fresnel);
        }
    } else if (id == 5) {
        // Object-space particles stay attached to the moving panels.
        vec2 uv = localPos.xz+localPos.y*vec2(.73,1.21);
        float flakes = smoothstep(.17,.44,grain(uv,104.0,aa));
        vec3 env = probe(r,rough);
        vec3 pigment = color*(.49+.44*nv)+base*env*(.3+.2*flakes);
        color = mix(pigment,probe(r,.08)*1.32,.046+.89*fresnel);
        color += direct*brdf(vec3(0),n,-ray,.13,0.0);
    } else if (id == 7) {
        color += probe(r,rough)*mix(base,vec3(1),fresnel)*.72;
    } else if (id == 10) {
        float reflection = .021+.979*fresnel;
        color = mix(base*ambient,sky(r),reflection)+direct*brdf(base,n,-ray,.16,0.0);
    } else if (id == 8) {
        color += base*7.0;
    } else if (id == 9) {
        color += base*vec3(.98,.74,.29)*max(-nl,0.0)*(.35+.65*lit);
    }
    if (n.y>.85 && id<=2) color *= groundAO();
    else if (id != 10) color *= .43+.57*smoothstep(.12,1.15,world.y);
    float dist = distance(world,eye);
    float path = max(0.0,dist-25.0)*.001;
    float fog = 1.0-exp(-path*(.92+2.8*path));
    // The coastal mesh stops at 800 m. Match the sky even near the end of the runway.
    float edge = smoothstep(650.0,800.0,max(abs(world.x),abs(world.z)));
    fog = mix(fog,1.0,edge*smoothstep(12.0,130.0,dist));
    vec3 haze = atmosphere(ray);
    vec3 bounce = vec3(.004,.005,.006);
    pixel = vec4(mix(max(color,bounce),haze,fog),1.0);
}
