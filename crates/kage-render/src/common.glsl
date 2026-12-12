#version 300 es
precision highp float;
uniform vec3 sun, eye;
uniform vec2 resolution;
out vec4 pixel;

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

vec3 sky(vec3 d) {
    float h = max(d.y, 0.0);
    vec3 base = mix(vec3(1.55,.65,.32), vec3(.22,.45,.88), smoothstep(0.0,.42,h));
    base = mix(base, vec3(.025,.09,.34), smoothstep(.25,1.0,h));
    float s = clamp(dot(d,sun),0.0,1.0);
    vec2 uv = d.xz * vec2(1.4,5.0) / (h + .12);
    float clouds = valueNoise(uv) + .33 * valueNoise(uv*3.7);
    float mask = smoothstep(.75,1.09,clouds) * smoothstep(.02,.18,h) * (1.0-smoothstep(.4,.8,h));
    base = mix(base, vec3(1.6,.93,.65), mask*.55);
    return base + vec3(1.0,.52,.21) * (.65*pow(s,12.0) + 2.2*pow(s,200.0)
        + 24.0*smoothstep(.99978,.99988,s));
}

vec4 finishColor(vec3 x) {
    vec2 p = gl_FragCoord.xy / resolution - .5;
    x = max(x,vec3(0)) * (1.0-.28*dot(p,p));
    vec3 film = (x*(2.51*x+.03))/(x*(2.43*x+.59)+.14);
    return vec4(pow(clamp(film,0.0,1.0),vec3(1.0/2.2)),1.0);
}
