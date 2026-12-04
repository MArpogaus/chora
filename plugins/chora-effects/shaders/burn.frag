precision highp float;
uniform sampler2D win;
uniform float progress;
varying vec2 v_uv;

float hash(vec2 p) {
    p = fract(p * vec2(0.1031, 0.1030));
    p += dot(p, p.yx + 33.33);
    return fract((p.x + p.y) * p.x);
}

float noise(vec2 p) {
    vec2 i = floor(p);
    vec2 f = fract(p);
    f = f * f * (3.0 - 2.0 * f);
    float a = hash(i);
    float b = hash(i + vec2(1.0, 0.0));
    float c = hash(i + vec2(0.0, 1.0));
    float d = hash(i + vec2(1.0, 1.0));
    return mix(mix(a, b, f.x), mix(c, d, f.x), f.y);
}

void main() {
    vec4 window = texture2D(win, v_uv);
    float grain = noise(v_uv * vec2(14.0, 10.0)) * 0.6 + noise(v_uv * vec2(46.0, 32.0)) * 0.4;
    float front = (1.0 - v_uv.y) * 0.55 + grain * 0.45;
    float reach = progress * 1.9 - 0.3;
    float d = front - reach;
    vec3 base = window.a > 0.0 ? window.rgb / window.a : vec3(0.0);
    vec3 color = base;
    float alpha = window.a;
    if (d <= 0.0) {
        float drift = noise(v_uv * vec2(70.0, 50.0) + vec2(0.0, progress * 6.0));
        float left = 1.0 - smoothstep(0.0, 0.6, -d);
        float flake = smoothstep(0.35, 0.65, drift);
        float ember = smoothstep(0.78, 0.95, drift) * (1.0 - smoothstep(0.0, 0.25, -d));
        color = mix(vec3(0.16, 0.15, 0.15), vec3(0.42, 0.40, 0.38), grain);
        color = mix(color, vec3(1.0, 0.45, 0.1), ember);
        alpha = window.a * left * flake;
    } else if (d < 0.035) {
        color = mix(vec3(1.0, 0.9, 0.45), vec3(1.0, 0.3, 0.04), d / 0.035);
    } else if (d < 0.13) {
        float char_ = smoothstep(0.035, 0.13, d);
        color = mix(vec3(0.12, 0.05, 0.02), base, char_);
    }
    gl_FragColor = vec4(color * alpha, alpha);
}
