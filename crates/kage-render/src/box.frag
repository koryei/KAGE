in vec3 world, faceNormal, albedo;
flat in float kind;
uniform mat4 lightVP;
uniform highp sampler2D shadowMap;

float visibility(float cosine) {
    vec3 p = (lightVP * vec4(world,1.0)).xyz * .5 + .5;
    if (any(lessThan(p,vec3(0))) || any(greaterThanEqual(p,vec3(1)))) return 1.0;
    vec2 texel = 1.0 / vec2(textureSize(shadowMap,0));
    float slope = sqrt(max(0.0,1.0-cosine*cosine)) / max(.15,cosine);
    float bias = .00004 + .00016*slope;
    float lit = 0.0;
    for (int i=-1; i<=1; ++i) {
        for (int j=-1; j<=1; ++j) {
            vec2 uv = p.xy + vec2(i,j)*texel;
            if (any(lessThan(uv,vec2(0))) || any(greaterThanEqual(uv,vec2(1)))) lit += 1.0;
            else lit += step(p.z-bias,textureLod(shadowMap,uv,0.0).r);
        }
    }
    return lit/9.0;
}

vec3 facade(vec3 wall, vec3 n, vec3 reflected, float aa) {
    float u = dot(world.xz,normalize(vec2(n.z,-n.x)));
    vec2 grid = vec2(u,world.y)/vec2(2.2,3.2);
    vec2 d = abs(fract(grid)-.5)*vec2(2.2,3.2);
    float edge = max(d.x-.7,d.y-.98);
    float frame = 1.0-smoothstep(.05-aa,.05+aa,edge);
    float pane = 1.0-smoothstep(-aa,aa,max(edge,.025-d.x));
    float seed = hash(floor(grid)+floor(dot(world.xz,n.xz)));
    vec3 glass = seed > .84 ? vec3(2.2,1.03,.32) :
        vec3(.018,.034,.06) + sky(reflected)*(.07+.3*seed);
    return mix(mix(wall,wall*.23,frame),glass,pane);
}

void main() {
    vec3 n = normalize(faceNormal);
    vec3 ray = normalize(world-eye);
    vec3 r = reflect(ray,n);
    float fresnel = pow(1.0-clamp(dot(-ray,n),0.0,1.0),5.0);
    float nl = dot(n,sun);
    float lit = visibility(nl);
    vec3 direct = vec3(3.1,1.78,.88)*lit;
    vec3 ambient = mix(vec3(.18,.12,.09),vec3(.34,.45,.67),.5+.5*n.y);
    float aa = max(.002,length(fwidth(world))*.45);
    float detail = 1.0-smoothstep(.08,.5,aa);
    vec3 base = albedo;
    int id = int(kind+.5);
    if (id == 1) {
        float grain = valueNoise(world.xz*27.0)-.5;
        vec2 lanes = abs(abs(mod(world.xz+1.7,3.4)-1.7)-.79);
        float tracks = 1.0-smoothstep(.06,.27,min(lanes.x,lanes.y));
        base *= 1.0+.38*grain*(1.0-smoothstep(.008,.04,aa))-.12*tracks*detail;
    } else if (id == 2) {
        vec2 tile = abs(fract(world.xz/.72)-.5);
        base *= 1.0-.38*detail*smoothstep(.48-aa,.48+aa,max(tile.x,tile.y));
    }
    vec3 color = base*(ambient+direct*max(nl,0.0));
    float spec = clamp(dot(r,sun),0.0,1.0)*step(0.0,nl);
    if (id == 1) {
        color += .065*fresnel*sky(r)+direct*.07*pow(spec,16.0);
    } else if (id == 3 && abs(n.y)<.15) {
        color = mix(color,facade(color,n,r,aa),1.0-smoothstep(.45,1.5,aa));
    } else if (id == 4 || id == 5) {
        float coat = id == 4 ? .38 : .055;
        color = mix(color,sky(r),coat+(.92-coat)*fresnel);
        color += direct*3.0*pow(spec,240.0);
    } else if (id == 7) {
        color += direct*pow(spec,80.0)*1.5;
    } else if (id == 8) {
        color += base*4.0;
    } else if (id == 9) {
        color += base*vec3(.98,.74,.29)*max(-nl,0.0)*(.35+.65*lit);
    }
    color *= .87+.13*smoothstep(0.0,.65,world.y);
    float fog = 1.0-exp(-.00082*distance(world,eye));
    pixel = finishColor(mix(color,sky(ray),fog));
}
