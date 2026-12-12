in vec2 ndc;
uniform mat4 inverseVP;
void main() {
    vec4 p = inverseVP * vec4(ndc, 0.0, 1.0);
    pixel = finishColor(sky(normalize(p.xyz / p.w - eye)));
}
