// The fire of a pane (dm-3): the pane catches fire at its edges, a flame
// front driven by noise eats inward with an ember edge, scorch before it
// and tongues of flame behind it; a warm glow lights the space around
// the pane while it burns; sparks rise; what burnt leaves grey ash that
// drifts up and fades. The node is the pane with a margin on each side,
// in the plane of the pane; `progress` (0 to 1) is the only clock, so a
// recording steps it frame by frame.
precision highp float;
uniform sampler2D win;
uniform float progress;
uniform vec2 size;
uniform float margin;
uniform float seed;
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

// How far the front has passed a point of the pane, in progress: less
// than 0 while it is paper, more while it burns and after. The edges
// light first, the lower ones a little before the upper.
float passed(vec2 p, float rough) {
    float side = min(size.x, size.y);
    float edge = min(min(p.x, size.x - p.x), min(p.y, size.y - p.y));
    float reach = clamp(edge / (0.5 * side), 0.0, 1.0);
    float climb = 0.18 * (1.0 - p.y / size.y);
    return progress - 0.06 - 0.77 * max(reach + rough * 0.42 + climb, 0.0);
}

// How far a point lies from the paper that is left, with the front taken
// as a smooth rectangle that shrinks: the light of the fire falls from it.
float from_paper(vec2 p) {
    float side = min(size.x, size.y);
    float gone = clamp((progress - 0.12) / 0.77, 0.0, 1.0) * 0.5 * side;
    vec2 d = abs(p - 0.5 * size) - (0.5 * size - gone);
    return length(max(d, 0.0));
}

// How far the front has passed a point, for the flames: the noise of the
// front in one octave. It grows on beyond an edge of the pane that burns,
// so that the edge is a front like any other.
float burnt(vec2 p) {
    vec2 on = clamp(p, vec2(0.0), size);
    float rough = noise(on / size * vec2(5.0, 4.0) + seed) * 0.62 - 0.32;
    float s = passed(on, rough);
    return s + 3.0 * length(p - on) / min(size.x, size.y) * smoothstep(0.0, 0.01, s);
}

// The flames that stand on the front. A look down from the point finds the
// burning edge below it, between two steps where they lie on both sides of
// it, so that a flame has no layers; it shows while the edge is nearer
// than the flame is high there, which changes along the edge and in time,
// grows from nothing where the edge of the pane has just caught, and sinks
// as the last of the paper goes.
float tongues(vec2 p, float t) {
    float side = min(size.x, size.y);
    float height = side * 0.26;
    vec2 at = p / side;
    float sway = (noise(vec2(at.x * 6.0, at.y * 7.0 + t * 1.6)) - 0.5) * 0.1 * side;
    float lit = 0.0;
    float before = burnt(p);
    for (int i = 1; i <= 6; i++) {
        float up = float(i) / 6.0;
        float now = burnt(p + vec2(sway * up, up * height));
        float k = before == now ? 0.0 : clamp((0.012 - before) / (now - before), 0.0, 1.0);
        float off = mix(before, now, k) - 0.012;
        before = now;
        if (off < -0.003 || off > 0.03) {
            continue;
        }
        float root = up - (1.0 - k) / 6.0;
        vec2 foot = p + vec2(sway, height) * root;
        float beside = length(foot - clamp(foot, vec2(0.0), size)) / side;
        float burns = 1.0 - smoothstep(0.0, off < 0.0 ? 0.003 : 0.03, abs(off));
        burns *= 1.0 - smoothstep(0.004, 0.02, beside);
        float x = foot.x / side;
        float tall = noise(vec2(x * 11.0, t * 1.1 + seed)) * 0.65
            + noise(vec2(x * 27.0, t * 2.1 - seed)) * 0.45;
        float caught = burnt(vec2(foot.x, foot.y < 0.5 * size.y ? 0.0 : size.y));
        tall *= smoothstep(0.0, 0.07, caught) * (1.0 - smoothstep(0.7, 0.86, progress));
        lit = max(lit, burns * smoothstep(0.0, 0.4, tall * tall * 1.06 - root));
    }
    if (lit == 0.0) {
        return 0.0;
    }
    float body = fbm(vec2(at.x * 22.0, at.y * 8.0 + t * 2.4) + seed);
    return lit * smoothstep(0.1, 0.75, body * (0.55 + 0.75 * lit));
}

void main() {
    vec2 outer = size + 2.0 * margin;
    vec2 p = v_uv * outer - margin;
    vec2 q = p / size;
    float side = min(size.x, size.y);
    bool inside = q.x >= 0.0 && q.x <= 1.0 && q.y >= 0.0 && q.y <= 1.0;
    float t = progress * 9.0;

    float heat = smoothstep(0.0, 0.12, progress) * (1.0 - smoothstep(0.9, 1.0, progress));
    float flicker = 0.82 + 0.18 * noise(vec2(t * 2.3, seed));

    vec3 rgb = vec3(0.0);
    float a = 0.0;

    if (inside) {
        float s = passed(p, fbm(q * vec2(5.0, 4.0) + seed) - 0.5);
        float fray = (noise(p / side * 70.0) - 0.5) * 0.012;
        s += fray;

        vec4 c = texture2D(win, q);
        vec3 base = c.a > 0.0 ? c.rgb / c.a : vec3(0.0);
        float brown = smoothstep(-0.13, -0.03, s);
        float black = smoothstep(-0.035, -0.006, s);
        rgb = mix(base, base * vec3(0.62, 0.4, 0.2), brown);
        rgb = mix(rgb, vec3(0.06, 0.035, 0.025), black);
        rgb += base * vec3(0.5, 0.2, 0.04) * heat * flicker * exp(-max(-s, 0.0) * 14.0) * 0.5;

        float ember = 1.0 - smoothstep(0.0, 0.009, abs(s));
        ember *= 0.55 + 0.45 * noise(p / side * 34.0 + vec2(0.0, t));
        rgb = mix(rgb, flame(0.45 + 0.5 * ember), ember);
        a = c.a * (1.0 - smoothstep(0.004, 0.012, s));

        float rise = max(s, 0.0);
        float drift = fbm(p / side * 30.0 + vec2(sin(t * 0.7) * 0.6, rise * 22.0));
        float ash = smoothstep(0.62, 0.74, drift) * smoothstep(0.0, 0.02, s);
        ash *= 1.0 - smoothstep(0.05, 0.3, s);
        vec3 grey = mix(vec3(0.16, 0.15, 0.15), vec3(0.46, 0.44, 0.42), noise(p / side * 90.0));
        float glowing = smoothstep(0.7, 0.8, drift) * (1.0 - smoothstep(0.02, 0.14, s));
        grey = mix(grey, vec3(1.0, 0.4, 0.08), glowing);
        rgb = mix(rgb, grey, ash * (1.0 - a));
        a = max(a, ash * 0.85);
    }

    float out_d = from_paper(p);
    float fire = heat > 0.0 && out_d < 0.45 * side ? tongues(p, t) : 0.0;
    float shows = smoothstep(0.04, 0.5, fire) * heat;
    rgb = mix(rgb, flame(fire * flicker * 1.15 * heat), shows);
    a = max(a, shows);

    float fall = clamp(1.0 - out_d / margin, 0.0, 1.0);
    float sway = 0.65 + 0.35 * fbm(p / side * 3.0 + vec2(0.0, t * 0.35));
    float ring = heat * flicker * fall * fall * sway;
    ring *= smoothstep(0.0, 0.1, out_d / side + 0.04);
    vec3 add = vec3(1.0, 0.5, 0.15) * ring * 0.75;
    float add_a = ring * 0.55;

    vec2 e = min(p + margin, size + margin - p);
    float rim = smoothstep(0.0, 0.5 * margin, min(e.x, e.y));
    float up = sparks(p, side * 0.07, 2.2, t) + sparks(p + 31.0, side * 0.045, 3.1, t);
    float fade = heat * smoothstep(1.3 * margin, 0.0, out_d) * rim;
    add += flame(0.8) * up * fade;
    add_a += up * fade * 0.6;

    float late = smoothstep(0.25, 0.5, progress) * (1.0 - smoothstep(0.93, 1.0, progress));
    vec2 ap = p + vec2(sin(p.y / side * 5.0 + t) * 0.03 * side, progress * side * 0.5);
    float flake = late > 0.0 ? smoothstep(0.8, 0.9, fbm(ap / (side * 0.012))) : 0.0;
    float ash_up = flake * late * smoothstep(1.4 * margin, 0.0, out_d) * rim * 0.7;
    rgb = mix(rgb, vec3(0.45, 0.43, 0.41), ash_up * (1.0 - a));
    a = max(a, ash_up * 0.75);

    a = clamp(a, 0.0, 1.0);
    gl_FragColor = vec4(rgb * a + add * (1.0 - a), clamp(a + add_a * (1.0 - a), 0.0, 1.0));
}
