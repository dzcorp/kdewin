#version 140

uniform mat4 modelViewProjectionMatrix;
uniform sampler2D popupUnit;
uniform bool keyOpaque;
uniform vec4 bodyUv; // (u0, v0, uSpan, vSpan) of frameGeometry inside expandedGeometry
uniform bool linearSpace;

in vec2 position;
in vec2 texcoord;

out vec2 uv;
flat out vec4 bg;

const int Grid = 6;
const float Coverage = 0.3;
const float TranslucentMinAlpha = 0.45;
const float DominanceOpaque = 0.45;
const float DominanceTranslucent = 0.25;

vec3 toSrgb(vec3 c)
{
    vec3 v = max(c, vec3(0.0));
    vec3 lo = v * 12.92;
    vec3 hi = 1.055 * pow(v, vec3(1.0 / 2.4)) - 0.055;
    return mix(lo, hi, step(vec3(0.0031308), v));
}

// Premultiplied sRGB background: the mode of solid samples inside the popup body (excluding drop shadows),
// or zero (popup drawn untouched) unless it dominates as in menus. Computed once per triangle on the provoking
// vertex (GLES 3.0+ LAST_VERTEX_CONVENTION, with VBO offset 6 divisible by 3).
vec4 background()
{
    vec4 s[Grid * Grid];
    int solid = 0;
    for (int i = 0; i < Grid * Grid; ++i) {
        vec2 g = (vec2(i % Grid, i / Grid) + 0.5) / float(Grid);
        vec4 c = textureLod(popupUnit, bodyUv.xy + g * bodyUv.zw, 0.0);
        if (c.a >= Coverage) {
            if (linearSpace) {
                vec3 unp = c.rgb / c.a;
                c.rgb = toSrgb(unp) * c.a;
            }
            s[solid++] = c;
        }
    }
    if (solid < 2) {
        return vec4(0.0);
    }
    vec4 best = vec4(0.0);
    int votes = 0;
    for (int i = 0; i < solid; ++i) {
        int n = 0;
        vec4 acc = vec4(0.0);
        for (int j = 0; j < solid; ++j) {
            vec4 d = abs(s[i] - s[j]);
            if (max(max(d.r, d.g), max(d.b, d.a)) < 0.02) {
                ++n;
                acc += s[j];
            }
        }
        if (n > votes) {
            votes = n;
            best = acc / float(n);
        }
    }
    bool translucent = best.a >= TranslucentMinAlpha && best.a < 0.99;
    float dominance = translucent ? DominanceTranslucent : DominanceOpaque;
    bool keyed = float(votes) >= dominance * float(solid) && votes > 1 && (keyOpaque || translucent);
    return keyed ? best : vec4(0.0);
}

void main(void)
{
    gl_Position = modelViewProjectionMatrix * vec4(position, 0.0, 1.0);
    uv = texcoord;
    bg = (gl_VertexID % 3 == 2) ? background() : vec4(0.0);
}
