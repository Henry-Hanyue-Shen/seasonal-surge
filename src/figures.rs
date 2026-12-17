//! Monochrome Plotters SVG figures converted to PDF with system fonts.
use crate::{io, maps};
use anyhow::Result;
use plotters::{
    coord::Shift,
    prelude::*,
    style::text_anchor::{HPos, Pos, VPos},
};
use serde_json::Value;
use std::{fs, path::Path};
type Canvas<'a> = DrawingArea<SVGBackend<'a>, Shift>;
// Plotters emits font-size/1.24. At a 1000-unit canvas printed 396 pt wide,
// sizes 22 and 26 give 7.026 pt body text and 8.303 pt axis labels.
const BODY: u32 = 22;
const AXIS: u32 = 26;
const PANEL_LETTER: u32 = 28;
fn figure_size(name: &str) -> (f32, f32) {
    match name {
        "fig01" => (447.7, 318.8),
        "fig02" => (447.6, 396.7),
        "fig03" => (549.6, 215.4),
        "fig04" => (516.1, 328.9),
        _ => unreachable!("unknown manuscript figure"),
    }
}
#[derive(Clone, Copy)]
struct Panel {
    left: i32,
    top: i32,
    width: i32,
    height: i32,
    x0: f64,
    x1: f64,
    y0: f64,
    y1: f64,
    logx: bool,
    logy: bool,
    grid_y: bool,
}
impl Panel {
    fn xy(self, x: f64, y: f64) -> (i32, i32) {
        let tr = |v: f64, log: bool| if log { v.ln() } else { v };
        let fx = (tr(x, self.logx) - tr(self.x0, self.logx))
            / (tr(self.x1, self.logx) - tr(self.x0, self.logx));
        let fy = (tr(y, self.logy) - tr(self.y0, self.logy))
            / (tr(self.y1, self.logy) - tr(self.y0, self.logy));
        (
            self.left + (fx * self.width as f64).round() as i32,
            self.top + self.height - (fy * self.height as f64).round() as i32,
        )
    }
    fn contains(self, x: f64, y: f64) -> bool {
        x >= self.x0 && x <= self.x1 && y >= self.y0 && y <= self.y1
    }
}
fn text(c: &Canvas<'_>, s: impl Into<String>, x: i32, y: i32, size: u32) -> Result<()> {
    anchored(c, s, x, y, size, HPos::Left, false)
}
fn anchored(
    c: &Canvas<'_>,
    s: impl Into<String>,
    x: i32,
    y: i32,
    size: u32,
    anchor: HPos,
    bold: bool,
) -> Result<()> {
    let font = ("DejaVu Sans", size.max(BODY)).into_font().style(if bold {
        FontStyle::Bold
    } else {
        FontStyle::Normal
    });
    c.draw(&Text::new(
        s.into(),
        (x, y),
        TextStyle::from(font).pos(Pos::new(anchor, VPos::Center)),
    ))?;
    Ok(())
}
fn boxed(c: &Canvas<'_>, s: &str, xy: (i32, i32), size: u32) -> Result<()> {
    let size = size.max(BODY);
    let width = (s.chars().count() as f64 * size as f64 / 1.24 * 0.57) as i32;
    c.draw(&Rectangle::new(
        [
            (xy.0 - width / 2 - 2, xy.1 - size as i32 / 2 - 1),
            (xy.0 + width / 2 + 2, xy.1 + size as i32 / 2 + 1),
        ],
        WHITE.filled(),
    ))?;
    anchored(c, s, xy.0, xy.1, size, HPos::Center, false)
}
fn backed_label(
    c: &Canvas<'_>,
    opts: &svg2pdf::usvg::Options<'_>,
    label: &str,
    xy: (i32, i32),
    anchor: HPos,
    italic: bool,
) -> Result<()> {
    // Use the PDF font shaper to keep the white backdrop close to the text.
    let align = match anchor {
        HPos::Left => "start",
        HPos::Center => "middle",
        HPos::Right => "end",
    };
    let style = if italic { "italic" } else { "normal" };
    let escaped = label.replace('&', "&amp;").replace('<', "&lt;");
    let svg = format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"1000\" height=\"713\"><text id=\"label\" x=\"{}\" y=\"{}\" dy=\"0.5ex\" text-anchor=\"{align}\" font-family=\"DejaVu Sans\" font-size=\"{}\" font-style=\"{style}\">{escaped}</text></svg>",
        xy.0, xy.1, BODY as f64 / 1.24,
    );
    let tree = svg2pdf::usvg::Tree::from_str(&svg, opts)?;
    let bounds = tree
        .node_by_id("label")
        .ok_or_else(|| anyhow::anyhow!("missing label bounds"))?
        .abs_bounding_box();
    c.draw(&Rectangle::new(
        [
            (
                bounds.left().floor() as i32 - 3,
                bounds.top().floor() as i32 - 2,
            ),
            (
                bounds.right().ceil() as i32 + 3,
                bounds.bottom().ceil() as i32 + 2,
            ),
        ],
        WHITE.filled(),
    ))?;
    c.draw(&Text::new(
        label,
        xy,
        TextStyle::from(("DejaVu Sans", BODY).into_font().style(if italic {
            FontStyle::Italic
        } else {
            FontStyle::Normal
        }))
        .pos(Pos::new(anchor, VPos::Center)),
    ))?;
    Ok(())
}
fn title(c: &Canvas<'_>, s: &str, x: i32, y: i32) -> Result<()> {
    if s.starts_with('(') && s.len() >= 3 {
        anchored(c, &s[..3], x, y, PANEL_LETTER, HPos::Left, true)?;
        text(c, s[3..].trim(), x + 43, y, 24)
    } else {
        text(c, s, x, y, 24)
    }
}
fn legend(
    c: &Canvas<'_>,
    xy: (i32, i32),
    name: &str,
    kind: &str,
    color: RGBColor,
    fill: bool,
    dash: bool,
) -> Result<()> {
    let (x, y) = xy;
    if kind == "line" {
        line(c, (x, y), (x + 28, y), color, 2, dash)?;
    } else if kind == "bar" {
        c.draw(&Rectangle::new(
            [(x + 5, y - 5), (x + 23, y + 5)],
            color.filled(),
        ))?;
        c.draw(&Rectangle::new([(x + 5, y - 5), (x + 23, y + 5)], BLACK))?;
    } else {
        mark(
            c,
            (x + 14, y),
            kind,
            if kind == "star" {
                7
            } else if kind == "dot" {
                2
            } else {
                4
            },
            fill,
        )?;
    }
    text(c, name, x + 36, y, 12)
}
fn line(
    c: &Canvas<'_>,
    a: (i32, i32),
    b: (i32, i32),
    color: RGBColor,
    width: u32,
    dash: bool,
) -> Result<()> {
    if dash {
        let len = (((a.0 - b.0).pow(2) + (a.1 - b.1).pow(2)) as f64).sqrt();
        let n = (len / 6.).ceil() as usize;
        for i in (0..n).step_by(2) {
            let f = i as f64 / n as f64;
            let g = ((i + 1) as f64 / n as f64).min(1.);
            let point = |t: f64| {
                (
                    a.0 + ((b.0 - a.0) as f64 * t) as i32,
                    a.1 + ((b.1 - a.1) as f64 * t) as i32,
                )
            };
            c.draw(&PathElement::new(
                vec![point(f), point(g)],
                color.stroke_width(width),
            ))?;
        }
    } else {
        c.draw(&PathElement::new(vec![a, b], color.stroke_width(width)))?;
    }
    Ok(())
}
fn mark(c: &Canvas<'_>, xy: (i32, i32), kind: &str, size: i32, filled: bool) -> Result<()> {
    let (x, y) = xy;
    let fill = if kind == "grey_diamond" {
        RGBColor(189, 189, 189)
    } else if filled {
        BLACK
    } else {
        WHITE
    };
    match kind {
        "cross" => {
            line(
                c,
                (x - size, y - size),
                (x + size, y + size),
                BLACK,
                1,
                false,
            )?;
            line(
                c,
                (x - size, y + size),
                (x + size, y - size),
                BLACK,
                1,
                false,
            )?;
        }
        "square" => {
            c.draw(&Rectangle::new(
                [(x - size, y - size), (x + size, y + size)],
                fill.filled(),
            ))?;
            c.draw(&Rectangle::new(
                [(x - size, y - size), (x + size, y + size)],
                BLACK,
            ))?;
        }
        "diamond" | "grey_diamond" => {
            let v = vec![
                (x, y - size),
                (x + size, y),
                (x, y + size),
                (x - size, y),
                (x, y - size),
            ];
            c.draw(&Polygon::new(v.clone(), fill.filled()))?;
            c.draw(&PathElement::new(v, BLACK))?;
        }
        "triangle" => {
            c.draw(&Polygon::new(
                vec![(x, y - size), (x + size, y + size), (x - size, y + size)],
                BLACK.filled(),
            ))?;
        }
        "star" => {
            let v: Vec<_> = (0..=10)
                .map(|i| {
                    let theta = i as f64 * std::f64::consts::PI / 5. - std::f64::consts::FRAC_PI_2;
                    let r = if i % 2 == 0 {
                        size as f64
                    } else {
                        size as f64 * 0.4
                    };
                    (x + (r * theta.cos()) as i32, y + (r * theta.sin()) as i32)
                })
                .collect();
            c.draw(&Polygon::new(v.clone(), fill.filled()))?;
            c.draw(&PathElement::new(v, BLACK))?;
        }
        _ => {
            c.draw(&Circle::new(xy, size, fill.filled()))?;
            c.draw(&Circle::new(
                xy,
                size,
                if kind == "open_gray" {
                    RGBColor(85, 85, 85)
                } else {
                    BLACK
                },
            ))?;
        }
    }
    Ok(())
}
fn axes(
    c: &Canvas<'_>,
    p: Panel,
    title: &str,
    xlab: &str,
    ylab: &str,
    xt: &[(f64, String)],
    yt: &[(f64, String)],
) -> Result<()> {
    for (v, s) in yt {
        let q = p.xy(p.x0, *v);
        if p.grid_y {
            line(
                c,
                q,
                (p.left + p.width, q.1),
                RGBColor(210, 210, 210),
                1,
                false,
            )?;
        }
        line(c, (q.0 - 4, q.1), q, BLACK, 1, false)?;
        anchored(c, s, p.left - 9, q.1, 15, HPos::Right, false)?;
    }
    for (v, s) in xt {
        let q = p.xy(*v, p.y0);
        line(c, q, (q.0, q.1 + 4), BLACK, 1, false)?;
        anchored(c, s, q.0, q.1 + 20, BODY, HPos::Center, false)?;
    }
    line(
        c,
        (p.left, p.top),
        (p.left, p.top + p.height),
        BLACK,
        1,
        false,
    )?;
    line(
        c,
        (p.left, p.top + p.height),
        (p.left + p.width, p.top + p.height),
        BLACK,
        1,
        false,
    )?;
    self::title(c, title, p.left, p.top - 22)?;
    for (i, label) in xlab.lines().enumerate() {
        anchored(
            c,
            label,
            p.left + p.width / 2,
            p.top + p.height + 42 + i as i32 * 25,
            AXIS,
            HPos::Center,
            false,
        )?;
    }
    let labels: Vec<_> = ylab.lines().collect();
    for (i, label) in labels.iter().enumerate() {
        let x = if labels.len() > 1 {
            p.left - 85 + i as i32 * 25
        } else {
            p.left - 55
        };
        c.draw(&Text::new(
            *label,
            (x, p.top + p.height / 2),
            TextStyle::from(
                ("DejaVu Sans", AXIS)
                    .into_font()
                    .transform(FontTransform::Rotate270),
            )
            .pos(Pos::new(HPos::Center, VPos::Center)),
        ))?;
    }
    Ok(())
}
fn ticks(v: &[f64]) -> Vec<(f64, String)> {
    v.iter().map(|v| (*v, format!("{v}"))).collect()
}
#[allow(clippy::too_many_arguments)]
fn vline(
    c: &Canvas<'_>,
    p: Panel,
    x: f64,
    y: f64,
    lo: f64,
    hi: f64,
    kind: &str,
    fill: bool,
) -> Result<()> {
    line(c, p.xy(x, lo), p.xy(x, hi), BLACK, 1, false)?;
    for v in [lo, hi] {
        let q = p.xy(x, v);
        line(c, (q.0 - 4, q.1), (q.0 + 4, q.1), BLACK, 1, false)?;
    }
    mark(c, p.xy(x, y), kind, 4, fill)
}
fn number(v: &Value) -> f64 {
    v.as_f64().unwrap_or(f64::NAN)
}
fn read(results: &Path, site: &str, file: &str) -> Result<Value> {
    io::read_json(&results.join(site).join(format!("{file}.json")))
}
fn panel(left: i32, top: i32, width: i32, height: i32, x: (f64, f64), y: (f64, f64)) -> Panel {
    Panel {
        left,
        top,
        width,
        height,
        x0: x.0,
        x1: x.1,
        y0: y.0,
        y1: y.1,
        logx: false,
        logy: false,
        grid_y: true,
    }
}
fn save_pdf(svg: &Path) -> Result<()> {
    let name = svg.file_stem().unwrap().to_str().unwrap();
    let (width_pt, height_pt) = figure_size(name);
    let height = 1000. * height_pt / width_pt;
    let source = fs::read_to_string(svg)?;
    let (_, body) = source.split_once('\n').unwrap();
    let source = format!("<svg width=\"1000\" height=\"{height}\" viewBox=\"0 0 1000 {height}\" xmlns=\"http://www.w3.org/2000/svg\">\n{body}");
    let source = if name == "fig01" {
        source.replace("r=\"1\"", "r=\"0.4\"")
    } else {
        source
    };
    fs::write(svg, &source)?;
    let mut opts = svg2pdf::usvg::Options::default();
    opts.fontdb_mut().load_system_fonts();
    let tree = svg2pdf::usvg::Tree::from_str(&source, &opts)?;
    // svg2pdf uses 72/dpi PDF points per SVG pixel.
    let pdf = svg2pdf::to_pdf(
        &tree,
        svg2pdf::ConversionOptions::default(),
        svg2pdf::PageOptions {
            dpi: 72000. / width_pt,
        },
    )
    .map_err(|e| anyhow::anyhow!("SVG to PDF: {e:?}"))?;
    fs::write(svg.with_extension("pdf"), pdf)?;
    Ok(())
}
fn draw_land(c: &Canvas<'_>, p: Panel, land: &Value, shift: bool) -> Result<()> {
    for feature in land["features"].as_array().unwrap() {
        let geom = &feature["geometry"];
        let coords = geom["coordinates"].as_array().unwrap();
        let polys: Vec<&Value> = if geom["type"] == "MultiPolygon" {
            coords.iter().collect()
        } else {
            vec![&geom["coordinates"]]
        };
        for poly in polys {
            let ring = poly[0].as_array().unwrap();
            for off in if shift { vec![0., 360.] } else { vec![0.] } {
                let points: Vec<_> = ring
                    .iter()
                    .map(|v| (number(&v[0]) + off, number(&v[1])))
                    .collect();
                let points = clip_polygon(points, p);
                if points.len() >= 3 {
                    let pp: Vec<_> = points.iter().map(|(x, y)| p.xy(*x, *y)).collect();
                    c.draw(&Polygon::new(pp.clone(), RGBColor(227, 227, 227).filled()))?;
                    c.draw(&PathElement::new(pp, RGBColor(100, 100, 100)))?;
                }
            }
        }
    }
    Ok(())
}
fn clip_polygon(mut points: Vec<(f64, f64)>, p: Panel) -> Vec<(f64, f64)> {
    for (axis, bound, greater) in [
        (0, p.x0, true),
        (0, p.x1, false),
        (1, p.y0, true),
        (1, p.y1, false),
    ] {
        if points.is_empty() {
            break;
        }
        let mut out = vec![];
        let mut prev = *points.last().unwrap();
        let val = |v: (f64, f64)| if axis == 0 { v.0 } else { v.1 };
        let inside = |v: (f64, f64)| {
            if greater {
                val(v) >= bound
            } else {
                val(v) <= bound
            }
        };
        for cur in points {
            if inside(cur) != inside(prev) {
                let f = (bound - val(prev)) / (val(cur) - val(prev));
                out.push((prev.0 + f * (cur.0 - prev.0), prev.1 + f * (cur.1 - prev.1)));
            }
            if inside(cur) {
                out.push(cur)
            }
            prev = cur;
        }
        points = out;
    }
    points
}
fn contour_chains(segments: &[maps::Segment]) -> Vec<Vec<(f64, f64)>> {
    let same = |a: (f64, f64), b: (f64, f64)| (a.0 - b.0).abs() < 1e-8 && (a.1 - b.1).abs() < 1e-8;
    let mut used = vec![false; segments.len()];
    let mut out = vec![];
    for i in 0..segments.len() {
        if used[i] {
            continue;
        }
        used[i] = true;
        let mut chain = vec![segments[i].0, segments[i].1];
        for _ in 0..2 {
            loop {
                let end = *chain.last().unwrap();
                let next = segments
                    .iter()
                    .enumerate()
                    .find(|(j, (a, b))| !used[*j] && (same(*a, end) || same(*b, end)));
                if let Some((j, (a, b))) = next {
                    used[j] = true;
                    chain.push(if same(*a, end) { *b } else { *a });
                } else {
                    break;
                }
            }
            chain.reverse();
        }
        out.push(chain);
    }
    out
}
fn fig1(processed: &Path, results: &Path, path: &Path) -> Result<()> {
    let c = SVGBackend::new(path, (1000, 713)).into_drawing_area();
    c.fill(&WHITE)?;
    let land = io::read_json(&processed.join("land.json"))?;
    for (i, site) in ["new_york", "los_angeles"].iter().enumerate() {
        let g = io::read_json(&results.join(format!("map_{site}.json")))?;
        let lat: Vec<_> = g["lat"].as_array().unwrap().iter().map(number).collect();
        let lon: Vec<_> = g["lon"].as_array().unwrap().iter().map(number).collect();
        let mut order: Vec<_> = (0..lon.len()).collect();
        order.sort_by(|a, b| {
            lon[*a]
                .rem_euclid(360.)
                .total_cmp(&lon[*b].rem_euclid(360.))
        });
        let xs: Vec<_> = order.iter().map(|j| lon[*j].rem_euclid(360.)).collect();
        let nlon = lon.len();
        let r: Vec<_> = (0..lat.len())
            .flat_map(|ii| order.iter().map(move |j| ii * nlon + j))
            .map(|j| number(&g["r"][j]))
            .collect();
        let mut p = panel(70, 60 + i as i32 * 345, 590, 262, (110., 350.), (-40., 65.));
        p.grid_y = false;
        axes(
            &c,
            p,
            &format!(
                "({}) {}, {} winters",
                if i == 0 { "a" } else { "b" },
                if i == 0 {
                    "New York (the Battery)"
                } else {
                    "Los Angeles"
                },
                g["n"]
            ),
            "",
            "",
            &[120., 150., 180., 210., 240., 270., 300., 330.]
                .iter()
                .map(|v| {
                    (
                        *v,
                        if *v < 180. {
                            format!("{v}°E")
                        } else if *v == 180. {
                            "180°".into()
                        } else {
                            format!("{}°W", 360. - v)
                        },
                    )
                })
                .collect::<Vec<_>>(),
            &[
                (-30., "30°S".into()),
                (0., "0".into()),
                (30., "30°N".into()),
                (60., "60°N".into()),
            ],
        )?;
        draw_land(&c, p, &land, true)?;
        c.draw(&Rectangle::new(
            [(p.left, p.top), (p.left + p.width, p.top + p.height)],
            BLACK,
        ))?;
        for (ii, la) in lat.iter().enumerate() {
            for (jj, j) in order.iter().enumerate() {
                let pp = number(&g["p"][ii * lon.len() + j]);
                if pp < 0.05 && p.contains(xs[jj], *la) {
                    c.draw(&Circle::new(p.xy(xs[jj], *la), 1, BLACK.filled()))?;
                }
            }
        }
        let mut labels = Vec::<((i32, i32), String)>::new();
        for level in [-0.6, -0.4, -0.2, 0.2, 0.4, 0.6] {
            let segments = maps::contours(&xs, &lat, &r, level);
            let mut placed = 0;
            for chain in contour_chains(&segments) {
                let mut length = 0.;
                let mut candidates = Vec::new();
                for pair in chain.windows(2) {
                    let (aa, bb) = (pair[0], pair[1]);
                    if !p.contains(aa.0, aa.1) || !p.contains(bb.0, bb.1) {
                        continue;
                    }
                    let (a, b) = (p.xy(aa.0, aa.1), p.xy(bb.0, bb.1));
                    let dist = ((b.0 - a.0) as f64).hypot((b.1 - a.1) as f64);
                    if level > 0. || ((length / 7.) as usize).is_multiple_of(2) {
                        line(&c, a, b, BLACK, 1, false)?;
                    }
                    length += dist;
                    if a.0 > p.left + 25
                        && a.0 < p.left + p.width - 25
                        && a.1 > p.top + 18
                        && a.1 < p.top + p.height - 18
                    {
                        candidates.push(a);
                    }
                }
                if length > 110. && !candidates.is_empty() && placed < 3 {
                    let middle = candidates.len() / 2;
                    let candidate = candidates
                        .iter()
                        .cycle()
                        .skip(middle)
                        .take(candidates.len())
                        .find(|q| {
                            let nino = p.xy(215., -10.);
                            let gauge = p.xy(
                                if i == 0 { 285.99 } else { 241.73 },
                                if i == 0 { 40.70 } else { 33.72 },
                            );
                            labels
                                .iter()
                                .all(|(v, _)| (v.0 - q.0).abs() > 80 || (v.1 - q.1).abs() > 32)
                                && ((q.0 - nino.0).abs() > 80 || (q.1 - nino.1).abs() > 35)
                                && ((q.0 - gauge.0).abs() > 35 || (q.1 - gauge.1).abs() > 30)
                        });
                    if let Some(q) = candidate {
                        labels.push((*q, format!("{level:.1}")));
                        placed += 1;
                    }
                }
            }
        }
        for (q, label) in labels {
            boxed(&c, &label, q, BODY)?;
        }
        c.draw(&Rectangle::new(
            [p.xy(190., -5.), p.xy(240., 5.)],
            BLACK.stroke_width(2),
        ))?;
        boxed(&c, "Niño-3.4", p.xy(215., -10.), 13)?;
        let (x, y) = if i == 0 {
            (285.99, 40.70)
        } else {
            (241.73, 33.72)
        };
        mark(&c, p.xy(x, y), "star", 9, false)?;
    }
    let p = panel(700, 70, 280, 315, (-78.6, -68.6), (35.5, 44.3));
    draw_land(&c, p, &land, false)?;
    c.draw(&Rectangle::new(
        [(p.left, p.top), (p.left + p.width, p.top + p.height)],
        BLACK,
    ))?;
    title(&c, "(c) East Coast gauges", 700, 38)?;
    let gauges = [
        ("Battery", -74.01, 40.70, 710, 128, HPos::Left),
        ("Sandy Hook", -74.01, 40.47, 707, 230, HPos::Left),
        ("Atlantic City", -74.42, 39.36, 706, 280, HPos::Left),
        ("Sewells Point", -76.33, 36.95, 970, 360, HPos::Right),
        ("Montauk", -71.96, 41.05, 970, 198, HPos::Right),
        ("Boston", -71.05, 42.35, 965, 100, HPos::Right),
        ("Kings Point", -73.76, 40.81, 970, 166, HPos::Right),
    ];
    for (_, x, y, tx, ty, _) in gauges {
        line(&c, p.xy(x, y), (tx, ty), RGBColor(100, 100, 100), 1, false)?;
    }
    line(
        &c,
        p.xy(-73., 40.25),
        (970, 250),
        RGBColor(100, 100, 100),
        1,
        false,
    )?;
    for (name, x, y, _, _, _) in gauges {
        mark(
            &c,
            p.xy(x, y),
            if name == "Battery" {
                "star"
            } else {
                "triangle"
            },
            if name == "Battery" { 6 } else { 3 },
            name != "Battery",
        )?;
    }
    mark(&c, p.xy(-73., 40.25), "cross", 4, true)?;
    let mut font_options = svg2pdf::usvg::Options::default();
    font_options.fontdb_mut().load_system_fonts();
    for (name, _, _, tx, ty, anchor) in gauges {
        backed_label(&c, &font_options, name, (tx, ty), anchor, false)?;
    }
    backed_label(
        &c,
        &font_options,
        "POWER point",
        (970, 250),
        HPos::Right,
        true,
    )?;
    for (i, (name, kind, dash)) in [
        ("positive correlation", "line", false),
        ("negative correlation", "line", true),
        ("p < 0.05", "dot", false),
        ("Target gauge", "star", false),
        ("neighboring gauges", "triangle", false),
        ("POWER point", "cross", false),
    ]
    .iter()
    .enumerate()
    {
        legend(
            &c,
            (705, 460 + i as i32 * 34),
            name,
            kind,
            BLACK,
            *kind != "star",
            *dash,
        )?;
    }
    c.present()?;
    drop(c);
    save_pdf(path)
}
fn fig2(results: &Path, path: &Path) -> Result<()> {
    let c = SVGBackend::new(path, (1000, 887)).into_drawing_area();
    c.fill(&WHITE)?;
    for (i, site) in ["new_york", "los_angeles"].iter().enumerate() {
        let j = read(results, site, "letter_v3")?;
        let s = io::read_table(&results.join(site).join("letter_v3_seasons.csv"))?;
        let p = panel(
            85,
            125 + i as i32 * 242,
            870,
            165,
            (1979., 2028.2),
            (
                0.,
                if i == 0 {
                    41.
                } else {
                    1.05 * number(&j["nb_surge7_giss_jun"]["outlook_2026"]["pi80"][1]).max(
                        s.values()
                            .map(|r| r["surge7"])
                            .filter(|v| v.is_finite())
                            .fold(0., f64::max),
                    )
                },
            ),
        );
        axes(
            &c,
            p,
            "",
            "",
            if i == 0 {
                "Surge days"
            } else {
                "High-water days"
            },
            &ticks(&[1980., 1990., 2000., 2010., 2020.]),
            &ticks(if i == 0 {
                &[0., 10., 20., 30., 40.]
            } else {
                &[0., 20., 40.]
            }),
        )?;
        title(
            &c,
            if i == 0 {
                "(a) New York (the Battery)"
            } else {
                "(b) Los Angeles"
            },
            85,
            if i == 0 { 28 } else { 345 },
        )?;
        for (year, r) in s {
            let y = year.parse::<f64>()?;
            let count = r["surge7"];
            if !count.is_finite() {
                c.draw(&Text::new(
                    "gap",
                    p.xy(y, 0.3),
                    ("DejaVu Sans", BODY)
                        .into_font()
                        .transform(FontTransform::Rotate270),
                ))?;
                continue;
            }
            let gray = if r["giss_jun"] >= 0.5 {
                0
            } else if r["giss_jun"] <= -0.5 {
                255
            } else {
                189
            };
            let rect = [p.xy(y - 0.375, 0.), p.xy(y + 0.375, count)];
            c.draw(&Rectangle::new(rect, RGBColor(gray, gray, gray).filled()))?;
            c.draw(&Rectangle::new(rect, BLACK))?;
        }
        let o = &j["nb_surge7_giss_jun"]["outlook_2026"];
        vline(
            &c,
            p,
            2026.,
            number(&o["median"]),
            number(&o["pi80"][0]),
            number(&o["pi80"][1]),
            "circle",
            false,
        )?;
        if i == 0 {
            let j = read(results, site, "letter_v5")?;
            let o = &j["two_factor"];
            vline(
                &c,
                p,
                2026.8,
                number(&o["pred_median"]),
                number(&o["pi80"][0]),
                number(&o["pi80"][1]),
                "square",
                true,
            )?;
            legend(
                &c,
                (95, 63),
                "June index ≥ 0.5 SD",
                "bar",
                BLACK,
                true,
                false,
            )?;
            legend(
                &c,
                (385, 63),
                "between",
                "bar",
                RGBColor(189, 189, 189),
                true,
                false,
            )?;
            legend(&c, (650, 63), "≤ −0.5 SD", "bar", WHITE, false, false)?;
            legend(
                &c,
                (95, 93),
                "2026–27, June index",
                "circle",
                BLACK,
                false,
                false,
            )?;
            legend(
                &c,
                (460, 93),
                "2026–27, + Norfolk sea level",
                "square",
                BLACK,
                true,
                false,
            )?;
        }
    }
    let months: Vec<_> = "J F M A M J J A S O N D"
        .split_whitespace()
        .enumerate()
        .map(|(i, s)| ((i + 1) as f64, s.into()))
        .collect();
    let mut pr = panel(85, 653, 390, 162, (0.5, 12.5), (0.620, 6.800));
    pr.logy = true;
    let ps = panel(585, 653, 370, 162, (0.5, 12.5), (-0.091, 0.649));
    axes(
        &c,
        pr,
        "(c)",
        "Month of the Niño-3.4 value",
        "Rate ratio per SD",
        &months,
        &ticks(&[0.8, 1., 1.5, 2., 3., 5.]),
    )?;
    axes(
        &c,
        ps,
        "(d)",
        "Month of the Niño-3.4 value",
        "Cross-validated skill",
        &months,
        &ticks(&[0., 0.2, 0.4, 0.6]),
    )?;
    for p in [pr, ps] {
        let left = p.xy(9.5, p.y0).0;
        let right = p.left + p.width;
        for start in (left - p.height..right).step_by(9) {
            let t0 = (left - start).max(0);
            let t1 = (right - start).min(p.height);
            if t0 < t1 {
                line(
                    &c,
                    (start + t0, p.top + p.height - t0),
                    (start + t1, p.top + p.height - t1),
                    RGBColor(175, 175, 175),
                    1,
                    false,
                )?;
            }
        }
        let x = p.xy(6., p.y0).0;
        for y in (p.top..p.top + p.height).step_by(4) {
            line(&c, (x, y), (x, y + 1), RGBColor(100, 100, 100), 1, false)?;
        }
    }
    for (i, site) in ["new_york", "los_angeles"].iter().enumerate() {
        let j = read(results, site, "letter_v3")?;
        let rows: Vec<_> = j["lead_curve"]
            .as_array()
            .unwrap()
            .iter()
            .filter(|r| r["index"] == "giss")
            .collect();
        let mut last = None;
        let mut last_s = None;
        for r in rows {
            let m = number(&r["month"]);
            let rr = number(&r["rr_all"]);
            let sk = number(&r["loo_skill"]);
            let off = if i == 0 { -0.1 } else { 0.1 };
            let q = pr.xy(m + off, rr);
            if let Some(l) = last {
                line(&c, l, q, BLACK, 1, i == 1)?;
            }
            line(
                &c,
                pr.xy(m + off, number(&r["rr_all_ci"][0])),
                pr.xy(m + off, number(&r["rr_all_ci"][1])),
                BLACK,
                1,
                false,
            )?;
            mark(
                &c,
                pr.xy(m + off, rr),
                if i == 0 { "circle" } else { "square" },
                4,
                i == 0,
            )?;
            let sq = ps.xy(m, sk);
            if let Some(l) = last_s {
                line(&c, l, sq, BLACK, 1, i == 1)?;
            }
            mark(&c, sq, if i == 0 { "circle" } else { "square" }, 3, i == 0)?;
            last = Some(q);
            last_s = Some(sq);
        }
    }
    line(&c, pr.xy(pr.x0, 1.), pr.xy(pr.x1, 1.), BLACK, 1, false)?;
    line(&c, ps.xy(ps.x0, 0.), ps.xy(ps.x1, 0.), BLACK, 1, false)?;
    legend(
        &c,
        (95, 600),
        "New York (the Battery)",
        "line",
        BLACK,
        true,
        false,
    )?;
    mark(&c, (109, 600), "circle", 3, true)?;
    legend(&c, (420, 600), "Los Angeles", "line", BLACK, false, true)?;
    mark(&c, (434, 600), "square", 3, false)?;
    boxed(&c, "in season", ps.xy(11., 0.07), 12)?;
    c.present()?;
    drop(c);
    save_pdf(path)
}
fn fig3(results: &Path, path: &Path) -> Result<()> {
    let c = SVGBackend::new(path, (1000, 392)).into_drawing_area();
    c.fill(&WHITE)?;
    let mut p = panel(275, 76, 255, 234, (0.5, 7.), (-3., 3.7));
    p.logx = true;
    axes(
        &c,
        p,
        "(a)",
        "Rate ratio per SD of\nJune Niño-3.4",
        "",
        &ticks(&[0.6, 1., 1.5, 2., 3., 5.]),
        &[],
    )?;
    for x in [0.6, 1., 1.5, 2., 3., 5.] {
        line(
            &c,
            p.xy(x, p.y0),
            p.xy(x, p.y1),
            RGBColor(210, 210, 210),
            1,
            false,
        )?;
    }
    line(&c, p.xy(1., -3.), p.xy(1., 3.7), BLACK, 1, false)?;
    let rows = [
        ("surge7|giss_jun", "Surge or high-water days"),
        ("event7|giss_jun", "Distinct exceedance events"),
        ("storm7|giss_jun", "Storm-scale days"),
        ("surge7|giss_jun + level", "Days, mean level held fixed"),
    ];
    for (j, (key, label)) in rows.iter().enumerate() {
        let y = 3. - j as f64;
        anchored(&c, *label, 260, p.xy(1., y).1, 14, HPos::Right, false)?;
        for (i, site) in ["new_york", "los_angeles"].iter().enumerate() {
            let v = read(results, site, "letter_v3")?;
            let r = &v["decomposition"][*key];
            let yy = y + if i == 0 { 0.15 } else { -0.15 };
            line(
                &c,
                p.xy(number(&r["ci"][0]), yy),
                p.xy(number(&r["ci"][1]), yy),
                BLACK,
                1,
                false,
            )?;
            mark(
                &c,
                p.xy(number(&r["rr"]), yy),
                if i == 0 { "circle" } else { "square" },
                4,
                i == 0,
            )?;
        }
    }
    let v = read(results, "new_york", "letter_v3")?;
    for (j, (key, label)) in [
        ("ne_days", "Bight north-east wind days"),
        ("low_days", "Bight low-pressure days"),
    ]
    .iter()
    .enumerate()
    {
        let y = -1.3 - j as f64;
        let r = &v["bridge"][*key];
        anchored(&c, *label, 260, p.xy(1., y).1, 14, HPos::Right, false)?;
        line(
            &c,
            p.xy(number(&r["ci"][0]), y),
            p.xy(number(&r["ci"][1]), y),
            BLACK,
            1,
            false,
        )?;
        mark(&c, p.xy(number(&r["rr"]), y), "grey_diamond", 4, true)?;
    }
    line(
        &c,
        p.xy(p.x0, -0.55),
        p.xy(p.x1, -0.55),
        RGBColor(189, 189, 189),
        1,
        false,
    )?;
    legend(
        &c,
        (300, 20),
        "New York (the Battery)",
        "circle",
        BLACK,
        true,
        false,
    )?;
    legend(&c, (620, 20), "Los Angeles", "square", BLACK, false, false)?;
    let mut levels = vec![];
    for site in ["new_york", "los_angeles"] {
        let table = io::read_table(&results.join(site).join("letter_v4_level_adj.csv"))?;
        let slope = number(&read(results, site, "letter_v4")?["level"]["slope_cm_per_sd"]);
        levels.extend(
            table
                .values()
                .flat_map(|r| [r["level_adj_cm"], r["x"] * slope]),
        );
    }
    let min = levels.iter().copied().fold(f64::INFINITY, f64::min);
    let max = levels.iter().copied().fold(f64::NEG_INFINITY, f64::max);
    let margin = (max - min) * 0.05;
    let q = panel(650, 76, 330, 234, (-2., 3.8), (min - margin, max + margin));
    axes(
        &c,
        q,
        "(b)",
        "June Niño-3.4\nindex (SD)",
        "Winter mean level (cm)\ntrend removed",
        &ticks(&[-2., -1., 0., 1., 2., 3.]),
        &ticks(&[-7.5, -5., -2.5, 0., 2.5, 5., 7.5, 10.]),
    )?;
    let mut font_options = svg2pdf::usvg::Options::default();
    font_options.fontdb_mut().load_system_fonts();
    for (i, site) in ["new_york", "los_angeles"].iter().enumerate() {
        let s = io::read_table(&results.join(site).join("letter_v4_level_adj.csv"))?;
        let v = read(results, site, "letter_v4")?;
        let slope = number(&v["level"]["slope_cm_per_sd"]);
        let xs: Vec<_> = s.values().map(|r| r["x"]).collect();
        for r in s.values() {
            if q.contains(r["x"], r["level_adj_cm"]) {
                mark(
                    &c,
                    q.xy(r["x"], r["level_adj_cm"]),
                    if i == 0 { "circle" } else { "square" },
                    3,
                    i == 0,
                )?;
            }
        }
        let lo = xs.iter().copied().fold(f64::INFINITY, f64::min);
        let hi = xs.iter().copied().fold(f64::NEG_INFINITY, f64::max);
        line(
            &c,
            q.xy(lo, slope * lo),
            q.xy(hi, slope * hi),
            BLACK,
            1,
            i == 1,
        )?;
        let end = q.xy(hi, slope * hi);
        backed_label(
            &c,
            &font_options,
            &format!("{slope:.1} cm per SD"),
            (end.0 + 6, end.1),
            HPos::Left,
            false,
        )?;
    }
    line(
        &c,
        q.xy(q.x0, 0.),
        q.xy(q.x1, 0.),
        RGBColor(140, 140, 140),
        1,
        false,
    )?;
    c.present()?;
    drop(c);
    save_pdf(path)
}
fn fig4(results: &Path, path: &Path) -> Result<()> {
    use rand::{Rng, SeedableRng};
    let c = SVGBackend::new(path, (1000, 638)).into_drawing_area();
    c.fill(&WHITE)?;
    for (i, site) in ["new_york", "los_angeles"].iter().enumerate() {
        let h = io::read_table(&results.join(site).join("letter_v3_hindcast_surge7.csv"))?;
        let p = panel(
            80,
            if i == 0 { 140 } else { 420 },
            520,
            if i == 0 { 150 } else { 156 },
            (1994., 2026.),
            (
                if i == 0 { 0. } else { -1. },
                if i == 0 { 39. } else { 30. },
            ),
        );
        axes(
            &c,
            p,
            "",
            if i == 1 { "Winter" } else { "" },
            "Days per winter",
            &ticks(&[1995., 2000., 2005., 2010., 2015., 2020., 2025.]),
            &ticks(if i == 0 {
                &[0., 10., 20., 30.]
            } else {
                &[0., 5., 10., 15., 20., 25., 30.]
            }),
        )?;
        for (key, color) in [("trend", RGBColor(150, 150, 150)), ("giss_jun", BLACK)] {
            let mut last = None;
            for (year, r) in &h {
                let x = year.parse::<f64>()?;
                let q = p.xy(x, r[key]);
                if let Some((yy, l)) = last {
                    if x - yy < 1.5 {
                        line(&c, l, q, color, 2, false)?;
                    }
                }
                last = Some((x, q));
            }
        }
        for (year, r) in &h {
            mark(&c, p.xy(year.parse()?, r["obs"]), "circle", 3, true)?;
        }
        if i == 0 {
            let ch = io::read_table(&results.join(site).join("letter_v7_chrono_all.csv"))?;
            let mut last = None;
            for (year, r) in ch {
                let x = year.parse::<f64>()?;
                let q = p.xy(x, r["chrono"]);
                if let Some((yy, l)) = last {
                    if x - yy < 1.5 {
                        line(&c, l, q, BLACK, 1, true)?;
                    }
                }
                last = Some((x, q));
            }
        }
        let j = read(results, site, "letter_v3")?;
        let es = &j["early_season"]["surge_causal"]["series"];
        let q = panel(
            735,
            if i == 0 { 115 } else { 425 },
            245,
            if i == 0 { 175 } else { 151 },
            (-0.6, 0.9),
            if i == 0 {
                (-0.55, 11.55)
            } else {
                (-3.65, 76.65)
            },
        );
        axes(
            &c,
            q,
            "",
            "",
            "",
            &[],
            &ticks(if i == 0 {
                &[0., 2., 4., 6., 8., 10.]
            } else {
                &[0., 20., 40., 60.]
            }),
        )?;
        let ty = if i == 0 { 25 } else { 340 };
        title(
            &c,
            if i == 0 {
                "(a) New York (the Battery)"
            } else {
                "(c) Los Angeles"
            },
            80,
            ty,
        )?;
        text(&c, "Retrospective forecasts for 15 July", 80, ty + 27, BODY)?;
        title(
            &c,
            if i == 0 {
                "(b) Early season"
            } else {
                "(d) Early season"
            },
            735,
            ty,
        )?;
        text(&c, "Prior-year background", 735, ty + 27, BODY)?;
        anchored(
            &c,
            "Days, 1 Oct to 13 Dec",
            q.left + q.width / 2,
            ty + 55,
            AXIS,
            HPos::Center,
            false,
        )?;
        let mut historical = std::collections::BTreeMap::new();
        let mut rng = rand_pcg::Pcg64::seed_from_u64(1);
        for (year, v) in es.as_object().unwrap() {
            let v = number(v);
            if year == "2026" {
                mark(&c, q.xy(0., v), "diamond", 7, true)?;
                text(
                    &c,
                    format!("2026 ({v:.0})"),
                    q.xy(0.3, v).0,
                    q.xy(0.3, v).1,
                    12,
                )?;
            } else {
                let x = rng.gen_range(-0.18..0.18);
                mark(&c, q.xy(x, v), "open_gray", 3, false)?;
                historical.insert(year.clone(), q.xy(x, v));
            }
        }
        let mut extreme = es
            .as_object()
            .unwrap()
            .iter()
            .filter(|(year, _)| year.as_str() != "2026")
            .collect::<Vec<_>>();
        extreme.sort_by(|a, b| number(b.1).total_cmp(&number(a.1)));
        let mut previous = q.top - 20;
        for (year, value) in extreme.iter().take(2) {
            let y = q.xy(0., number(value)).1.max(previous + 24);
            anchored(&c, *year, 785, y, BODY, HPos::Right, false)?;
            line(
                &c,
                (790, y),
                historical[*year],
                RGBColor(140, 140, 140),
                1,
                false,
            )?;
            previous = y;
        }
        // Matplotlib hides the bottom spine of the monitoring dot plot.
        line(
            &c,
            (q.left, q.top + q.height),
            (q.left + q.width, q.top + q.height),
            WHITE,
            2,
            false,
        )?;
        let ly = if i == 0 { 82 } else { 394 };
        legend(&c, (85, ly), "Observed", "circle", BLACK, true, false)?;
        legend(
            &c,
            (220, ly),
            "Trend only",
            "line",
            RGBColor(140, 140, 140),
            true,
            false,
        )?;
        legend(
            &c,
            (365, ly),
            "Trend + June Niño-3.4",
            "line",
            BLACK,
            true,
            false,
        )?;
        if i == 0 {
            legend(
                &c,
                (85, 110),
                "+ June predictor chosen from past winters",
                "line",
                BLACK,
                true,
                true,
            )?;
        }
    }
    c.present()?;
    drop(c);
    save_pdf(path)
}
/// Render the four manuscript panel layouts as monochrome SVG and PDF files.
pub fn run(processed: &Path, results: &Path) -> Result<()> {
    let out = results.join("figures");
    fs::create_dir_all(&out)?;
    fig1(processed, results, &out.join("fig01.svg"))?;
    fig2(results, &out.join("fig02.svg"))?;
    fig3(results, &out.join("fig03.svg"))?;
    fig4(results, &out.join("fig04.svg"))?;
    Ok(())
}
