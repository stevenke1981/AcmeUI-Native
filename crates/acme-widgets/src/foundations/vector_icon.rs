//! Vector icons (ROADMAP 131): named icons drawn as strokes from an icon
//! set, Lucide by default. Buttons take an [`IconName`] for their leading or
//! trailing icon, and hosts draw it with [`paint_icon`].

use acmeui_core::{Color, Logical, Painter, Point, Rect};

/// Named icon identifiers.
///
/// Non-exhaustive: icon sets grow, so a `match` needs a wildcard arm.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum IconName {
    Check,
    Close,
    Menu,
    ChevronDown,
    ChevronLeft,
    ChevronRight,
    Info,
    Warning,
    Error,
    Success,
    Search,
    Plus,
    Minus,
    Settings,
    User,
    Eye,
    EyeOff,
    Star,
    Folder,
    Clock,
    ArrowUp,
    ArrowDown,
    Calendar,
    Filter,
    Save,
    Edit,
    Share,
    Home,
    Delete,
    ChevronUp,
    Maximize,
    MoreHorizontal,
    MoreVertical,
    Refresh,
    Image,
}

impl IconName {
    /// Every icon name, in declaration order.
    pub const ALL: [IconName; 35] = [
        Self::Check,
        Self::Close,
        Self::Menu,
        Self::ChevronDown,
        Self::ChevronLeft,
        Self::ChevronRight,
        Self::Info,
        Self::Warning,
        Self::Error,
        Self::Success,
        Self::Search,
        Self::Plus,
        Self::Minus,
        Self::Settings,
        Self::User,
        Self::Eye,
        Self::EyeOff,
        Self::Star,
        Self::Folder,
        Self::Clock,
        Self::ArrowUp,
        Self::ArrowDown,
        Self::Calendar,
        Self::Filter,
        Self::Save,
        Self::Edit,
        Self::Share,
        Self::Home,
        Self::Delete,
        Self::ChevronUp,
        Self::Maximize,
        Self::MoreHorizontal,
        Self::MoreVertical,
        Self::Refresh,
        Self::Image,
    ];

    /// A Unicode stand-in for this icon, for plain-text contexts. Widgets
    /// draw the vector icon instead (ROADMAP 131).
    pub fn char(&self) -> &'static str {
        match self {
            Self::Check => "✓",
            Self::Close => "✕",
            Self::Menu => "☰",
            Self::ChevronDown => "▾",
            Self::ChevronLeft => "◂",
            Self::ChevronRight => "▸",
            Self::Info => "ℹ",
            Self::Warning => "⚠",
            Self::Error => "✗",
            Self::Success => "✔",
            Self::Search => "⌕",
            Self::Plus => "+",
            Self::Minus => "−",
            Self::Settings => "⚙",
            Self::User => "👤",
            Self::Eye => "👁",
            Self::EyeOff => "👁‍🗨",
            Self::Star => "★",
            Self::Folder => "📁",
            Self::Clock => "🕐",
            Self::ArrowUp => "↑",
            Self::ArrowDown => "↓",
            Self::Calendar => "📅",
            Self::Filter => "⏷",
            Self::Save => "💾",
            Self::Edit => "✎",
            Self::Share => "⤴",
            Self::Home => "⌂",
            Self::Delete => "🗑",
            Self::ChevronUp => "▴",
            Self::Maximize => "□",
            Self::MoreHorizontal => "⋯",
            Self::MoreVertical => "⋮",
            Self::Refresh => "↻",
            Self::Image => "🖼",
        }
    }

    /// A short English name for assistive technology, used when a control
    /// paints only this icon.
    pub fn accessible_name(&self) -> &'static str {
        match self {
            Self::Check => "Check",
            Self::Close => "Close",
            Self::Menu => "Menu",
            Self::ChevronDown => "Expand",
            Self::ChevronLeft => "Previous",
            Self::ChevronRight => "Next",
            Self::Info => "Information",
            Self::Warning => "Warning",
            Self::Error => "Error",
            Self::Success => "Success",
            Self::Search => "Search",
            Self::Plus => "Add",
            Self::Minus => "Remove",
            Self::Settings => "Settings",
            Self::User => "User",
            Self::Eye => "Show",
            Self::EyeOff => "Hide",
            Self::Star => "Star",
            Self::Folder => "Folder",
            Self::Clock => "Clock",
            Self::ArrowUp => "Up",
            Self::ArrowDown => "Down",
            Self::Calendar => "Calendar",
            Self::Filter => "Filter",
            Self::Save => "Save",
            Self::Edit => "Edit",
            Self::Share => "Share",
            Self::Home => "Home",
            Self::Delete => "Delete",
            Self::ChevronUp => "Collapse",
            Self::Maximize => "Maximize",
            Self::MoreHorizontal => "More",
            Self::MoreVertical => "More",
            Self::Refresh => "Refresh",
            Self::Image => "Image",
        }
    }
}

/// A family of icon drawings. Lucide is the default; a platform template may
/// select another family (such as Fluent) once one is added.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum IconSet {
    /// [Lucide](https://lucide.dev) 1.91.0, ISC licensed.
    #[default]
    Lucide,
}

impl IconSet {
    /// Draw `name` from this set, fitted and centred in `rect`, in `color`.
    /// Strokes scale with the icon and have round caps and joins.
    pub fn paint(
        self,
        name: IconName,
        painter: &mut Painter<'_>,
        rect: Rect<Logical>,
        color: Color,
    ) {
        match self {
            Self::Lucide => paint_shapes(super::lucide::shapes(name), painter, rect, color),
        }
    }
}

/// Draw `name` from the default [`IconSet`], fitted and centred in `rect`.
pub fn paint_icon(painter: &mut Painter<'_>, name: IconName, rect: Rect<Logical>, color: Color) {
    IconSet::default().paint(name, painter, rect, color);
}

/// The side of an icon drawn beside text of `font_size`: 16 px for 14 px text.
pub fn icon_size_for(font_size: f32) -> f32 {
    (font_size * 8.0 / 7.0).round().max(8.0)
}

/// One stroked shape in a 24 x 24 view box with a 2-unit stroke.
#[derive(Clone, Copy, Debug)]
pub(crate) enum IconShape {
    /// An open polyline with round caps.
    Line(&'static [[f32; 2]]),
    /// A closed polyline.
    Closed(&'static [[f32; 2]]),
    /// A circle stroked along `radius`.
    Ring { center: [f32; 2], radius: f32 },
}

/// A corner sharper than about 20 degrees gets a round join.
const SHARP_JOIN_COS: f32 = 0.94;

fn is_sharp(points: &[[f32; 2]], i: usize, closed: bool) -> bool {
    let n = points.len();
    if n < 3 || (!closed && (i == 0 || i == n - 1)) {
        return false;
    }
    let prev = points[(i + n - 1) % n];
    let next = points[(i + 1) % n];
    let p = points[i];
    let (ax, ay) = (p[0] - prev[0], p[1] - prev[1]);
    let (bx, by) = (next[0] - p[0], next[1] - p[1]);
    let lengths = (ax * ax + ay * ay).sqrt() * (bx * bx + by * by).sqrt();
    lengths > 1e-6 && (ax * bx + ay * by) / lengths < SHARP_JOIN_COS
}

fn paint_shapes(
    shapes: &[IconShape],
    painter: &mut Painter<'_>,
    rect: Rect<Logical>,
    color: Color,
) {
    let (width, height) = (rect.size.width.get(), rect.size.height.get());
    let side = width.min(height);
    // NaN sizes and colours draw nothing, like empty ones.
    if side.is_nan() || side <= 0.0 || color.a.is_nan() || color.a <= 0.0 {
        return;
    }
    let scale = side / 24.0;
    let x0 = rect.origin.x.get() + (width - side) * 0.5;
    let y0 = rect.origin.y.get() + (height - side) * 0.5;
    let stroke = 2.0 * scale;
    let at = |p: [f32; 2]| Point::new(x0 + p[0] * scale, y0 + p[1] * scale);
    // Strokes, caps and joins overlap; a translucent icon composites once.
    let translucent = color.a < 1.0;
    let ink = Color { a: 1.0, ..color };
    if translucent {
        painter.push_layer(color.a);
    }
    for shape in shapes {
        match *shape {
            IconShape::Ring { center, radius } => {
                painter.ring(at(center), (radius + 1.0) * scale, stroke, ink);
            }
            IconShape::Line(points) | IconShape::Closed(points) => {
                let closed = matches!(shape, IconShape::Closed(_));
                let mapped: Vec<Point<Logical>> = points.iter().map(|p| at(*p)).collect();
                if closed {
                    painter.polygon_outline(&mapped, stroke, ink);
                } else {
                    painter.polyline(&mapped, stroke, ink);
                }
                for (i, point) in points.iter().enumerate() {
                    let cap = !closed && (i == 0 || i + 1 == points.len());
                    if cap || is_sharp(points, i, closed) {
                        painter.circle(at(*point), stroke * 0.5, ink);
                    }
                }
            }
        }
    }
    if translucent {
        painter.pop_layer();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use acmeui_core::DrawCommand;

    fn painted(name: IconName, rect: Rect<Logical>, color: Color) -> Vec<DrawCommand> {
        let mut painter = Painter::new();
        paint_icon(&mut painter, name, rect, color);
        painter.finish().commands().to_vec()
    }

    /// The geometry's bounds: `(min_x, min_y, max_x, max_y)`.
    fn bounds(commands: &[DrawCommand]) -> (f32, f32, f32, f32) {
        let mut b = (f32::MAX, f32::MAX, f32::MIN, f32::MIN);
        let mut add = |x: f32, y: f32| {
            b = (b.0.min(x), b.1.min(y), b.2.max(x), b.3.max(y));
        };
        for command in commands {
            match command {
                DrawCommand::Quad(q) => {
                    add(q.rect.origin.x.get(), q.rect.origin.y.get());
                    add(
                        q.rect.origin.x.get() + q.rect.size.width.get(),
                        q.rect.origin.y.get() + q.rect.size.height.get(),
                    );
                }
                DrawCommand::Mesh { triangles, .. } => {
                    for p in triangles.iter().flatten() {
                        add(p.x.get(), p.y.get());
                    }
                }
                _ => {}
            }
        }
        b
    }

    /// ROADMAP 131: every icon draws strokes inside its square, at any size,
    /// and each draws something different.
    #[test]
    fn every_icon_draws_inside_its_square() {
        let ink = Color::rgba(0.1, 0.2, 0.3, 1.0);
        let mut seen = Vec::new();
        for name in IconName::ALL {
            for side in [16.0, 24.0, 48.0] {
                let commands = painted(name, Rect::new(10.0, 20.0, side, side), ink);
                assert!(!commands.is_empty(), "{name:?} draws");
                let (x0, y0, x1, y1) = bounds(&commands);
                let slack = side / 24.0 * 0.05;
                assert!(
                    x0 >= 10.0 - slack && y0 >= 20.0 - slack,
                    "{name:?} at {side}: {x0} {y0}"
                );
                assert!(
                    x1 <= 10.0 + side + slack && y1 <= 20.0 + side + slack,
                    "{name:?} at {side}: {x1} {y1}"
                );
            }
            let commands = format!("{:?}", painted(name, Rect::new(0.0, 0.0, 24.0, 24.0), ink));
            assert!(
                !seen.contains(&commands),
                "{name:?} duplicates another icon"
            );
            seen.push(commands);
        }
    }

    /// The icon is centred in a non-square rect, and nothing is drawn for an
    /// empty rect or a transparent colour.
    #[test]
    fn icons_centre_in_wide_rects_and_skip_empty_ones() {
        let ink = Color::rgba(0.0, 0.0, 0.0, 1.0);
        let wide = painted(IconName::Plus, Rect::new(0.0, 0.0, 72.0, 24.0), ink);
        let (x0, _, x1, _) = bounds(&wide);
        assert!((x0 + x1 - 72.0).abs() < 0.01, "centred: {x0} {x1}");
        assert!(painted(IconName::Plus, Rect::new(0.0, 0.0, 0.0, 24.0), ink).is_empty());
        let clear = Color::rgba(0.0, 0.0, 0.0, 0.0);
        assert!(painted(IconName::Plus, Rect::new(0.0, 0.0, 24.0, 24.0), clear).is_empty());
    }

    /// A translucent icon composites once: opaque strokes inside one layer.
    #[test]
    fn translucent_icons_draw_opaque_strokes_in_one_layer() {
        let commands = painted(
            IconName::Check,
            Rect::new(0.0, 0.0, 24.0, 24.0),
            Color::rgba(0.0, 0.0, 0.0, 0.5),
        );
        let layers = commands
            .iter()
            .filter(|c| matches!(c, DrawCommand::BeginLayer(_)))
            .count();
        assert_eq!(layers, 1, "{commands:?}");
        assert!(commands.iter().all(|c| match c {
            DrawCommand::Quad(q) => q.color.a == 1.0,
            DrawCommand::Mesh { color, .. } => color.a == 1.0,
            _ => true,
        }));
    }

    /// Open strokes have round caps: Lucide's minus runs from 5 to 19, so its
    /// ink spans 4 to 20 with a 2-unit stroke.
    #[test]
    fn open_strokes_have_round_caps() {
        let ink = Color::rgba(0.0, 0.0, 0.0, 1.0);
        let (x0, y0, x1, y1) = bounds(&painted(
            IconName::Minus,
            Rect::new(0.0, 0.0, 24.0, 24.0),
            ink,
        ));
        assert!(
            (x0 - 4.0).abs() < 0.01 && (x1 - 20.0).abs() < 0.01,
            "{x0} {x1}"
        );
        assert!(
            (y0 - 11.0).abs() < 0.01 && (y1 - 13.0).abs() < 0.01,
            "{y0} {y1}"
        );
    }

    #[test]
    fn icon_size_follows_the_label_size() {
        assert_eq!(icon_size_for(14.0), 16.0);
        assert_eq!(icon_size_for(13.0), 15.0);
        assert_eq!(icon_size_for(2.0), 8.0);
    }
}
