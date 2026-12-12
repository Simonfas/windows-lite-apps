//! Compact, font-independent icons drawn with native GDI on demand.
use crate::win::*;

#[derive(Clone, Copy)]
pub enum Icon {
    Add, Close, More, Settings, Search, Back, Check, Notes, Trash,
    Bold, Italic, Underline, Strike, Bullets, Picture,
}

pub const TOOLBAR: [Icon; 6] = [Icon::Bold, Icon::Italic, Icon::Underline,
    Icon::Strike, Icon::Bullets, Icon::Picture];

// A single pen per icon; no heap allocation, font glyphs, or retained bitmaps.
// Shapes use a centered 20-unit grid. Round to the closest device pixel.
pub unsafe fn draw(dc: H, h: H, kind: Icon, x: i32, y: i32, color: u32) {
    let dpi = GetDpiForWindow(h).max(96) as i32;
    let scaled = |v: i32| (v * dpi + v.signum() * 48) / 96;
    let pt = |a: i32, b: i32| Point { x: x + scaled(a), y: y + scaled(b) };
    let thickness = ((dpi * 3 + 96) / 192).max(1);
    let pen = CreatePen(0, thickness, rgb(color));
    if pen == 0 { return; }
    let old_pen = SelectObject(dc, pen);
    let old_brush = SelectObject(dc, GetStockObject(5)); // NULL_BRUSH
    let path = |coords: &[(i32, i32)]| {
        let mut points = [Point { x: 0, y: 0 }; 48];
        for (i, &(a, b)) in coords.iter().enumerate() { points[i] = pt(a,b); }
        Polyline(dc, points.as_ptr(), coords.len() as i32);
    };
    let curve = |coords: &[(i32, i32)]| {
        let mut points = [Point { x: 0, y: 0 }; 16];
        for (i, &(a,b)) in coords.iter().enumerate() { points[i] = pt(a,b); }
        PolyBezier(dc, points.as_ptr(), coords.len() as u32);
    };
    let ring = |a:i32,b:i32,r:i32| {
        let lo=pt(a-r,b-r); let hi=pt(a+r,b+r);
        Ellipse(dc,lo.x,lo.y,hi.x+1,hi.y+1);
    };
    let dot = |a:i32,b:i32| {
        let p=pt(a,b); let d=scaled(3).max(2);
        rounded(dc,rect(p.x-d/2,p.y-d/2,d,d),d,color,color);
    };
    match kind {
        Icon::Add => { path(&[(-7,0),(7,0)]); path(&[(0,-7),(0,7)]); }
        Icon::Close => { path(&[(-6,-6),(6,6)]); path(&[(-6,6),(6,-6)]); }
        Icon::More => { for a in [-6,0,6] { dot(a,0); } }
        Icon::Settings => {
            // Eight-tooth gear, with a circular center rather than a font symbol.
            path(&[(-3,-6),(-1,-7),(-2,-10),(2,-10),(1,-7),(3,-6),(4,-6),(6,-8),(8,-6),(6,-4),(6,-3),(7,-1),(10,-2),(10,2),(7,1),(6,3),(6,4),(8,6),(6,8),(4,6),(3,6),(1,7),(2,10),(-2,10),(-1,7),(-3,6),(-4,6),(-6,8),(-8,6),(-6,4),(-6,3),(-7,1),(-10,2),(-10,-2),(-7,-1),(-6,-3),(-6,-4),(-8,-6),(-6,-8),(-4,-6),(-3,-6)]);
            ring(0,0,3);
        }
        Icon::Search => { ring(-2,-2,5); path(&[(2,2),(7,7)]); }
        Icon::Back => { path(&[(0,-6),(-6,0),(0,6)]); path(&[(-6,0),(8,0)]); }
        Icon::Check => path(&[(-6,0),(-2,4),(7,-5)]),
        Icon::Notes => { path(&[(-8,-5),(8,-5)]); path(&[(-8,0),(5,0)]); path(&[(-8,5),(2,5)]); }
        Icon::Trash => {
            path(&[(-8,-5),(8,-5)]); path(&[(-3,-5),(-3,-8),(3,-8),(3,-5)]);
            path(&[(-6,-5),(-5,8),(5,8),(6,-5)]);
            path(&[(-2,-2),(-2,5)]); path(&[(2,-2),(2,5)]);
        }
        Icon::Bold => {
            path(&[(-5,8),(-5,-8),(1,-8)]);
            curve(&[(1,-8),(8,-8),(8,0),(1,0),(9,0),(9,8),(1,8)]);
            path(&[(1,0),(-5,0)]); path(&[(1,8),(-5,8)]);
        }
        Icon::Italic => { path(&[(-1,-8),(7,-8)]); path(&[(-5,8),(3,8)]); path(&[(3,-8),(-1,8)]); }
        Icon::Underline => {
            path(&[(-6,-8),(-6,0)]);
            curve(&[(-6,0),(-6,7),(6,7),(6,0)]);
            path(&[(6,0),(6,-8)]); path(&[(-7,9),(7,9)]);
        }
        Icon::Strike => {
            // A compact S with a true horizontal strike, not combining marks.
            curve(&[(6,-6),(2,-11),(-7,-8),(-5,-3),(-4,-1),(7,1),(6,5),(5,10),(-4,10),(-7,5)]);
            path(&[(-9,0),(9,0)]);
        }
        Icon::Bullets => { for b in [-6,0,6] { dot(-8,b); path(&[(-3,b),(8,b)]); } }
        Icon::Picture => {
            path(&[(-9,-7),(9,-7),(9,7),(-9,7),(-9,-7)]);
            ring(4,-3,1);
            path(&[(-8,5),(-3,-1),(1,3),(4,0),(8,5)]);
        }
    }
    SelectObject(dc, old_brush);
    SelectObject(dc, old_pen);
    DeleteObject(pen);
}
