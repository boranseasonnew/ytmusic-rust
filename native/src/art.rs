use eframe::egui::*;
pub fn cover(ctx: &Context) -> TextureHandle {
    let n = 512;
    let mut pixels = Vec::new();
    for j in 0..n {
        for i in 0..n {
            let x = i as f32 / n as f32 - 0.5;
            let y = j as f32 / n as f32 - 0.5;
            let d = (x * x + y * y).sqrt();
            let a = y.atan2(x);
            let wave = (6. * a + 12. * d).sin() * 0.035 + (3. * a - 23. * d).cos() * 0.078;
            let f = d + wave;
            let glow = (-((f - 0.28) * 9.).powi(2)).exp();
            let threads = ((f * 520. + (a * 8.).cos() * 4.).sin() * 0.5 + 0.5).powi(5);
            let v = glow * (0.52 + threads * 0.64);
            let warm = 0.5 + (a + 0.7).sin() * 0.5;
            let grain = ((i * 127 + j * 1331 + i * j * 997) % 43) as f32 / 4.;
            pixels.extend([
                (7. + grain + v * (55. + 222. * warm)) as u8,
                (9. + grain + v * (182. - 91. * warm)) as u8,
                (35. + grain + v * (275. - 170. * warm)) as u8,
            ]);
        }
    }
    ctx.load_texture(
        "afterglow",
        ColorImage::from_rgb([n, n], &pixels),
        TextureOptions::LINEAR,
    )
}
pub fn background(p: &Painter, r: Rect, t: f32, colors: [[f32; 3]; 2], alpha: u8) {
    let mut mesh = Mesh::default();
    let n = 16u32;
    for j in 0..=n {
        for i in 0..=n {
            let uv = vec2(i as f32 / n as f32, j as f32 / n as f32);
            let a = (-6. * (uv - vec2(0.25 + 0.1 * t.sin(), 0.31)).length_sq()).exp();
            let b = (-7. * (uv - vec2(0.67, 0.78 + 0.14 * t.cos())).length_sq()).exp();
            mesh.colored_vertex(
                r.min + r.size() * uv,
                Color32::from_rgba_unmultiplied(
                    (11. + colors[0][0] * a + colors[1][0] * b) as u8,
                    (12. + colors[0][1] * a + colors[1][1] * b) as u8,
                    (24. + colors[0][2] * a + colors[1][2] * b) as u8,
                    alpha,
                ),
            );
            if i < n && j < n {
                let k = j * (n + 1) + i;
                mesh.add_triangle(k, k + 1, k + n + 1);
                mesh.add_triangle(k + 1, k + n + 1, k + n + 2)
            }
        }
    }
    p.add(mesh);
}
