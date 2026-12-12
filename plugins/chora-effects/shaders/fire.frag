// The fire of a pane (dm-3): the pane catches fire at its edges, a flame
// front driven by noise eats inward with an ember edge, scorch before it
// and tongues of flame behind it; a warm glow lights the space around
// the pane while it burns; sparks rise; what burnt leaves grey ash that
// drifts up and fades. The node is the pane with a margin on each side,
// in the plane of the pane; `progress` (0 to 1) is the only clock, so a
// recording steps it frame by frame. After the burn the ash settles
// and stays, the same to the last frame: `hold` (0 to 1) only times how long
// it lies, the node goes at its end (dj2-16).
precision highp float;
uniform sampler2D win;
uniform float progress;
uniform vec2 size;
uniform float margin;
uniform float seed;
uniform float hold;
varying vec2 v_uv;

float hash(vec2 p) {
    p = fract(p * vec2(0.1031, 0.1030) + seed * 0.137);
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

float fbm(vec2 p) {
    float v = 0.0;
    float a = 0.5;
    for (int i = 0; i < 5; i++) {
        v += a * noise(p);
        p = p * 2.03 + vec2(1.7, 9.2);
        a *= 0.5;
    }
    return v;
}

vec3 flame(float t) {
    vec3 deep = vec3(0.55, 0.06, 0.01);
    vec3 orange = vec3(1.0, 0.42, 0.05);
    vec3 yellow = vec3(1.0, 0.86, 0.45);
    return t < 0.5 ? mix(deep, orange, t * 2.0) : mix(orange, yellow, t * 2.0 - 1.0);
}

float sparks(vec2 p, float cell, float speed, float t) {
    vec2 at = p / cell;
    at.y += t * speed;
    vec2 id = floor(at);
    vec2 f = fract(at) - 0.5;
    float r = hash(id * 1.7 + 3.1);
    vec2 jitter = vec2(hash(id + 11.0), hash(id + 23.0)) - 0.5;
    float d = length(f - jitter * 0.7);
    return step(0.86, r) * smoothstep(0.09, 0.0, d);
}

void main() {
    vec2 outer = size + 2.0 * margin;
    vec2 p = v_uv * outer - margin;
    vec2 q = p / size;
    float side = min(size.x, size.y);
    float edge = min(min(p.x, size.x - p.x), min(p.y, size.y - p.y));
    bool inside = edge >= 0.0;
    float t = progress * 9.0;
    float burnt_to = -1.0;

    float heat = smoothstep(0.0, 0.12, progress) * (1.0 - smoothstep(0.7, 1.0, progress));
    float flicker = 0.82 + 0.18 * noise(vec2(t * 2.3, seed));

    vec3 rgb = vec3(0.0);
    float a = 0.0;

    if (inside) {
        float reach = clamp(edge / (0.5 * side), 0.0, 1.0);
        float rough = fbm(q * vec2(5.0, 4.0) + seed) - 0.5;
        float climb = 0.18 * (1.0 - q.y);
        float lights = 0.06 + 0.74 * clamp(reach + rough * 0.42 + climb, 0.0, 1.0);
        float s = progress - lights;
        burnt_to = s;

        vec4 c = texture2D(win, q);
        vec3 base = c.a > 0.0 ? c.rgb / c.a : vec3(0.0);
        float scorch = smoothstep(-0.14, -0.01, s);
        vec3 burnt = base * vec3(0.42, 0.26, 0.14) + vec3(0.06, 0.02, 0.0);
        rgb = mix(base, burnt, scorch * 0.85);
        float warm = heat * flicker * exp(-max(-s, 0.0) * 9.0) * 0.55;
        rgb += vec3(1.0, 0.45, 0.12) * warm;
        a = c.a;

        float ember = 1.0 - smoothstep(0.0, 0.022, abs(s - 0.004));
        float line = ember * (0.75 + 0.25 * noise(q * 60.0 + t));
        rgb = mix(rgb, flame(0.75 + 0.25 * line), line);
        a = max(a, line);

        if (s > 0.01) {
            float gone = smoothstep(0.06, 0.16, s);
            float rise = s * 0.9;
            vec2 fq = q * vec2(7.0, 5.0) + vec2(0.0, rise * 6.0 + t * 0.4);
            float tongue = fbm(fq) * (1.0 - smoothstep(0.0, 0.1, s));
            float fire = smoothstep(0.32, 0.75, tongue) * flicker;
            float drift = fbm(q * vec2(34.0, 27.0) + vec2(sin(t * 0.7) * 0.6, rise * 22.0));
            float ash = smoothstep(0.58, 0.72, drift) * (1.0 - smoothstep(0.08, 0.42, s));
            vec3 grey = mix(vec3(0.22, 0.21, 0.2), vec3(0.52, 0.5, 0.48), noise(q * 90.0));
            float char_ = smoothstep(0.0, 0.05, s);
            vec3 charred = mix(rgb, vec3(0.07, 0.04, 0.03), char_);
            float body = 1.0 - gone;
            rgb = charred * body + grey * ash * gone;
            a = a * body + ash * gone * 0.9;
            rgb = mix(rgb, flame(fire), fire);
            a = max(a, fire);
            float glowing = smoothstep(0.66, 0.8, drift) * (1.0 - smoothstep(0.02, 0.12, s));
            rgb += vec3(1.0, 0.35, 0.05) * glowing;
            a = max(a, glowing * 0.8);
        }
    }

    vec3 add = vec3(0.0);
    float add_a = 0.0;
    float out_d = inside ? 0.0 : -edge;
    float fall = clamp(1.0 - out_d / margin, 0.0, 1.0);
    float sway = 0.65 + 0.35 * fbm(p / side * 3.0 + vec2(0.0, t * 0.35));
    float ring = inside ? 0.0 : heat * flicker * pow(fall, 2.4) * sway;
    add += vec3(1.0, 0.5, 0.15) * ring * 0.6;
    add_a += ring * 0.5;

    if (!inside) {
        float lick = clamp(1.0 - out_d / (0.22 * margin), 0.0, 1.0);
        float ignite = heat * (1.0 - smoothstep(0.35, 0.65, progress));
        float tongue = fbm(vec2(p.x / side * 9.0, p.y / side * 5.0 + t * 1.3) + seed);
        float lit = smoothstep(0.45, 0.8, tongue * lick + lick * 0.25) * ignite * lick;
        rgb = flame(0.35 + 0.65 * lit * flicker);
        a = lit * 0.95;
    }

    if (!inside || progress > 0.2) {
        float up = sparks(p, side * 0.07, 2.2, t) + sparks(p + 31.0, side * 0.045, 3.1, t);
        float fade = heat * (inside ? 0.6 : smoothstep(margin, 0.0, out_d));
        add += flame(0.8) * up * fade;
        add_a += up * fade * 0.6;
    }

    float late = smoothstep(0.35, 0.6, progress) * (1.0 - smoothstep(0.9, 1.0, progress));
    vec2 ap = p + vec2(sin(p.y * 0.02 + t) * 12.0, progress * side * 0.5);
    float flake = smoothstep(0.8, 0.9, fbm(ap / (side * 0.012)));
    float near = smoothstep(margin, 0.0, out_d);
    float ash_up = flake * late * near * (inside ? 0.35 : 0.8);
    rgb = mix(rgb, vec3(0.45, 0.43, 0.41), ash_up * (1.0 - a));
    a = max(a, ash_up * 0.75);

    // The ash that has settled where the pane stood: it does not drift or fade, it lies there to the end of the hold.
    if (inside && burnt_to > 0.05) {
        float settle = smoothstep(0.25, 0.7, progress) * smoothstep(0.05, 0.25, burnt_to);
        float heap = smoothstep(0.42, 0.7, fbm(p / side * vec2(16.0, 12.0) + seed * 3.0));
        float lay = heap * settle * 0.85;
        vec3 grey = mix(vec3(0.2, 0.19, 0.18), vec3(0.55, 0.53, 0.5), noise(p * 0.15 + seed));
        rgb = mix(rgb, grey, lay * (1.0 - a));
        a = max(a, lay);
    }

    a = clamp(a, 0.0, 1.0);
    gl_FragColor = vec4(rgb * a + add * (1.0 - a), clamp(a + add_a * (1.0 - a), 0.0, 1.0));
}
