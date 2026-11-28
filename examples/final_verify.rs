use tiny_skia::*;

fn main() {
    for w in [96u32, 192u32] {
        let h = 1u32;
        let mut paint = Paint::default();
        paint.anti_alias = false;
        paint.shader = LinearGradient::new(
            Point::from_xy(0.0, 0.0),
            Point::from_xy(w as f32, 0.0),
            vec![
                GradientStop::new(0.0, Color::from_rgba8(255, 0, 0, 255)),
                GradientStop::new(0.5, Color::from_rgba8(0, 0, 0, 0)),
                GradientStop::new(1.0, Color::from_rgba8(0, 0, 255, 255)),
            ],
            SpreadMode::Pad,
            Transform::identity(),
        ).unwrap();

        let path = PathBuilder::from_rect(Rect::from_ltrb(0.0, 0.0, w as f32, h as f32).unwrap());
        let mut pixmap = Pixmap::new(w, h).unwrap();
        pixmap.fill_path(&path, &paint, FillRule::Winding, Transform::identity(), None);

        let mid = (w / 2) as usize;
        println!("=== Width {}px ===", w);
        println!("Boundary t=0.500000 falls between pixels:");
        let t_boundary = 0.5 * w as f32 - 0.5;
        println!("  exact x = {:.1} (between pixel {} and {})", t_boundary, t_boundary.floor() as i32, t_boundary.ceil() as i32);
        
        println!("Pixel colors near boundary:");
        for x in mid.saturating_sub(4)..(mid+5).min(w as usize) {
            let p = pixmap.pixel(x as u32, 0).unwrap();
            let t = (x as f32 + 0.5) / w as f32;
            let interval = if t < 0.5 { "red→clear" } else if t < 1.0 { "clear→blue" } else { "blue" };
            // Resampling count = 1 (no AA, single sample per pixel at pixel center)
            println!("  x={:3}  t={:.6}  {:>11}  rgba({:3},{:3},{:3},{:3})  premul=({:.6},{:.6},{:.6},{:.6})  samples=1",
                x, t, interval,
                p.red(), p.green(), p.blue(), p.alpha(),
                p.red() as f32 / 255.0, p.green() as f32 / 255.0, p.blue() as f32 / 255.0, p.alpha() as f32 / 255.0,
            );
        }
        println!();
    }
}
