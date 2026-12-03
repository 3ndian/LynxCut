struct Params {
    twist: f32,
    width: f32,
    height: f32,
    rotation: f32,
    softness: f32,
    x: f32,
    y: f32,
}

// One oval of the picture twisted round its middle. The oval is `width` by
// `height` percent of the frame, turned by `rotation`, centred on `x`, `y`.
// Each point inside it draws from a point turned round the middle by
// `twist` degrees, all of them at softness 0 and less and less towards the
// rim as softness goes up. The turn keeps a point's distance from the
// middle in the oval's own units, so every point still draws from inside
// the oval, and out past the rim, and near the frame's own edge, the
// picture is untouched.
fn effect(uv: vec2<f32>) -> vec4<f32> {
    let size = frame.size;
    let centre = vec2<f32>(params.x, params.y) / 100.0;
    let d = (uv - centre) * size;
    let a = radians(params.rotation);
    let ca = cos(a);
    let sa = sin(a);
    let local = vec2<f32>(ca * d.x + sa * d.y, -sa * d.x + ca * d.y);
    let radii = max(vec2<f32>(params.width * size.x, params.height * size.y) / 200.0, vec2<f32>(1.0));
    let e = local / radii;
    let r = length(e);
    let soft = max(params.softness / 100.0, 0.001);
    let w = 1.0 - smoothstep(1.0 - soft, 1.0, r);
    let edge = min(min(uv.x, 1.0 - uv.x), min(uv.y, 1.0 - uv.y));
    let fade = smoothstep(0.0, 0.06, edge);
    let t = radians(params.twist) * w * fade;
    let ct = cos(t);
    let st = sin(t);
    let turned = vec2<f32>(ct * e.x - st * e.y, st * e.x + ct * e.y);
    let src_local = turned * radii;
    let back = vec2<f32>(ca * src_local.x - sa * src_local.y, sa * src_local.x + ca * src_local.y);
    return sample(centre + back / size);
}
