#version 300 es

precision highp float;

uniform float u_depth;
uniform float u_alpha;
uniform vec3 u_tint;

in vec2 v_linespace;
in float v_cap_region;
in vec4 v_color;

out vec4 outColor;

void main() {
    vec4 i_color = v_color;
    i_color.a *= u_alpha;

    // If u_tint is set (non-zero), convert to monochrome and apply tint
    if (u_tint.r + u_tint.g + u_tint.b > 0.01) {
        float lum = dot(i_color.rgb, vec3(0.299, 0.587, 0.114));
        i_color.rgb = vec3(lum) * u_tint;
    }

    float v = abs(v_linespace.x);
    float x = v_linespace.x;
    float y = v_linespace.y;

    if(x < (-1.0 + v_cap_region)) {
        float a = (1.0 + x) / v_cap_region;
        x = mix(-1.0, 0.0, a);
        if(x * x + y * y < 1.0) {
            outColor = i_color;
        } else {
            discard;
        }
    } else if (x > (1.0 - v_cap_region)) {
        float a = (x - (1.0 - v_cap_region)) / v_cap_region;
        x = mix(0.0, 1.0, a);
        if(x * x + y * y < 1.0) {
            outColor = i_color;
        } else {
            discard;
        }
    } else {
        outColor = i_color;
    }

    gl_FragDepth = u_depth;
}
