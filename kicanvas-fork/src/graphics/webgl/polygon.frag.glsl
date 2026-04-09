#version 300 es

precision highp float;

uniform float u_depth;
uniform float u_alpha;
uniform vec3 u_tint;

in vec4 v_color;

out vec4 o_color;

void main() {
    vec4 i_color = v_color;
    i_color.a *= u_alpha;
    // If u_tint is set (non-zero), convert to monochrome and apply tint
    if (u_tint.r + u_tint.g + u_tint.b > 0.01) {
        float lum = dot(i_color.rgb, vec3(0.299, 0.587, 0.114));
        i_color.rgb = vec3(lum) * u_tint;
    }
    o_color = i_color;
    gl_FragDepth = u_depth;
}
