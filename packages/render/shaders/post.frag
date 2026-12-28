#version 300 es
precision highp float;
in vec2 ndc;
out vec4 pixel;
uniform highp sampler2D source, extra, exposure;
uniform int mode;
uniform float threshold, weight;

vec3 readColor(vec2 uv) { return textureLod(source, uv, 0.0).rgb; }
float luma(vec3 c) { return dot(c, vec3(.2126,.7152,.0722)); }

vec3 bright(vec3 c) {
    float peak = max(max(c.r,c.g),c.b);
    return c * max(0.0, peak-threshold) / max(.001,peak);
}

vec3 aces(vec3 x) {
    // Bend just the highlights below the fitted curve's white cutoff.
    vec3 high = max(x-.65,vec3(0));
    x = min(x,vec3(.65))+high/(1.0+.22*high);
    return clamp((x*(2.51*x+.03))/(x*(2.43*x+.59)+.14),0.0,1.0);
}

vec3 srgb(vec3 x) {
    return mix(12.92*x,1.055*pow(x,vec3(1.0/2.4))-.055,greaterThan(x,vec3(.0031308)));
}

vec3 tap(vec2 uv) {
    vec3 c = readColor(uv);
    return mode == 0 ? bright(c) : c;
}

vec3 kawaseDown(vec2 uv, vec2 d) {
    vec3 sum = 4.0*tap(uv)+tap(uv+d)+tap(uv-d);
    d.x = -d.x;
    return (sum+tap(uv+d)+tap(uv-d))*.125;
}

vec3 kawaseUp(vec2 uv, vec2 d) {
    vec2 x = vec2(2.0*d.x,0), y = vec2(0,2.0*d.y);
    vec3 sum = readColor(uv+x)+readColor(uv-x)+readColor(uv+y)+readColor(uv-y);
    sum += 2.0*(readColor(uv+d)+readColor(uv-d));
    d.x = -d.x;
    return (sum+2.0*(readColor(uv+d)+readColor(uv-d)))/12.0;
}

// Store gain in two bytes so slow changes survive the RGBA8 round trip.
float gain(vec2 bytes) { return 4.0 * dot(bytes, vec2(1.0,1.0/255.0)); }

vec3 fxaa(vec2 uv, vec2 stepUV) {
    vec3 center = readColor(uv);
    float nw = luma(readColor(uv+stepUV*vec2(-1,1)));
    float ne = luma(readColor(uv+stepUV));
    float sw = luma(readColor(uv-stepUV));
    float se = luma(readColor(uv+stepUV*vec2(1,-1)));
    float low = min(luma(center),min(min(nw,ne),min(sw,se)));
    float high = max(luma(center),max(max(nw,ne),max(sw,se)));
    if (high-low < max(.035,.125*high)) return center;
    vec2 dir = vec2(sw+se-nw-ne, nw+sw-ne-se);
    float bias = max((nw+ne+sw+se)/32.0,1.0/128.0);
    dir = clamp(dir/(min(abs(dir.x),abs(dir.y))+bias),-8.0,8.0)*stepUV;
    vec3 a = .5*(readColor(uv-dir/6.0)+readColor(uv+dir/6.0));
    vec3 b = .5*a+.25*(readColor(uv-dir*.5)+readColor(uv+dir*.5));
    return luma(b)<low || luma(b)>high ? a : b;
}

uniform highp sampler2D depthMap, effects;
uniform vec3 sunClip;
uniform mat4 invVP;

float depthAt(vec2 uv) {
    return textureLod(depthMap,uv,0.0).r;
}

float metres(vec2 uv) {
    vec4 h = invVP * vec4(uv*2.0-1.0,depthAt(uv)*2.0-1.0,1.0);
    return 1.0/max(h.w,.0001);
}

// Opposite samples cancel the slope of a flat road.
vec2 lighting(vec2 uv, vec2 texel) {
    float z = metres(uv);
    float ao = 0.0;
    if (z < 85.0) {
        vec2 radius = texel * clamp(.36/(z*texel.y),2.0,22.0);
        vec2 axis = vec2(1,0);
        for (int i=0;i<4;i++) {
            vec2 d = radius*axis*(.4+.2*float(i));
            vec2 dz = z-vec2(metres(uv+d),metres(uv-d));
            vec2 occ = clamp(dz*4.0,-1.0,1.0)*(1.0-smoothstep(vec2(.5),vec2(1.7),abs(dz)));
            ao += max(0.0,occ.x+occ.y-.08);
            axis = mat2(.707,.707,-.707,.707)*axis;
        }
    }
    float rays = 0.0;
    if (sunClip.z > .15) {
        vec2 delta = .5*sunClip.xy/sunClip.z+.5-uv;
        float falloff = 1.0-smoothstep(.05,.68,length(delta));
        if (falloff > 0.0) {
            for (int i=1;i<=8;i++) {
                vec2 q = uv+delta*(float(i)*.125);
                if (all(lessThan(abs(q-.5),vec2(.5))))
                    rays += step(.9999999,depthAt(q))*falloff*.125;
            }
        }
    }
    return vec2(min(.48,ao*.16),rays);
}

vec2 bilateral(vec2 uv, vec2 texel) {
    float z = metres(uv);
    vec2 sum = readColor(uv).rg;
    float total = 1.0;
    for (int i=0;i<4;i++) {
        vec2 q = uv+texel*vec2(i==0 ? 1 : i==1 ? -1 : 0,i==2 ? 1 : i==3 ? -1 : 0);
        float w = 1.0-smoothstep(.04,.15+.025*z,abs(metres(q)-z));
        sum += readColor(q).rg*w;
        total += w;
    }
    return sum/total;
}

void main() {
    vec2 uv = ndc*.5+.5;
    vec2 texel = 1.0/vec2(textureSize(source,0));
    vec3 c;
    if (mode == 7) c = vec3(lighting(uv,texel),0.0);
    else if (mode == 8) c = vec3(bilateral(uv,texel),0.0);
    else if (mode == 0 || mode == 9) c = kawaseDown(uv,texel);
    else if (mode == 2) c = mix(texture(extra,uv).rgb,kawaseUp(uv,.5*texel),.68);
    else if (mode == 1) {
        // Linear filtering averages the four source texels at half resolution.
        c = readColor(uv);
    } else if (mode == 3) {
        float logY = log2(max(luma(readColor(uv)),.00390625));
        c = vec3((logY+8.0)/14.0);
    } else if (mode == 4) {
        float mean = exp2(readColor(uv).r*14.0-8.0);
        float target = clamp(.165/mean,.28,2.15);
        float previous = gain(texture(extra,uv).rg);
        float scaled = mix(previous,target,weight)*255.0/4.0;
        c = vec3(floor(scaled)/255.0,fract(scaled),0.0);
    } else if (mode == 5) {
        vec2 light = texture(effects,uv).rg;
        c = readColor(uv)*(1.0-light.x)+vec3(.18,.125,.08)*light.y+.032*texture(extra,uv).rgb;
        c *= 1.0-.055*dot(ndc,ndc);
        c = aces(c*gain(texture(exposure,uv).rg));
        // A touch more colour, which the filmic curve takes out of bright surfaces.
        c = clamp(mix(vec3(luma(c)),c,1.055),.0015,1.0);
        c = srgb(c);
    } else {
        c = fxaa(uv,texel);
    }
    pixel = vec4(c,1.0);
}
