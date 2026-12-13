// Vertices are clipped to the active fractional clip and mapped into the mask.
@vertex fn vs_main(@location(0) position: vec2<f32>) -> @builtin(position) vec4<f32> {
    return vec4(position, 0., 1.);
}

@fragment fn fs_main() -> @location(0) vec4<f32> {
    return vec4(1.);
}
