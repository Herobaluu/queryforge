use eframe::egui::{self, Color32, Painter, Pos2, Rect, Shape, Stroke, Vec2};

/// Triángulo de "ejecutar" dibujado directamente, sin fuentes de iconos.
pub fn play(painter: &Painter, rect: Rect, color: Color32) {
    let c = rect.center();
    let s = rect.height() * 0.35;
    let points = vec![
        Pos2::new(c.x - s * 0.6, c.y - s),
        Pos2::new(c.x - s * 0.6, c.y + s),
        Pos2::new(c.x + s, c.y),
    ];
    painter.add(Shape::convex_polygon(points, color, Stroke::NONE));
}

/// Lupa dibujada con un círculo y una línea.
pub fn search(painter: &Painter, rect: Rect, color: Color32) {
    let size = rect.height().min(rect.width()) * 0.7;
    let center = rect.center() - Vec2::splat(size * 0.1);
    let radius = size * 0.35;
    let stroke = Stroke::new(1.5, color);
    painter.circle_stroke(center, radius, stroke);
    let offset = radius * std::f32::consts::FRAC_1_SQRT_2;
    painter.line_segment(
        [
            center + Vec2::new(offset, offset),
            center + Vec2::new(size * 0.5, size * 0.5),
        ],
        stroke,
    );
}

/// Punto de estado (indicador de conexión).
pub fn status_dot(painter: &Painter, center: Pos2, radius: f32, color: Color32) {
    painter.circle_filled(center, radius, color);
}

/// Cruz de cierre dibujada con dos líneas.
pub fn close(painter: &Painter, rect: Rect, color: Color32) {
    let r = rect.shrink(rect.width() * 0.3);
    let stroke = Stroke::new(1.5, color);
    painter.line_segment([r.left_top(), r.right_bottom()], stroke);
    painter.line_segment([r.right_top(), r.left_bottom()], stroke);
}