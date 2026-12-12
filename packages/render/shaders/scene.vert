#version 300 es
precision highp float;
layout(location = 0) in vec3 position;
layout(location = 1) in vec3 normal;
layout(location = 2) in vec3 color;
layout(location = 3) in float material;
flat out float kind;
uniform mat4 model;
uniform mat4 viewProj;
out vec3 localPos;
out vec3 world;
out vec3 faceNormal;
out vec3 albedo;
// The depth pre-pass and the lit pass must land on exactly the same depths.
invariant gl_Position;

void main() {
    vec4 p = model * vec4(position, 1.0);
    localPos = position;
    world = p.xyz;
    faceNormal = transpose(inverse(mat3(model))) * normal;
    albedo = color;
    kind = material;
    gl_Position = viewProj * p;
}
