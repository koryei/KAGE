#version 300 es
precision highp float;
in vec2 uv;
in vec4 color;
out vec4 pixel;
void main() {
    float alpha = 1.0-smoothstep(.0,1.0,dot(uv,uv));
    pixel = vec4(color.rgb,color.a*alpha*alpha);
}
