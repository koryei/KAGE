#version 300 es
precision highp float;
uniform vec3 sun, eye;
uniform bool encodedProbe;
out vec4 pixel;

// Log storage keeps dark paint and the solar disc in range on byte targets.
vec3 probeColor(vec3 c) {
    return encodedProbe ? log2(1.0+8.0*c)/9.0 : c;
}

float hash(vec2 p) {
    vec3 q = fract(p.xyx * vec3(.1031,.1030,.0973));
    q += dot(q, q.yzx + 33.33);
    return fract((q.x + q.y) * q.z);
}

float valueNoise(vec2 p) {
    vec2 i = floor(p), f = smoothstep(vec2(0), vec2(1), fract(p));
    return mix(mix(hash(i), hash(i+vec2(1,0)), f.x),
               mix(hash(i+vec2(0,1)), hash(i+1.0), f.x), f.y);
}

// Integrate a homogeneous column with a finite grazing path.
vec3 atmosphere(vec3 d) {
    float mu = clamp(dot(d,sun),-1.0,1.0);
    float path = inversesqrt(.006+max(d.y,0.0)*max(d.y,0.0));
    vec3 rayleigh = vec3(.045,.109,.255);
    float mie = .035;
    vec3 extinction = rayleigh+mie;
    float phaseR = .05968*(1.0+mu*mu);
    float phaseM = .07958*(1.0-.64)/pow(1.64-1.6*mu,1.5);
    vec3 scatter = (phaseR*rayleigh+phaseM*mie)/extinction;
    vec3 light = exp(-extinction*(.85+.31*path));
    vec3 skyLight = 34.0*light*scatter*(1.0-exp(-extinction*path));
    // The long grazing path brightens both the horizon and the fog it meets.
    float y = dot(skyLight,vec3(.2126,.7152,.0722));
    return skyLight/(1.0+.40*max(0.0,y-.55));
}

vec3 sky(vec3 d) {
    float h = max(d.y, 0.0);
    vec3 base = atmosphere(d);
    float s = clamp(dot(d,sun),0.0,1.0);
    vec2 uv = d.xz * vec2(1.4,5.0) / (h + .12);
    float clouds = valueNoise(uv) + .33 * valueNoise(uv*3.7);
    float mask = smoothstep(.75,1.09,clouds) * smoothstep(.02,.18,h) * (1.0-smoothstep(.4,.8,h));
    base = mix(base, vec3(1.6,.93,.65), mask*.55);
    return base + vec3(1.0,.52,.21) * (1.2*pow(s,200.0)
        + 32.0*smoothstep(.99978,.99988,s));
}

