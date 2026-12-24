@fragment
fn fs_main(input: A2DVertexOutput) -> @location(0) vec4<f32> {
    let base = textureSample(texture0, sampler0, input.uv);
    let detail = textureSample(extra_texture, extra_sampler, input.uv);
    let pulse = 0.65 + 0.35 * sin(a2d.values[0].x);
    let tint = a2d.values[1];
    let rgb = mix(base.rgb, detail.rgb, 0.2) * tint.rgb * pulse;
    return vec4<f32>(rgb * input.color.rgb, base.a * input.color.a * tint.a);
}
