struct Params {
    strength: f32,
    width: f32,
    height: f32,
    rotation: f32,
    softness: f32,
    x: f32,
    y: f32,
}

// One oval of the picture swelled (or, with a negative strength, sunk). The
// oval is `width` by `height` percent of the frame, turned by `rotation`,
// centred on `x`, `y`. Inside it each point draws from a little nearer the
// middle, by an amount that is the same all through at softness 0 - a hard
// cut-out - and that fades to nothing at the rim as softness goes up. Out
// past the rim, and near the frame's own edge, the picture is untouched, so
// the bulge fades there instead of tearing.
fn effect(uv: vec2<f32>) -> vec4<f32> {
    let size = frame.size;
    let centre = vec2<f32>(params.x, params.y) / 100.0;
    let d = (uv - centre) * size;
    let a = radians(params.rotation);
    let ca = cos(a);
    let sa = sin(a);
    // Into the oval's own axes, then in units where its rim is 1.
    let local = vec2<f32>(ca * d.x + sa * d.y, -sa * d.x + ca * d.y);
    let radii = max(vec2<f32>(params.width * size.x, params.height * size.y) / 200.0, vec2<f32>(1.0));
    let e = local / radii;
    let r = length(e);
    let soft = max(params.softness / 100.0, 0.001);
    // The fade runs from where full strength ends (the grip's place: the
    // middle at 100) out to the rim. Up to half softness it is the plain
    // rim-edged fade this effect always had; past half the reach grows
    // beyond the rim, to three times past it at 100, so the slider's whole
    // range is still the grip's whole range.
    let t = min(soft, 1.0);
    let inner = 1.0 - t;
    let extra = max(t - 0.5, 0.0);
    let outer = max(1.0 + 8.0 * extra * extra, inner + 0.001);
    let w = 1.0 - smoothstep(inner, outer, r);
    let edge = min(min(uv.x, 1.0 - uv.x), min(uv.y, 1.0 - uv.y));
    let fade = smoothstep(0.0, 0.06, edge);
    // A swell pulls each point from nearer the middle. Up to 100 it is the
    // plain straight pull the effect always had (100 is five times the size
    // at the centre); past 100 it keeps growing without turning inside out.
    // A sink pushes points outwards.
    let amount = w * fade;
    var scale = 1.0;
    if (params.strength >= 0.0) {
        let base = 1.0 - min(params.strength, 100.0) / 100.0 * 0.8 * amount;
        let over = max(params.strength - 100.0, 0.0) / 100.0;
        scale = base / (1.0 + over * 4.0 * amount);
    } else {
        scale = 1.0 + (-params.strength) / 100.0 * 0.8 * amount;
    }
    let src_local = e * scale * radii;
    let back = vec2<f32>(ca * src_local.x - sa * src_local.y, sa * src_local.x + ca * src_local.y);
    return sample(centre + back / size);
}
