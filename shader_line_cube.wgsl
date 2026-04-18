@vertex
fn vs_main(@location(0) in_pos: vec2f) -> @builtin(position) vec4f {
    return vec4f(in_pos, 0.0, 1.0);
}

@fragment
fn fs_main() -> @location(0) vec4f {
    return vec4f(1.0, 1.0, 1.0, 1.0);
}
