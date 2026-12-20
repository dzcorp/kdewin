#version 140

uniform mat4 modelViewProjectionMatrix;
uniform sampler2D popupUnit;
uniform bool keyOpaque;

in vec2 position;
in vec2 texcoord;

out vec2 uv;
flat out vec4 bg;

const int Grid = 8;
const float Coverage = 0.3;
const float DominanceOpaque = 0.45;
const float DominanceTranslucent = 0.20;

// Premultiplied background: the colour most solid grid samples share, or zero (popup drawn untouched) unless it
// dominates as in menus; keying cards or web content would punch holes where they resemble the background.
// Translucent menus (e.g. Gecko/GTK alpha backgrounds) already opt in via alpha, so they tolerate denser labels
// and hovered rows without dropping the blur. Constant per popup, so found per vertex.
vec4 background()
{
    vec4 s[Grid * Grid];
    int solid = 0;
    for (int i = 0; i < Grid * Grid; ++i) {
        vec4 c = textureLod(popupUnit, (vec2(i % Grid, i / Grid) + 0.5) / float(Grid), 0.0);
        if (c.a >= Coverage) {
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
        for (int j = 0; j < solid; ++j) {
            vec4 d = abs(s[i] - s[j]);
            n += int(max(max(d.r, d.g), max(d.b, d.a)) < 0.02);
        }
        if (n > votes) {
            votes = n;
            best = s[i];
            if (votes * 2 > solid) {
                break;
            }
        }
    }
    bool translucent = best.a < 0.99;
    float dominance = translucent ? DominanceTranslucent : DominanceOpaque;
    bool keyed = float(votes) >= dominance * float(solid) && votes > 1 && (keyOpaque || translucent);
    return keyed ? best : vec4(0.0);
}

void main(void)
{
    gl_Position = modelViewProjectionMatrix * vec4(position, 0.0, 1.0);
    uv = texcoord;
    bg = background();
}
