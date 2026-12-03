struct Params {
    stretch: f32,
    axis: f32,
    position: f32,
    direction: f32,
    mode: f32,
    band_width: f32,
    band_position: f32,
    band_softness: f32,
}

// Where along the way a point of the picture is drawn from, `s` being how
// far past the line it is, 0 at the line. Within `len` of the line it draws
// from the line itself, so the line's pixels are repeated; past that it
// draws from `len` nearer the line when pushing, or from where it is when
// covering.
fn pull(s: f32, len: f32, push: bool) -> f32 {
    if (s < len) {
        return 0.0;
    }
    if (push) {
        return s - len;
    }
    return s;
}

fn effect(uv: vec2<f32>) -> vec4<f32> {
    let vertical = params.axis > 0.5;
    // `across` runs at right angles to the line, `along` the way it runs.
    let across = select(uv.y, uv.x, vertical);
    let along = select(uv.x, uv.y, vertical);
    let line = params.position / 100.0;
    let len = params.stretch / 100.0;
    let push = params.mode < 0.5;
    var drawn = across;
    if (params.direction > 1.5) {
        // Both ways: each side gives way by half.
        if (across >= line) {
            drawn = line + pull(across - line, len * 0.5, push);
        } else {
            drawn = line - pull(line - across, len * 0.5, push);
        }
    } else if (params.direction > 0.5) {
        if (across <= line) {
            drawn = line - pull(line - across, len, push);
        }
    } else {
        if (across >= line) {
            drawn = line + pull(across - line, len, push);
        }
    }
    drawn = clamp(drawn, 0.0, 1.0);
    let moved = select(vec2<f32>(along, drawn), vec2<f32>(drawn, along), vertical);
    // Only a stretch of the line may be stretched, its ends feathered.
    let half_band = select(params.band_width / 200.0, 10.0, params.band_width >= 99.5);
    let feather = params.band_softness / 100.0 * half_band;
    let inside = 1.0 - smoothstep(half_band - feather - 0.0001, half_band, abs(along - params.band_position / 100.0));
    return mix(sample(uv), sample(moved), inside);
}
