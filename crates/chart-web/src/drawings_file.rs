//! Drawings as the text of a file, and back.
//!
//! ```text
//! {"version":2,"drawings":[
//! [1,1710061200000,1.0841,1710064800000,1.0862,3718648,1,"",0,true,0,0,true,false,false,[],false,false,[],[]]
//! ]}
//! ```
//!
//! One drawing is one row: a list of 20 values. See [`row`] for what each
//! one is. A drawing in a folder has one more value at the end: its
//! folder, like `{"v":1,"path":[["London",false,false]]}`. Each folder of
//! the path is a name, if it is hidden and if it is locked. One drawing is
//! on one line, so the file reads well and two versions of it compare
//! well. Older files have shorter rows. They are still read.
//!

use chart_core::drawings::{
    Anchor, Drawing, DrawingKind, MOST_BAR_LENGTHS, OLD_ALERT_COLOR, OLD_LINE_COLOR, folders,
    tidy_levels,
};
use serde_json::Value;

/// The most drawings one list may hold.
pub const MOST: usize = 10000;

/// One drawing as a row of a file.
pub fn row(d: &Drawing) -> Value {
    let more: Vec<_> = d
        .more
        .iter()
        .map(|point| serde_json::json!([point.time, point.price]))
        .collect();
    let levels: Vec<_> = d
        .levels
        .iter()
        .map(|(ratio, color)| serde_json::json!([ratio, color]))
        .collect();
    let mut row = serde_json::json!([
        d.kind.number(),
        d.first.time,
        d.first.price,
        d.second.time,
        d.second.price,
        d.color,
        d.width,
        d.label,
        d.line_style,
        d.show_labels,
        d.third.time,
        d.third.price,
        d.level_colors,
        d.locked,
        d.done,
        more,
        d.closed,
        d.hidden,
        d.only_bars,
        levels
    ]);
    // The folder is left out when there is none, so a file without
    // folders stays as older versions of the library wrote it.
    if !d.folder.is_empty()
        && let Some(items) = row.as_array_mut()
    {
        items.push(serde_json::json!({"v": 1, "path": d.folder}));
    }
    row
}

/// Read one row of a file of this version. `None` if it makes no sense.
///
/// Version 1 gave new drawings the colors of a buy order line and of a
/// stop loss line. Drawings that still have those two colors get the color
/// of today, so they are not taken for orders.
pub fn read_row(row: &Value, version: u64) -> Option<Drawing> {
    let row = row.as_array()?;
    if !matches!(row.len(), 5 | 8 | 9 | 10 | 11 | 12 | 13 | 16 | 17 | 20 | 21) {
        return None;
    }
    let kind = DrawingKind::from_number(row[0].as_u64()?)?;
    let mut drawing = Drawing::checked(
        kind,
        Anchor {
            time: row[1].as_i64()?,
            price: row[2].as_f64()?,
        },
        Anchor {
            time: row[3].as_i64()?,
            price: row[4].as_f64()?,
        },
    )?;
    if row.len() >= 8 {
        let color = row[5].as_u64()?;
        let width = row[6].as_u64()?;
        let label = row[7].as_str()?;
        if color > 0xFFFFFF || !(1..=6).contains(&width) || label.chars().count() > 80 {
            return None;
        }
        let old_color =
            version == 1 && (color == OLD_LINE_COLOR as u64 || color == OLD_ALERT_COLOR as u64);
        if !old_color {
            drawing.color = color as u32;
        }
        drawing.width = width as u8;
        drawing.label = label.to_string();
    }
    if row.len() >= 9 {
        let style = row[8].as_u64()?;
        if style > 2 {
            return None;
        }
        drawing.line_style = style as u8;
    }
    if row.len() >= 10 {
        drawing.show_labels = row[9].as_bool()?;
    }
    // The third point: a time and a price. A drawing with three
    // points uses both. A position uses the price, as its stop.
    if row.len() >= 12 {
        drawing = drawing.with_third(Anchor {
            time: row[10].as_i64()?,
            price: row[11].as_f64()?,
        })?;
    }
    // For a Fibonacci tool: true if each level has its own color.
    // A row from before this was saved has it on, as a new drawing does.
    if row.len() >= 13 {
        drawing.level_colors = row[12].as_bool()? && kind.has_level_colors();
    }
    // Three more items: if the drawing is locked, if an alert has
    // told the user already, and the fourth and later points of a
    // pattern or a wave, each as a time and a price.
    if row.len() >= 16 {
        drawing.locked = row[13].as_bool()?;
        drawing.done = row[14].as_bool()? && kind == DrawingKind::Alert;
        drawing.more = row[15]
            .as_array()?
            .iter()
            .map(|point| {
                let point = point.as_array().filter(|point| point.len() == 2)?;
                Some(Anchor {
                    time: point[0].as_i64()?,
                    price: point[1].as_f64().filter(|price| price.is_finite())?,
                })
            })
            .collect::<Option<Vec<Anchor>>>()?;
    }
    // One more item: for a polyline, true if its last point is
    // joined to its first.
    if row.len() >= 17 {
        drawing.closed = row[16].as_bool()? && kind == DrawingKind::Polyline;
    }
    // Three more items: if the drawing is hidden, the bar lengths
    // it is shown on (in milliseconds, none means all), and the
    // levels the user picked for a Fibonacci tool, each as a ratio
    // and a color.
    if row.len() >= 20 {
        drawing.hidden = row[17].as_bool()?;
        drawing.only_bars = row[18]
            .as_array()
            .filter(|bars| bars.len() <= MOST_BAR_LENGTHS)?
            .iter()
            .map(|ms| ms.as_i64().filter(|ms| *ms > 0))
            .collect::<Option<Vec<i64>>>()?;
        let levels = row[19]
            .as_array()?
            .iter()
            .map(|level| {
                let level = level.as_array().filter(|level| level.len() == 2)?;
                Some((level[0].as_f64()?, u32::try_from(level[1].as_u64()?).ok()?))
            })
            .collect::<Option<Vec<(f64, u32)>>>()?;
        drawing.levels = tidy_levels(kind, &levels)?;
    }
    // One more item: the folder of the drawing.
    if row.len() == 21 {
        if row[20].get("v")?.as_u64()? != 1 {
            return None;
        }
        drawing.folder = serde_json::from_value(row[20].get("path")?.clone()).ok()?;
        if !folders::valid(&drawing.folder) {
            return None;
        }
    }
    // A drawing with too few points, or too many, can not be shown.
    if !drawing.points_ok() {
        return None;
    }
    // For a short while a row ended with one price, the stop of a
    // position, and no time. Such rows are still read.
    if row.len() == 11 && kind == DrawingKind::Position {
        let stop = Anchor {
            time: drawing.second.time,
            price: row[10].as_f64()?,
        };
        drawing = drawing.with_third(stop)?;
    }
    Some(drawing)
}

/// Read saved drawings. `None` if the text is not a list of drawings.
pub fn parse(text: &str) -> Option<Vec<Drawing>> {
    let value: Value = serde_json::from_str(text).ok()?;
    let version = value.get("version")?.as_u64()?;
    if version != 1 && version != 2 {
        return None;
    }
    let rows = value.get("drawings")?.as_array()?;
    if rows.len() > MOST {
        return None;
    }
    rows.iter().map(|one| read_row(one, version)).collect()
}

/// Drawings as the text of a file. One drawing is on one line.
pub fn text(drawings: &[Drawing]) -> String {
    if drawings.is_empty() {
        return r#"{"version":2,"drawings":[]}"#.to_string();
    }
    let rows: Vec<String> = drawings.iter().map(|d| row(d).to_string()).collect();
    format!("{{\"version\":2,\"drawings\":[\n{}\n]}}", rows.join(",\n"))
}
