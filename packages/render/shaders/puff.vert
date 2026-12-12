#version 300 es
precision highp float;
layout(location=0) in vec4 centerSize;
layout(location=1) in vec4 tint;
uniform mat4 vp;
uniform vec3 sun;
out vec2 uv;
out vec4 color;
const vec2 corners[6] = vec2[6](vec2(-1,-1),vec2(1,-1),vec2(-1,1),
                               vec2(-1,1),vec2(1,-1),vec2(1,1));
void main() {
    uv = corners[gl_VertexID % 6];
    mat3 axes = transpose(mat3(vp));
    vec3 right = normalize(axes[0]), up = normalize(axes[1]);
    vec3 offset = right*uv.x + up*uv.y;
    gl_Position = vp*vec4(centerSize.xyz + offset*centerSize.w*.5,1.0);
    vec3 light = vec3(.39,.49,.67) + vec3(1.6,.83,.36)*(.35+.22*dot(offset,sun));
    color = vec4(tint.rgb*light,tint.a);
}
