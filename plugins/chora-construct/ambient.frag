// The wallpaper behind a cylinder (dm-14): the desktop of a face, blurred
// by a Gaussian of 9x9 taps over `spread` of its width, into a small node
// that the scene stretches over the view.
precision mediump float;

uniform sampler2D win;
uniform float alpha;
uniform float spread;
varying vec2 v_uv;

void main() {
    vec4 sum = vec4(0.0);
    float total = 0.0;
    for (int i = -4; i <= 4; i++) {
        for (int j = -4; j <= 4; j++) {
            vec2 o = vec2(float(i), float(j)) / 4.0;
            float w = exp(-2.0 * dot(o, o));
            vec2 at = clamp(v_uv + o * vec2(spread, spread * 1.6), 0.0, 1.0);
            sum += texture2D(win, at) * w;
            total += w;
        }
    }
    gl_FragColor = sum / total * alpha;
}
