// The old picture of a tile that is resized, over its surface: the snapshot `win` that the
// core took of the surface before the client was asked for the new size, drawn over the whole node
// and faded with the opacity of the node. The snapshot has premultiplied alpha.
precision highp float;
uniform sampler2D win;
uniform float alpha;
varying vec2 v_uv;

void main() {
    gl_FragColor = texture2D(win, v_uv) * alpha;
}
