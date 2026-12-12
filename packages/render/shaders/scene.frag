in vec3 world, faceNormal, albedo;
flat in float kind;
uniform mat4 lightVP, midVP, farVP;
uniform highp sampler2D midMap, farMap;
uniform highp samplerCube environment;
uniform vec3 focus;
uniform highp sampler2D shadowMap;

float shadow(highp sampler2D mapDepth, mat4 vp, float cosine, float scale) {
    vec3 p = (vp * vec4(world,1.0)).xyz * .5 + .5;
    if (any(lessThan(p,vec3(0))) || any(greaterThanEqual(p,vec3(1)))) return 1.0;
    vec2 texel = 1.0 / vec2(textureSize(mapDepth,0));
    float slope = sqrt(max(0.0,1.0-cosine*cosine)) / max(.15,cosine);
    float bias = scale*(.000012 + .000065*slope);
    float lit = 0.0;
    for (int i=-1; i<=1; ++i) {
        for (int j=-1; j<=1; ++j) {
            vec2 uv = p.xy + vec2(i,j)*texel;
            if (any(lessThan(uv,vec2(0))) || any(greaterThanEqual(uv,vec2(1)))) lit += 1.0;
            else lit += step(p.z-bias,textureLod(mapDepth,uv,0.0).r);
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

vec3 probe(vec3 r) {
    vec4 sampleColor = textureLod(environment,r,0.0);
    return mix(sky(r),sampleColor.rgb,sampleColor.a);
}

in vec3 localPos;
uniform int carCount;
uniform vec3 centers[8];
uniform vec2 axes[8];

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
            vec2 cell = vec2(u*4.0,hit.y*2.6);
            shade *= (.3+hash(floor(cell)))*smoothstep(.02,.17,fract(cell.y));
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
    vec3 glass = mix(room*(.28+.72*reveal),probe(reflected),sheen);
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
        float dist = length(max(q-vec2(.69,1.86),vec2(0.0)));
        float body = 1.0-smoothstep(.02,.91+lift,dist);
        float tire = 1.0-smoothstep(.075,.39,length(q-vec2(.83,1.32)));
        ao *= 1.0-max(.94*body,.99*tire)/(1.0+lift*2.0);
    }
    return ao;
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

void main() {
    vec3 n = normalize(faceNormal);
    vec3 ray = normalize(world-eye);
    vec3 r = reflect(ray,n);
    float nv = clamp(dot(-ray,n),0.0,1.0);
    float fresnel = pow(1.0-nv,5.0);
    float nl = dot(n,sun);
    float lit = visibility(nl);
    vec3 direct = vec3(4.25,2.18,.88)*lit;
    vec3 ambient = mix(vec3(.13,.085,.065),atmosphere(vec3(0,1,0))*1.25,.5+.5*n.y);
    float aa = max(.002,length(fwidth(world))*.45);
    float detail = 1.0-smoothstep(.08,.5,aa);
    vec3 base = albedo;
    int id = int(kind+.5);
    float wet = 0.0;
    float grit = 0.0;
    if (id == 1) {
        vec2 uv = world.xz;
        float patches = valueNoise(uv*.34)+.31*(valueNoise(uv*1.95)-.5);
        grit = (valueNoise(uv*36.0)-.5)*(1.0-smoothstep(.009,.047,aa));
        float aggregate = (valueNoise(uv*8.5)-.5)*(1.0-smoothstep(.035,.15,aa));
        float lane = min(abs(uv.x),abs(uv.y));
        float track = abs(abs(mod(lane,3.7)-1.85)-.83);
        float wear = 1.0-smoothstep(.07,.39,track);
        wet = smoothstep(.68,.87,patches+.14*aggregate)*(.85-.48*wear);
        base *= .64*(.88+.28*patches+.89*grit+.42*aggregate-.14*wear-.24*wet);
    } else if (id == 2) {
        vec2 tile = abs(fract(world.xz/.72)-.5);
        base *= (.74+.3*valueNoise(world.xz*3.0))*(1.0-.48*detail*smoothstep(.48-aa,.48+aa,max(tile.x,tile.y)));
    } else if (id == 3 && abs(n.y)<.15) {
        vec2 uv = vec2(dot(world.xz,vec2(n.z,-n.x)),world.y);
        base *= .78+.27*valueNoise(uv*vec2(1.3,.24))+.12*detail*(valueNoise(uv*8.0)-.5);
    }
    float rough = .78;
    if (id == 1) rough = mix(.86,.23,wet);
    if (id == 4 || id == 10) rough = .18;
    if (id == 5) rough = .24;
    if (id == 7) rough = .32;
    float metal = id == 7 ? .94 : 0.0;
    vec3 color = base*ambient*(1.0-metal)+direct*brdf(base,n,-ray,rough,metal);
    if (id == 1) {
        if (wet>.005) color += .19*wet*fresnel*probe(normalize(r+vec3(grit*.085,0.0,grit*.04)));
    } else if (id == 3 && abs(n.y)<.15) {
        color = mix(color,facade(color,n,ray,r,aa,false),1.0-smoothstep(.45,1.5,aa));
    } else if (id == 4) {
        if (albedo.g>.13 && abs(n.y)<.15) {
            color = facade(color,n,ray,r,aa,true);
        } else {
            color = mix(color*.35,probe(r),.24+.68*fresnel);
        }
    } else if (id == 5) {
        // Object-space particles stay attached to the moving panels.
        vec2 uv = localPos.xz+localPos.y*vec2(.73,1.21);
        float flakes = smoothstep(.67,.94,valueNoise(uv*104.0))*(1.0-smoothstep(.004,.018,aa));
        vec3 env = probe(r);
        vec3 pigment = color*(.49+.44*nv)+base*env*(.19+.52*flakes);
        color = mix(pigment,env*1.32,.046+.89*fresnel);
    } else if (id == 7) {
        color += probe(r)*mix(base,vec3(1),fresnel)*.72;
    } else if (id == 10) {
        color += probe(r)*(.04+.9*fresnel);
    } else if (id == 8) {
        color += base*7.0;
    } else if (id == 9) {
        color += base*vec3(.98,.74,.29)*max(-nl,0.0)*(.35+.65*lit);
    }
    if (n.y>.85 && id<=2) color *= groundAO();
    else color *= .43+.57*smoothstep(.12,1.15,world.y);
    float dist = distance(world,eye);
    float fog = 1.0-exp(-.00148*max(0.0,dist-9.0));
    vec3 haze = atmosphere(ray);
    pixel = vec4(max(mix(color,haze,fog),vec3(0)),1.0);
}
