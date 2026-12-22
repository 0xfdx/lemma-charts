//! The indicators of a chart as the text of a template, and back.
//!
//! ```text
//! {"version":1,"indicators":[
//! {"script":"rsi","inputs":[14],"looks":[{"color":3718648,"width":1}],"pane":1}
//! ]}
//! ```
//!
//! One indicator has the name of its script, the values of its settings,
//! the color and width of each of its lines, and its pane: 1, 2, 3 from the
//! top pane down, 0 over the price chart. Only `script` must be there. A
//! missing setting or look gets the value its script starts with. A
//! missing pane gives an indicator that has a pane a pane of its own.

use chart_core::Chart;
use chart_core::indicators::{IndicatorSpec, Look, MOST_INDICATORS};
use serde_json::Value;

/// The indicators of the chart as the text of a template.
pub fn text(chart: &Chart) -> String {
    format!(
        "{{\"version\":1,\"indicators\":{}}}",
        chart.indicators_text()
    )
}

/// Read a template. `None` if the text is not one.
pub fn parse(text: &str) -> Option<Vec<IndicatorSpec>> {
    let value: Value = serde_json::from_str(text).ok()?;
    if value.get("version")?.as_u64()? != 1 {
        return None;
    }
    let rows = value.get("indicators")?.as_array()?;
    if rows.len() > MOST_INDICATORS {
        return None;
    }
    rows.iter().map(read).collect()
}

fn read(row: &Value) -> Option<IndicatorSpec> {
    let script = row.get("script")?.as_str()?.to_string();
    let inputs = match row.get("inputs") {
        None => Vec::new(),
        Some(list) => list
            .as_array()?
            .iter()
            .map(|value| value.as_f64().filter(|value| value.is_finite()))
            .collect::<Option<Vec<f64>>>()?,
    };
    let looks = match row.get("looks") {
        None => Vec::new(),
        Some(list) => list
            .as_array()?
            .iter()
            .map(|look| {
                Some(Look {
                    color: u32::try_from(look.get("color")?.as_u64()?).ok()?,
                    width: u8::try_from(look.get("width")?.as_u64()?).ok()?,
                })
            })
            .collect::<Option<Vec<Look>>>()?,
    };
    let pane = match row.get("pane") {
        None | Some(Value::Null) => None,
        Some(pane) => Some(u32::try_from(pane.as_u64()?).ok()?),
    };
    Some(IndicatorSpec {
        script,
        inputs,
        looks,
        pane,
    })
}
