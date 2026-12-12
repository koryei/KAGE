#version 300 es
precision highp float;
in vec3 world;
in vec3 faceNormal;
in vec3 albedo;
uniform vec3 eye;
uniform vec3 horizon;
out vec4 pixel;

vec3 filmic(vec3 x) {
    return clamp((x * (2.51 * x + 0.03)) / (x * (2.43 * x + 0.59) + 0.14), 0.0, 1.0);
}

void main() {
    vec3 n = normalize(faceNormal);
    vec3 sun = normalize(vec3(-0.8, 0.26, -0.55));
    vec3 ambient = mix(vec3(0.13, 0.09, 0.07), vec3(0.32, 0.46, 0.75), n.y * 0.5 + 0.5);
    vec3 light = ambient + vec3(3.1, 1.55, 0.62) * max(dot(n, sun), 0.0);
    vec3 shaded = filmic(max(albedo * light, vec3(0.0)));
    // Decode the clear colour so fog blends in linear space.
    float fog = 1.0 - exp(-0.006 * distance(eye, world));
    vec3 mist = mix(shaded, pow(horizon, vec3(2.2)), fog);
    pixel = vec4(pow(mist, vec3(1.0 / 2.2)), 1.0);
}
